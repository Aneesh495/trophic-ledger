use crate::integrator::integrate_rk4;
use crate::models::{build_system_from_web, eval_rhs, TrophicOdeSystem};
use crate::params::DynamicsParameters;
use rand::Rng;
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};
use tl_graph::FoodWeb;
use tl_types::LedgerResult;

/// Local Jacobian stability metrics around the post-integration state.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StabilityMetrics {
    pub spectral_abscissa: f64,
    pub is_locally_stable: bool,
    pub resilience_rate: f64,
    pub reactivity: f64,
    pub surviving_fraction: f64,
    pub mean_final_biomass: f64,
}

/// Transfer-efficiency uncertainty summary comparing trait-based vs uniform 10% assumptions.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TransferUncertaintySummary {
    pub replicates: usize,
    pub trait_surviving_mean: f64,
    pub trait_surviving_sd: f64,
    pub uniform_10pct_surviving: usize,
    pub trait_total_biomass_mean: f64,
    pub uniform_10pct_total_biomass: f64,
    pub biomass_cv: f64,
}

/// Ordering rule for Dunne et al. (2002) sequential primary-extinction robustness experiments.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RemovalOrder {
    MostConnected,
    LeastConnected,
    ApexFirst,
    BasalFirst,
    RandomSeeded,
}

/// Robustness curve and R50 threshold (primary removal fraction triggering >=50% total loss).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RobustnessSummary {
    pub order: RemovalOrder,
    pub r50_primary_fraction: f64,
    pub auc_remaining_fraction: f64,
    pub steps: Vec<(f64, f64)>,
}

/// Evaluates the centered-difference community Jacobian `J[i][j] = df_i / dB_j` over active species.
pub fn compute_jacobian(sys: &TrophicOdeSystem, state: &[f64]) -> LedgerResult<Vec<Vec<f64>>> {
    let active: Vec<usize> = state
        .iter()
        .enumerate()
        .filter(|(_, &b)| b > 0.0)
        .map(|(i, _)| i)
        .collect();
    let m = active.len();
    let mut jac = vec![vec![0.0; m]; m];
    if m == 0 {
        return Ok(jac);
    }

    for (col_pos, &j_idx) in active.iter().enumerate() {
        let h = (state[j_idx].abs() * 1e-5).max(1e-6);
        let mut plus = state.to_vec();
        let mut minus = state.to_vec();
        plus[j_idx] += h;
        minus[j_idx] = (minus[j_idx] - h).max(0.0);
        let denom = plus[j_idx] - minus[j_idx];
        let fp = eval_rhs(sys, &plus)?;
        let fm = eval_rhs(sys, &minus)?;
        for (row_pos, &i_idx) in active.iter().enumerate() {
            jac[row_pos][col_pos] = (fp[i_idx] - fm[i_idx]) / denom;
        }
    }
    Ok(jac)
}

