use crate::signatures::{SourceIsotopeDistribution, TrophicDiscriminationFactor};
use rand::Rng;
use rand_chacha::rand_core::SeedableRng;
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};
use tl_types::taxonomy::TaxonId;
use tl_types::{LedgerError, LedgerResult};

/// Configuration for the CLR-simplex Bayesian Markov Chain Monte Carlo diet solver.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IsotopeMixingConfig {
    pub seed: u64,
    pub chains: usize,
    pub burn_in: usize,
    pub iterations_per_chain: usize,
    pub thin: usize,
    pub proposal_step_sd: f64,
    pub dirichlet_alpha: f64,
    pub use_concentration_weighting: bool,
}

impl Default for IsotopeMixingConfig {
    fn default() -> Self {
        Self {
            seed: 42,
            chains: 3,
            burn_in: 600,
            iterations_per_chain: 2400,
            thin: 4,
            proposal_step_sd: 0.22,
            dirichlet_alpha: 1.0,
            use_concentration_weighting: true,
        }
    }
}

/// Posterior summary for a single prey source's dietary contribution fraction in `[0, 1]`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DietFractionPosterior {
    pub prey_taxon_id: TaxonId,
    pub prey_label: String,
    pub mean: f64,
    pub sd: f64,
    pub median: f64,
    pub q025: f64,
    pub q975: f64,
    pub gelman_rubin_rhat: f64,
}

/// Full posterior mixing output with convergence diagnostics and predicted consumer signature.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IsotopeMixingPosterior {
    pub consumer_taxon_id: TaxonId,
    pub observed_d13c: f64,
    pub observed_d15n: f64,
    pub predicted_d13c: f64,
    pub predicted_d15n: f64,
    pub mahalanobis_residual: f64,
    pub max_rhat: f64,
    pub acceptance_rate: f64,
    pub posterior_draws_kept: usize,
    pub fractions: Vec<DietFractionPosterior>,
}

/// Maps unbounded centered log-ratio (CLR) coordinates `z` in R^K onto the K-simplex.
fn softmax_simplex(z: &[f64]) -> Vec<f64> {
    let max_z = z.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let exps: Vec<f64> = z.iter().map(|&v| (v - max_z).exp()).collect();
    let sum = exps.iter().sum::<f64>().max(1e-15);
    exps.into_iter().map(|e| e / sum).collect()
}

/// Computes expected consumer `(mean_c, var_c, mean_n, var_n)` and log-likelihood under proportions `p`.
fn log_posterior(
    p: &[f64],
    obs_c: f64,
    obs_n: f64,
    obs_s: Option<f64>,
    sources: &[SourceIsotopeDistribution],
    tdf: &TrophicDiscriminationFactor,
    cfg: &IsotopeMixingConfig,
) -> (f64, f64, f64, f64) {
    let mut denom_c = 0.0;
    let mut denom_n = 0.0;
    for (idx, s) in sources.iter().enumerate() {
        let wc = if cfg.use_concentration_weighting {
            p[idx] * s.c_conc_pct.max(1e-4)
        } else {
            p[idx]
        };
        let wn = if cfg.use_concentration_weighting {
            p[idx] * s.n_conc_pct.max(1e-4)
        } else {
            p[idx]
        };
        denom_c += wc;
        denom_n += wn;
    }
    denom_c = denom_c.max(1e-9);
    denom_n = denom_n.max(1e-9);

    let mut pred_c = 0.0;
    let mut pred_n = 0.0;
    let mut var_c = tdf.delta_13c_sd.powi(2) + 0.08;
    let mut var_n = tdf.delta_15n_sd.powi(2) + 0.08;

    for (idx, s) in sources.iter().enumerate() {
        let fc = if cfg.use_concentration_weighting {
            (p[idx] * s.c_conc_pct.max(1e-4)) / denom_c
        } else {
            p[idx]
        };
        let fn_ = if cfg.use_concentration_weighting {
            (p[idx] * s.n_conc_pct.max(1e-4)) / denom_n
        } else {
            p[idx]
        };
        pred_c += fc * (s.d13c_mean + tdf.delta_13c);
        pred_n += fn_ * (s.d15n_mean + tdf.delta_15n);
        var_c += fc.powi(2) * s.d13c_sd.powi(2);
        var_n += fn_.powi(2) * s.d15n_sd.powi(2);
    }

    let rc = obs_c - pred_c;
    let rn = obs_n - pred_n;
    let mut ll = -0.5 * ((rc.powi(2) / var_c) + var_c.ln() + (rn.powi(2) / var_n) + var_n.ln());

    if let Some(obs_d34s) = obs_s {
        if sources.iter().all(|s| s.d34s_mean.is_some()) {
            let mut pred_s = 0.0;
            let mut var_s = tdf.delta_34s_sd.powi(2) + 0.1;
            for (idx, s) in sources.iter().enumerate() {
                pred_s += p[idx] * (s.d34s_mean.unwrap_or(0.0) + tdf.delta_34s);
                var_s += p[idx].powi(2) * s.d34s_sd.unwrap_or(0.3).powi(2);
            }
            let rs = obs_d34s - pred_s;
            ll += -0.5 * ((rs.powi(2) / var_s) + var_s.ln());
        }
    }

    // Dirichlet prior log-density + softmax Jacobian stabilization.
    let prior: f64 = p
        .iter()
        .map(|&pi| (cfg.dirichlet_alpha) * pi.max(1e-9).ln())
        .sum();
    let mahalanobis = ((rc.powi(2) / var_c) + (rn.powi(2) / var_n)).sqrt();
    (ll + prior, pred_c, pred_n, mahalanobis)
}

