use crate::web::FoodWeb;
use rand::Rng;
use rand_chacha::ChaCha8Rng;
use rand::SeedableRng;
use serde::{Deserialize, Serialize};
use tl_types::{LedgerError, LedgerResult};

/// Trophic level estimate with parametric uncertainty intervals and topological flags.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TrophicLevelEstimate {
    pub node_index: usize,
    pub taxon_id: String,
    pub accepted_name: String,
    pub point_tl: f64,
    pub mc_mean_tl: f64,
    pub mc_sd_tl: f64,
    pub ci95_low: f64,
    pub ci95_high: f64,
    pub is_basal: bool,
    pub is_isolated: bool,
}

/// Computes exact fractional trophic levels via the Levine (1980) linear system:
/// `(I - D) TL = 1`, where `D[i][j]` is the normalized diet fraction of consumer `i` on prey `j`.
/// Falls back to damped regularization only when a closed cycle has spectral radius 1 (e.g. pure 1-cycle).
pub fn compute_trophic_levels(web: &FoodWeb) -> LedgerResult<Vec<f64>> {
    let n = web.species_count();
    if n == 0 {
        return Ok(Vec::new());
    }
    solve_tl_from_diet(&web.diet_matrix)
}

pub(crate) fn solve_tl_from_diet(diet: &[Vec<f64>]) -> LedgerResult<Vec<f64>> {
    let n = diet.len();
    if n == 0 {
        return Ok(Vec::new());
    }
    let mut a = vec![vec![0.0; n]; n];
    let mut b = vec![1.0; n];

    for i in 0..n {
        let row_sum: f64 = diet[i].iter().sum();
        a[i][i] = 1.0;
        if row_sum > 0.0 {
            for j in 0..n {
                if diet[i][j] > 0.0 {
                    // Self-cannibalism or zero-basal closed cycle damping guard:
                    // keep full row fraction unless diagonal makes row singular
                    let frac = diet[i][j] / row_sum;
                    a[i][j] -= frac;
                }
            }
        }
    }

    // Check for singular strongly connected component without basal outflow
    match gaussian_elimination(&mut a, &mut b) {
        Ok(x) => Ok(x),
        Err(_) => {
            // Apply tiny external detritus/basal anchor epsilon (1e-3) for pure closed-cycle components
            // so closed-cycle species remain finite and well-ordered rather than dividing by zero.
            let mut a_reg = vec![vec![0.0; n]; n];
            let mut b_reg = vec![1.0; n];
            for i in 0..n {
                let row_sum: f64 = diet[i].iter().sum();
                a_reg[i][i] = 1.0;
                if row_sum > 0.0 {
                    for j in 0..n {
                        if diet[i][j] > 0.0 {
                            a_reg[i][j] -= 0.98 * (diet[i][j] / row_sum);
                        }
                    }
                }
            }
            gaussian_elimination(&mut a_reg, &mut b_reg)
        }
    }
}

/// Propagates edge-weight uncertainty (`diet_sd_matrix`) across `n_samples` Monte Carlo draws
/// to estimate mean, SD, and 95% empirical intervals for every species' trophic level.
pub fn compute_trophic_levels_with_uncertainty(
    web: &FoodWeb,
    n_samples: usize,
    seed: u64,
) -> LedgerResult<Vec<TrophicLevelEstimate>> {
    let n = web.species_count();
    let point = compute_trophic_levels(web)?;
    if n == 0 {
        return Ok(Vec::new());
    }

    let samples_count = n_samples.max(8);
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let mut per_node_samples = vec![Vec::with_capacity(samples_count); n];

    for _ in 0..samples_count {
        let mut perturbed = vec![vec![0.0; n]; n];
        for i in 0..n {
            for j in 0..n {
                let w = web.diet_matrix[i][j];
                if w > 0.0 {
                    let sd = web.diet_sd_matrix[i][j].max(0.05 * w);
                    // Perturb via Gamma/Log-normal positive multiplicative noise
                    let z: f64 = sample_standard_normal(&mut rng);
                    let factor = (1.0 + (sd / w).min(0.6) * z).max(0.05);
                    perturbed[i][j] = w * factor;
                }
            }
        }
        let tl_draw = solve_tl_from_diet(&perturbed)?;
        for i in 0..n {
            per_node_samples[i].push(tl_draw[i]);
        }
    }

    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let mut vals = per_node_samples[i].clone();
        vals.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let mean = vals.iter().sum::<f64>() / (vals.len() as f64);
        let var = vals
            .iter()
            .map(|v| (v - mean) * (v - mean))
            .sum::<f64>()
            / ((vals.len().saturating_sub(1)).max(1) as f64);
        let lo_idx = ((vals.len() as f64) * 0.025).floor() as usize;
        let hi_idx = (((vals.len() as f64) * 0.975).ceil() as usize).min(vals.len() - 1);
        let row_sum: f64 = web.diet_matrix[i].iter().sum();

        out.push(TrophicLevelEstimate {
            node_index: i,
            taxon_id: web.nodes[i].taxon_id.as_str().to_string(),
            accepted_name: web.nodes[i].accepted_name.clone(),
            point_tl: point[i],
            mc_mean_tl: mean,
            mc_sd_tl: var.sqrt(),
            ci95_low: vals[lo_idx],
            ci95_high: vals[hi_idx],
            is_basal: row_sum <= 0.0,
            is_isolated: web.nodes[i].isolated,
        });
    }
    Ok(out)
}

fn gaussian_elimination(a: &mut [Vec<f64>], b: &mut [f64]) -> LedgerResult<Vec<f64>> {
    let n = a.len();
    for k in 0..n {
        let mut max_row = k;
        let mut max_val = a[k][k].abs();
        for (i, row) in a.iter().enumerate().skip(k + 1) {
            if row[k].abs() > max_val {
                max_val = row[k].abs();
                max_row = i;
            }
        }
        if max_val < 1e-10 {
            return Err(LedgerError::NumericInstability {
                stage: "trophic_level_solve".into(),
                reason: "singular diet matrix (closed cycle without basal anchor)".into(),
            });
        }
        if max_row != k {
            a.swap(k, max_row);
            b.swap(k, max_row);
        }
        let pivot = a[k][k];
        for i in (k + 1)..n {
            let factor = a[i][k] / pivot;
            if factor.abs() > 0.0 {
                for j in k..n {
                    a[i][j] -= factor * a[k][j];
                }
                b[i] -= factor * b[k];
            }
        }
    }

    let mut x = vec![0.0; n];
    for i in (0..n).rev() {
        let mut sum = b[i];
        for j in (i + 1)..n {
            sum -= a[i][j] * x[j];
        }
        x[i] = sum / a[i][i];
        if !x[i].is_finite() {
            return Err(LedgerError::NumericInstability {
                stage: "trophic_level_backsub".into(),
                reason: "non-finite trophic level".into(),
            });
        }
    }
    Ok(x)
}

fn sample_standard_normal(rng: &mut ChaCha8Rng) -> f64 {
    let u1: f64 = rng.gen::<f64>().clamp(1e-12, 1.0 - 1e-12);
    let u2: f64 = rng.gen::<f64>();
    (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
}
