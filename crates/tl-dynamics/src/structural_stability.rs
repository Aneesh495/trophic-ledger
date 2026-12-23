use crate::models::TrophicOdeSystem;
use crate::stability::compute_jacobian;
use rand::Rng;
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};
use tl_types::{LedgerError, LedgerResult};

/// Structural stability (feasibility domain) and press-perturbation response summary
/// inspired by Rohr, Saavedra & Bascompte (2014).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StructuralStabilityReport {
    pub species_count: usize,
    pub samples_tested: usize,
    pub feasible_count: usize,
    pub feasibility_domain_omega: f64,
    pub mean_net_press_sensitivity: f64,
    pub max_indirect_amplification: f64,
}

/// Estimates the normalized structural stability feasibility volume `Omega` over the
/// unit positive-orthant / growth-rate hypersphere (`r_i` perturbations yielding `B* = -A^{-1} r > 0`),
/// alongside the community press-perturbation matrix `(-J^{-1})`.
pub fn estimate_structural_stability(
    sys: &TrophicOdeSystem,
    equilibrium_state: &[f64],
    samples: usize,
    seed: u64,
) -> LedgerResult<StructuralStabilityReport> {
    let jac = compute_jacobian(sys, equilibrium_state)?;
    let m = jac.len();
    if m == 0 {
        return Ok(StructuralStabilityReport {
            species_count: 0,
            samples_tested: 0,
            feasible_count: 0,
            feasibility_domain_omega: 0.0,
            mean_net_press_sensitivity: 0.0,
            max_indirect_amplification: 0.0,
        });
    }

    // Invert `-J` for press perturbation sensitivities (-J^{-1})
    let mut neg_j = vec![vec![0.0; m]; m];
    for i in 0..m {
        for j in 0..m {
            neg_j[i][j] = -jac[i][j];
            if i == j && neg_j[i][j].abs() < 1e-4 {
                neg_j[i][j] += 1e-3;
            }
        }
    }
    let inv_neg_j = invert_matrix(&neg_j)?;

    let mut abs_sum = 0.0;
    let mut max_amp = 0.0_f64;
    for row in &inv_neg_j {
        for &val in row {
            abs_sum += val.abs();
            max_amp = max_amp.max(val.abs());
        }
    }
    let mean_sens = abs_sum / ((m * m) as f64);

    // Sample perturbed intrinsic rate vectors around the baseline sign pattern
    let n_draws = samples.max(32);
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let active_indices: Vec<usize> = equilibrium_state
        .iter()
        .enumerate()
        .filter(|(_, &b)| b > 0.0)
        .map(|(i, _)| i)
        .collect();

    let mut feasible = 0usize;
    for _ in 0..n_draws {
        let mut r = vec![0.0; m];
        for (pos, &sp_idx) in active_indices.iter().enumerate() {
            let base = if sys.is_basal[sp_idx] { 1.0 } else { -0.25 };
            r[pos] = base + rng.gen_range(-0.65..0.65);
        }
        // Check if B* = (-J)^{-1} r > 0 (positive coexistence under press shift)
        let mut all_pos = true;
        for row in &inv_neg_j {
            let b_star: f64 = row.iter().zip(r.iter()).map(|(a, b)| a * b).sum();
            if b_star <= 0.0 {
                all_pos = false;
                break;
            }
        }
        if all_pos {
            feasible += 1;
        }
    }

    Ok(StructuralStabilityReport {
        species_count: m,
        samples_tested: n_draws,
        feasible_count: feasible,
        feasibility_domain_omega: (feasible as f64) / (n_draws as f64),
        mean_net_press_sensitivity: mean_sens,
        max_indirect_amplification: max_amp,
    })
}

fn invert_matrix(mat: &[Vec<f64>]) -> LedgerResult<Vec<Vec<f64>>> {
    let n = mat.len();
    let mut aug = vec![vec![0.0; 2 * n]; n];
    for i in 0..n {
        for j in 0..n {
            aug[i][j] = mat[i][j];
        }
        aug[i][n + i] = 1.0;
    }
    for k in 0..n {
        let mut piv = k;
        let mut max_v = aug[k][k].abs();
        for (i, row) in aug.iter().enumerate().skip(k + 1) {
            if row[k].abs() > max_v {
                max_v = row[k].abs();
                piv = i;
            }
        }
        if max_v < 1e-11 {
            return Err(LedgerError::NumericInstability {
                stage: "structural_stability_invert".into(),
                reason: "near-singular community Jacobian".into(),
            });
        }
        if piv != k {
            aug.swap(k, piv);
        }
        let d = aug[k][k];
        for j in 0..(2 * n) {
            aug[k][j] /= d;
        }
        for i in 0..n {
            if i == k {
                continue;
            }
            let f = aug[i][k];
            if f.abs() > 0.0 {
                for j in 0..(2 * n) {
                    aug[i][j] -= f * aug[k][j];
                }
            }
        }
    }
    Ok(aug.into_iter().map(|row| row[n..].to_vec()).collect())
}