fn normal_sample<R: Rng>(rng: &mut R) -> f64 {
    let u1 = rng.gen::<f64>().clamp(1e-12, 1.0 - 1e-12);
    let u2 = rng.gen::<f64>();
    (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
}

fn gelman_rubin(chains: &[Vec<f64>]) -> f64 {
    let m = chains.len();
    if m < 2 {
        return 1.0;
    }
    let n = chains[0].len();
    if n < 4 {
        return 1.0;
    }
    let chain_means: Vec<f64> = chains
        .iter()
        .map(|c| c.iter().sum::<f64>() / n as f64)
        .collect();
    let grand_mean = chain_means.iter().sum::<f64>() / m as f64;
    let b = (n as f64 / (m as f64 - 1.0))
        * chain_means
            .iter()
            .map(|&cm| (cm - grand_mean).powi(2))
            .sum::<f64>();
    let w = chains
        .iter()
        .zip(&chain_means)
        .map(|(c, &cm)| {
            c.iter().map(|&v| (v - cm).powi(2)).sum::<f64>() / (n as f64 - 1.0)
        })
        .sum::<f64>()
        / m as f64;
    if w <= 1e-12 {
        return 1.0;
    }
    let var_hat = ((n as f64 - 1.0) / n as f64) * w + b / n as f64;
    (var_hat / w).sqrt().max(1.0)
}

/// Estimates posterior diet proportions via multi-chain Metropolis-Hastings in CLR space.
pub fn solve_bayesian_diet_mixture(
    consumer_taxon_id: TaxonId,
    obs_d13c: f64,
    obs_d15n: f64,
    obs_d34s: Option<f64>,
    sources: &[SourceIsotopeDistribution],
    tdf: &TrophicDiscriminationFactor,
    cfg: &IsotopeMixingConfig,
) -> LedgerResult<IsotopeMixingPosterior> {
    if sources.len() < 2 {
        return Err(LedgerError::InvalidConfigValue {
            field: "sources".into(),
            reason: "isotope mixing requires at least 2 prey sources".into(),
        });
    }
    if cfg.chains == 0 || cfg.iterations_per_chain <= cfg.burn_in {
        return Err(LedgerError::InvalidConfigValue {
            field: "iterations_per_chain".into(),
            reason: "iterations_per_chain must exceed burn_in with chains >= 1".into(),
        });
    }

    let k = sources.len();
    let mut chain_samples: Vec<Vec<Vec<f64>>> = vec![Vec::new(); k];
    let mut total_proposals = 0usize;
    let mut accepted_proposals = 0usize;

    for chain_idx in 0..cfg.chains {
        let mut rng = ChaCha8Rng::seed_from_u64(cfg.seed.wrapping_add((chain_idx as u64 + 1) * 7919));
        let mut z: Vec<f64> = (0..k).map(|_| normal_sample(&mut rng) * 0.25).collect();
        let mut p = softmax_simplex(&z);
        let (mut curr_lp, _, _, _) =
            log_posterior(&p, obs_d13c, obs_d15n, obs_d34s, sources, tdf, cfg);

        let mut per_source_chain: Vec<Vec<f64>> = vec![Vec::new(); k];

        for iter in 0..cfg.iterations_per_chain {
            let mut z_prop = z.clone();
            for zi in &mut z_prop {
                *zi += normal_sample(&mut rng) * cfg.proposal_step_sd;
            }
            // Center to prevent translation drift on softmax invariance
            let mean_z = z_prop.iter().sum::<f64>() / k as f64;
            for zi in &mut z_prop {
                *zi -= mean_z;
            }
            let p_prop = softmax_simplex(&z_prop);
            let (prop_lp, _, _, _) =
                log_posterior(&p_prop, obs_d13c, obs_d15n, obs_d34s, sources, tdf, cfg);

            total_proposals += 1;
            let accept_log = prop_lp - curr_lp;
            if accept_log >= 0.0 || rng.gen::<f64>().max(1e-12).ln() < accept_log {
                z = z_prop;
                p = p_prop;
                curr_lp = prop_lp;
                accepted_proposals += 1;
            }

            if iter >= cfg.burn_in && (iter - cfg.burn_in) % cfg.thin.max(1) == 0 {
                for idx in 0..k {
                    per_source_chain[idx].push(p[idx]);
                }
            }
        }

        for idx in 0..k {
            chain_samples[idx].push(per_source_chain[idx].clone());
        }
    }

    let mut fractions = Vec::with_capacity(k);
    let mut mean_p = vec![0.0; k];
    let mut max_rhat = 1.0_f64;

    for idx in 0..k {
        let mut flat: Vec<f64> = chain_samples[idx].iter().flatten().copied().collect();
        flat.sort_by(|a, b| a.total_cmp(b));
        let n = flat.len().max(1);
        let mean = flat.iter().sum::<f64>() / n as f64;
        mean_p[idx] = mean;
        let var = if n > 1 {
            flat.iter().map(|&v| (v - mean).powi(2)).sum::<f64>() / (n - 1) as f64
        } else {
            0.0
        };
        let q = |prob: f64| -> f64 {
            let pos = ((n - 1) as f64 * prob).round() as usize;
            flat[pos.min(n - 1)]
        };
        let rhat = gelman_rubin(&chain_samples[idx]);
        max_rhat = max_rhat.max(rhat);
        fractions.push(DietFractionPosterior {
            prey_taxon_id: sources[idx].prey_taxon_id.clone(),
            prey_label: sources[idx].prey_label.clone(),
            mean,
            sd: var.sqrt(),
            median: q(0.50),
            q025: q(0.025),
            q975: q(0.975),
            gelman_rubin_rhat: rhat,
        });
    }

    let sum_m = mean_p.iter().sum::<f64>().max(1e-12);
    for m in &mut mean_p {
        *m /= sum_m;
    }
    let (_, pred_c, pred_n, mahalanobis) =
        log_posterior(&mean_p, obs_d13c, obs_d15n, obs_d34s, sources, tdf, cfg);

    fractions.sort_by(|a, b| b.mean.total_cmp(&a.mean));
    let draws_kept = chain_samples[0].iter().map(|c| c.len()).sum();

    Ok(IsotopeMixingPosterior {
        consumer_taxon_id,
        observed_d13c: obs_d13c,
        observed_d15n: obs_d15n,
        predicted_d13c: pred_c,
        predicted_d15n: pred_n,
        mahalanobis_residual: mahalanobis,
        max_rhat,
        acceptance_rate: accepted_proposals as f64 / total_proposals.max(1) as f64,
        posterior_draws_kept: draws_kept,
        fractions,
    })
}