/// Computes the real parts of all eigenvalues of a real square matrix via Hessenberg reduction
/// followed by QR iteration with Wilkinson/Rayleigh shifts.
pub fn compute_real_eigenvalues_qr(mat: &[Vec<f64>]) -> Vec<f64> {
    let n = mat.len();
    if n == 0 {
        return Vec::new();
    }
    if n == 1 {
        return vec![mat[0][0]];
    }
    let mut h = hessenberg_reduction(mat);
    let mut real_parts = Vec::with_capacity(n);
    let mut m = n;
    let mut iter = 0usize;

    while m > 0 {
        if m == 1 {
            real_parts.push(h[0][0]);
            break;
        }
        let l = m - 1;
        if h[l][l - 1].abs() <= 1e-11 * (h[l - 1][l - 1].abs() + h[l][l].abs()).max(1e-12) {
            real_parts.push(h[l][l]);
            m -= 1;
            iter = 0;
            continue;
        }
        if m == 2 || (m >= 2 && iter > 60) {
            // Check 2x2 block eigenvalues (a, b; c, d)
            let a = h[l - 1][l - 1];
            let b = h[l - 1][l];
            let c = h[l][l - 1];
            let d = h[l][l];
            let tr = a + d;
            let det = a * d - b * c;
            let disc = tr * tr - 4.0 * det;
            if disc >= 0.0 {
                let s = disc.sqrt();
                real_parts.push(0.5 * (tr + s));
                real_parts.push(0.5 * (tr - s));
            } else {
                real_parts.push(0.5 * tr);
                real_parts.push(0.5 * tr);
            }
            m -= 2;
            iter = 0;
            continue;
        }
        if l >= 2
            && h[l - 1][l - 2].abs()
                <= 1e-11 * (h[l - 2][l - 2].abs() + h[l - 1][l - 1].abs()).max(1e-12)
        {
            let a = h[l - 1][l - 1];
            let b = h[l - 1][l];
            let c = h[l][l - 1];
            let d = h[l][l];
            let tr = a + d;
            let det = a * d - b * c;
            let disc = tr * tr - 4.0 * det;
            if disc >= 0.0 {
                let s = disc.sqrt();
                real_parts.push(0.5 * (tr + s));
                real_parts.push(0.5 * (tr - s));
            } else {
                real_parts.push(0.5 * tr);
                real_parts.push(0.5 * tr);
            }
            m -= 2;
            iter = 0;
            continue;
        }

        // Single-shift QR step on top-left m x m submatrix
        let shift = h[l][l];
        for i in 0..m {
            h[i][i] -= shift;
        }
        let mut cs = vec![1.0; l];
        let mut sn = vec![0.0; l];
        for k in 0..l {
            let x = h[k][k];
            let y = h[k + 1][k];
            let r = x.hypot(y);
            if r > 1e-15 {
                cs[k] = x / r;
                sn[k] = y / r;
                for j in k..m {
                    let t1 = cs[k] * h[k][j] + sn[k] * h[k + 1][j];
                    let t2 = -sn[k] * h[k][j] + cs[k] * h[k + 1][j];
                    h[k][j] = t1;
                    h[k + 1][j] = t2;
                }
            }
        }
        for k in 0..l {
            for i in 0..=(k + 1).min(l) {
                let t1 = cs[k] * h[i][k] + sn[k] * h[i][k + 1];
                let t2 = -sn[k] * h[i][k] + cs[k] * h[i][k + 1];
                h[i][k] = t1;
                h[i][k + 1] = t2;
            }
        }
        for i in 0..m {
            h[i][i] += shift;
        }
        iter += 1;
    }
    real_parts
}

fn hessenberg_reduction(mat: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let n = mat.len();
    let mut h = mat.to_vec();
    for k in 0..n.saturating_sub(2) {
        let mut norm_sq = 0.0;
        for i in (k + 1)..n {
            norm_sq += h[i][k] * h[i][k];
        }
        let norm = norm_sq.sqrt();
        if norm < 1e-15 {
            continue;
        }
        let alpha = if h[k + 1][k] >= 0.0 { -norm } else { norm };
        let mut v = vec![0.0; n - (k + 1)];
        v[0] = h[k + 1][k] - alpha;
        for i in 1..v.len() {
            v[i] = h[k + 1 + i][k];
        }
        let v_norm_sq: f64 = v.iter().map(|x| x * x).sum();
        if v_norm_sq < 1e-24 {
            continue;
        }
        // Left multiply: H = (I - 2 v v^T / v^T v) H
        for j in k..n {
            let mut dot = 0.0;
            for i in 0..v.len() {
                dot += v[i] * h[k + 1 + i][j];
            }
            let scale = 2.0 * dot / v_norm_sq;
            for i in 0..v.len() {
                h[k + 1 + i][j] -= scale * v[i];
            }
        }
        // Right multiply: H = H (I - 2 v v^T / v^T v)
        for i in 0..n {
            let mut dot = 0.0;
            for j in 0..v.len() {
                dot += h[i][k + 1 + j] * v[j];
            }
            let scale = 2.0 * dot / v_norm_sq;
            for j in 0..v.len() {
                h[i][k + 1 + j] -= scale * v[j];
            }
        }
    }
    h
}

