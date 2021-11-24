use serde::{Deserialize, Serialize};
use tl_dynamics::{build_system_from_web, compute_jacobian, DynamicsParameters};
use tl_graph::FoodWeb;
use tl_types::taxonomy::TaxonId;
use tl_types::{LedgerError, LedgerResult};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PressEffectSummary {
    pub perturbed_taxon_id: TaxonId,
    pub target_taxon_id: TaxonId,
    pub net_press_sensitivity: f64,
    pub sign_direction: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct YodzisSensitivityReport {
    pub web_label: String,
    pub matrix_dim: usize,
    pub indeterminacy_fraction: f64,
    pub dominant_indirect_effects: Vec<PressEffectSummary>,
}

fn invert_dense(mut a: Vec<Vec<f64>>) -> LedgerResult<Vec<Vec<f64>>> {
    let n = a.len();
    let mut inv = vec![vec![0.0; n]; n];
    for i in 0..n {
        inv[i][i] = 1.0;
    }
    for col in 0..n {
        let mut piv = col;
        let mut best = a[col][col].abs();
        for r in (col + 1)..n {
            if a[r][col].abs() > best {
                best = a[r][col].abs();
                piv = r;
            }
        }
        if best < 1e-11 {
            return Err(LedgerError::NumericInstability {
                stage: "yodzis_inverse_jacobian".into(),
                reason: "community matrix nearly singular under press inversion".into(),
            });
        }
        a.swap(col, piv);
        inv.swap(col, piv);
        let d = a[col][col];
        for c in 0..n {
            a[col][c] /= d;
            inv[col][c] /= d;
        }
        for r in 0..n {
            if r == col || a[r][col].abs() < 1e-14 {
                continue;
            }
            let f = a[r][col];
            for c in 0..n {
                a[r][c] -= f * a[col][c];
                inv[r][c] -= f * inv[col][c];
            }
        }
    }
    Ok(inv)
}

/// Computes Yodzis (1988) net press-perturbation inverse sensitivity matrix `S = (-J)^-1`
/// capturing both direct trophic links and indirect multi-step apparent/trophic-cascade feedback.
pub fn compute_yodzis_press_sensitivity(
    web: &FoodWeb,
    params: &DynamicsParameters,
) -> LedgerResult<YodzisSensitivityReport> {
    let sys = build_system_from_web(web, params.clone())?;
    let j = compute_jacobian(&sys, &sys.initial_biomass)?;
    let n = j.len();
    if n == 0 {
        return Err(LedgerError::InvalidConfigValue {
            field: "web".into(),
            reason: "empty community matrix".into(),
        });
    }
    let mut neg_j = vec![vec![0.0; n]; n];
    for i in 0..n {
        for k in 0..n {
            neg_j[i][k] = -j[i][k];
        }
        // Small diagonal regularization if neutral/singular self-regulation occurs
        if neg_j[i][i].abs() < 1e-4 {
            neg_j[i][i] = if neg_j[i][i] >= 0.0 { 1e-3 } else { -1e-3 };
        }
    }
    let inv = invert_dense(neg_j)?;

    let mut pairs = Vec::new();
    let mut weak_or_ambiguous = 0usize;
    let eval_n = n.min(40);
    for col in 0..eval_n {
        for row in 0..eval_n {
            if row == col {
                continue;
            }
            let s_val = inv[row][col];
            if s_val.abs() < 0.05 {
                weak_or_ambiguous += 1;
            }
            let sign = if s_val > 0.02 {
                "positive_indirect_benefit"
            } else if s_val < -0.02 {
                "negative_net_suppression"
            } else {
                "neutral_compensatory_wash"
            }
            .to_string();
            pairs.push(PressEffectSummary {
                perturbed_taxon_id: web.nodes[col].taxon_id.clone(),
                target_taxon_id: web.nodes[row].taxon_id.clone(),
                net_press_sensitivity: s_val,
                sign_direction: sign,
            });
        }
    }
    pairs.sort_by(|a, b| {
        b.net_press_sensitivity
            .abs()
            .total_cmp(&a.net_press_sensitivity.abs())
    });
    let tot_pairs = (eval_n * eval_n.saturating_sub(1)).max(1);
    Ok(YodzisSensitivityReport {
        web_label: web.label.clone(),
        matrix_dim: n,
        indeterminacy_fraction: weak_or_ambiguous as f64 / tot_pairs as f64,
        dominant_indirect_effects: pairs.into_iter().take(20).collect(),
    })
}