/// Computes local Jacobian stability, resilience, and reactivity from a food-web trajectory.
pub fn analyze_stability(sys: &TrophicOdeSystem, final_state: &[f64]) -> LedgerResult<StabilityMetrics> {
    let n = sys.species_names.len().max(1);
    let surviving = final_state.iter().filter(|&&b| b > 0.0).count();
    let mean_final = final_state.iter().sum::<f64>() / (n as f64);
    let jac = compute_jacobian(sys, final_state)?;
    if jac.is_empty() {
        return Ok(StabilityMetrics {
            spectral_abscissa: 0.0,
            is_locally_stable: false,
            resilience_rate: 0.0,
            reactivity: 0.0,
            surviving_fraction: 0.0,
            mean_final_biomass: 0.0,
        });
    }
    let eigs = compute_real_eigenvalues_qr(&jac);
    let spectral_abscissa = eigs.iter().copied().fold(f64::NEG_INFINITY, f64::max);

    // Reactivity = max eigenvalue of symmetric part (J + J^T)/2
    let m = jac.len();
    let mut sym = vec![vec![0.0; m]; m];
    for i in 0..m {
        for j in 0..m {
            sym[i][j] = 0.5 * (jac[i][j] + jac[j][i]);
        }
    }
    let sym_eigs = compute_real_eigenvalues_qr(&sym);
    let reactivity = sym_eigs.iter().copied().fold(f64::NEG_INFINITY, f64::max);

    Ok(StabilityMetrics {
        spectral_abscissa,
        is_locally_stable: spectral_abscissa < 0.0,
        resilience_rate: -spectral_abscissa,
        reactivity,
        surviving_fraction: (surviving as f64) / (n as f64),
        mean_final_biomass: mean_final,
    })
}

/// Propagates transfer-efficiency uncertainty across Monte Carlo replicates and compares
/// against the classical uniform 10% (`0.10`) Lindeman transfer efficiency baseline.
pub fn propagate_transfer_uncertainty(
    web: &FoodWeb,
    base_params: &DynamicsParameters,
    replicates: usize,
    seed: u64,
) -> LedgerResult<TransferUncertaintySummary> {
    let reps = replicates.max(4);
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let base_sys = build_system_from_web(web, base_params.clone())?;
    let n = base_sys.species_names.len();

    let mut surv_counts = Vec::with_capacity(reps);
    let mut tot_biomass = Vec::with_capacity(reps);

    for _ in 0..reps {
        let mut sys = base_sys.clone();
        for i in 0..n {
            for j in 0..n {
                let e = sys.assimilation[i][j];
                if e > 0.0 {
                    let sd = sys.assimilation_sd[i][j];
                    let delta = rng.gen_range(-1.5..1.5) * sd;
                    sys.assimilation[i][j] = (e + delta).clamp(0.05, 0.92);
                }
            }
        }
        let traj = integrate_rk4(&sys)?;
        surv_counts.push(traj.surviving_species as f64);
        tot_biomass.push(traj.total_final_biomass);
    }

    let mut unif_params = base_params.clone();
    unif_params.uniform_transfer_efficiency = Some(0.10);
    let unif_sys = build_system_from_web(web, unif_params)?;
    let unif_traj = integrate_rk4(&unif_sys)?;

    let surv_mean = surv_counts.iter().sum::<f64>() / (reps as f64);
    let surv_var = surv_counts
        .iter()
        .map(|v| (v - surv_mean).powi(2))
        .sum::<f64>()
        / ((reps - 1).max(1) as f64);
    let bm_mean = tot_biomass.iter().sum::<f64>() / (reps as f64);
    let bm_var = tot_biomass
        .iter()
        .map(|v| (v - bm_mean).powi(2))
        .sum::<f64>()
        / ((reps - 1).max(1) as f64);

    Ok(TransferUncertaintySummary {
        replicates: reps,
        trait_surviving_mean: surv_mean,
        trait_surviving_sd: surv_var.sqrt(),
        uniform_10pct_surviving: unif_traj.surviving_species,
        trait_total_biomass_mean: bm_mean,
        uniform_10pct_total_biomass: unif_traj.total_final_biomass,
        biomass_cv: if bm_mean > 1e-9 {
            bm_var.sqrt() / bm_mean
        } else {
            0.0
        },
    })
}

/// Computes topological secondary-extinction robustness (Dunne et al. 2002):
/// removing species sequentially until consumers lose all prey, recording `R50` and AUC.
pub fn compute_robustness_curve(web: &FoodWeb, order: RemovalOrder, seed: u64) -> RobustnessSummary {
    let n = web.species_count();
    if n == 0 {
        return RobustnessSummary {
            order,
            r50_primary_fraction: 0.0,
            auc_remaining_fraction: 0.0,
            steps: Vec::new(),
        };
    }

    let mut total_deg = vec![0usize; n];
    let mut prey_cnt = vec![0usize; n];
    for i in 0..n {
        for j in 0..n {
            if web.diet_matrix[i][j] > 0.0 {
                prey_cnt[i] += 1;
                total_deg[i] += 1;
                total_deg[j] += 1;
            }
        }
    }

    let mut sequence: Vec<usize> = (0..n).collect();
    match order {
        RemovalOrder::MostConnected => sequence.sort_by(|&a, &b| total_deg[b].cmp(&total_deg[a])),
        RemovalOrder::LeastConnected => sequence.sort_by(|&a, &b| total_deg[a].cmp(&total_deg[b])),
        RemovalOrder::ApexFirst => sequence.sort_by(|&a, &b| prey_cnt[b].cmp(&prey_cnt[a])),
        RemovalOrder::BasalFirst => sequence.sort_by(|&a, &b| prey_cnt[a].cmp(&prey_cnt[b])),
        RemovalOrder::RandomSeeded => {
            let mut rng = ChaCha8Rng::seed_from_u64(seed);
            for i in (1..n).rev() {
                let j = rng.gen_range(0..=i);
                sequence.swap(i, j);
            }
        }
    }

    let initially_basal: Vec<bool> = prey_cnt.iter().map(|&c| c == 0).collect();
    let mut alive = vec![true; n];
    let mut steps = vec![(0.0, 1.0)];
    let mut r50 = 1.0;
    let mut found_r50 = false;

    for (k, &target) in sequence.iter().enumerate() {
        alive[target] = false;
        // Propagate secondary extinctions: any non-basal species with zero alive prey goes extinct
        loop {
            let mut changed = false;
            for i in 0..n {
                if !alive[i] || initially_basal[i] {
                    continue;
                }
                let has_prey = (0..n).any(|j| j != i && alive[j] && web.diet_matrix[i][j] > 0.0);
                if !has_prey {
                    alive[i] = false;
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }

        let primary_frac = ((k + 1) as f64) / (n as f64);
        let remaining_frac = (alive.iter().filter(|&&a| a).count() as f64) / (n as f64);
        steps.push((primary_frac, remaining_frac));
        if !found_r50 && remaining_frac <= 0.5 {
            r50 = primary_frac;
            found_r50 = true;
        }
    }

    let mut auc = 0.0;
    for w in steps.windows(2) {
        let dx = w[1].0 - w[0].0;
        let avg_y = 0.5 * (w[0].1 + w[1].1);
        auc += dx * avg_y;
    }

    RobustnessSummary {
        order,
        r50_primary_fraction: r50,
        auc_remaining_fraction: auc,
        steps,
    }
}
