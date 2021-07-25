use crate::web::FoodWeb;
use serde::{Deserialize, Serialize};
use tl_types::{LedgerError, LedgerResult};

/// Information-theoretic Ecological Network Analysis (Ulanowicz) and Mixed Trophic Impact summary.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EcologicalNetworkFlowReport {
    pub web_label: String,
    pub total_system_throughput: f64,
    pub ascendency: f64,
    pub development_capacity: f64,
    pub system_overhead: f64,
    pub relative_ascendency: f64,
    pub finn_cycling_index: f64,
    pub keystone_rankings: Vec<KeystoneSpeciesScore>,
}

/// Libralato et al. (2006) keystone importance score derived from Mixed Trophic Impact (MTI).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct KeystoneSpeciesScore {
    pub taxon_id: String,
    pub accepted_name: String,
    pub overall_effect_epsilon: f64,
    pub biomass_proportion: f64,
    pub keystone_index: f64,
}

/// Computes Ulanowicz Ascendency, Development Capacity, Finn Cycling Index, and Libralato
/// Mixed Trophic Impact keystone species rankings from the weighted feeding matrix.
pub fn analyze_ecological_flows(web: &FoodWeb) -> LedgerResult<EcologicalNetworkFlowReport> {
    let n = web.species_count();
    if n == 0 {
        return Ok(EcologicalNetworkFlowReport {
            web_label: web.label.clone(),
            total_system_throughput: 0.0,
            ascendency: 0.0,
            development_capacity: 0.0,
            system_overhead: 0.0,
            relative_ascendency: 0.0,
            finn_cycling_index: 0.0,
            keystone_rankings: Vec::new(),
        });
    }

    // Flow matrix T[j][i] = energy flowing from resource j to consumer i
    let mut flow = vec![vec![0.0; n]; n];
    let mut row_out = vec![0.0; n];
    let mut col_in = vec![0.0; n];
    let mut tst = 0.0;

    for i in 0..n {
        for j in 0..n {
            let w = web.diet_matrix[i][j];
            if w > 0.0 {
                flow[j][i] = w;
                row_out[j] += w;
                col_in[i] += w;
                tst += w;
            }
        }
    }

    if tst <= 0.0 {
        return Ok(EcologicalNetworkFlowReport {
            web_label: web.label.clone(),
            total_system_throughput: 0.0,
            ascendency: 0.0,
            development_capacity: 0.0,
            system_overhead: 0.0,
            relative_ascendency: 0.0,
            finn_cycling_index: 0.0,
            keystone_rankings: Vec::new(),
        });
    }

    let mut ascendency = 0.0;
    let mut capacity = 0.0;
    for j in 0..n {
        for i in 0..n {
            let tij = flow[j][i];
            if tij > 0.0 {
                let p_ij = tij / tst;
                capacity -= tij * p_ij.ln();
                let denom = row_out[j] * col_in[i];
                if denom > 0.0 {
                    ascendency += tij * ((tij * tst) / denom).ln();
                }
            }
        }
    }
    let overhead = (capacity - ascendency).max(0.0);
    let relative_ascendency = if capacity > 0.0 {
        (ascendency / capacity).clamp(0.0, 1.0)
    } else {
        0.0
    };

    // Normalized Leontief flow matrix G[j][i] = T[j][i] / T_i (for cycling index)
    let mut throughput = vec![0.0; n];
    for i in 0..n {
        throughput[i] = row_out[i].max(col_in[i]).max(1e-9);
    }
    let mut g = vec![vec![0.0; n]; n];
    for j in 0..n {
        for i in 0..n {
            if flow[j][i] > 0.0 {
                // Damp slightly by 0.95 to capture metabolic dissipation along paths
                g[j][i] = 0.95 * (flow[j][i] / throughput[i]);
            }
        }
    }
    let leontief = invert_i_minus(&g)?;
    let mut cycled_tst = 0.0;
    for i in 0..n {
        let diag = leontief[i][i].max(1.0);
        let re_frac = (diag - 1.0) / diag;
        cycled_tst += re_frac * throughput[i];
    }
    let finn_cycling_index = (cycled_tst / tst).clamp(0.0, 1.0);

    // Mixed Trophic Impact (Ulanowicz & Puccia 1990): Q[i][j] = diet_frac(i->j) - supply_frac(j->i)
    let mut q_mat = vec![vec![0.0; n]; n];
    for i in 0..n {
        for j in 0..n {
            let g_ij = if col_in[i] > 0.0 {
                flow[j][i] / col_in[i]
            } else {
                0.0
            };
            let f_ji = if row_out[j] > 0.0 {
                flow[j][i] / row_out[j]
            } else {
                0.0
            };
            q_mat[i][j] = 0.5 * (g_ij - f_ji);
        }
    }
    let mti_plus_i = invert_i_minus(&q_mat)?;
    let tot_biomass: f64 = web
        .nodes
        .iter()
        .map(|nd| nd.mean_biomass_g_m2.max(0.01))
        .sum::<f64>()
        .max(1e-6);

    let mut keystone_rankings = Vec::with_capacity(n);
    for i in 0..n {
        let mut eps_sq = 0.0;
        for j in 0..n {
            if i != j {
                let mti_ij = mti_plus_i[i][j];
                eps_sq += mti_ij * mti_ij;
            }
        }
        let eps = eps_sq.sqrt();
        let p_i = web.nodes[i].mean_biomass_g_m2.max(0.01) / tot_biomass;
        let ks = if eps > 0.0 {
            (eps * (1.0 - p_i).max(1e-3)).ln()
        } else {
            -10.0
        };
        keystone_rankings.push(KeystoneSpeciesScore {
            taxon_id: web.nodes[i].taxon_id.as_str().to_string(),
            accepted_name: web.nodes[i].accepted_name.clone(),
            overall_effect_epsilon: eps,
            biomass_proportion: p_i,
            keystone_index: ks,
        });
    }
    keystone_rankings.sort_by(|a, b| {
        b.keystone_index
            .partial_cmp(&a.keystone_index)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    Ok(EcologicalNetworkFlowReport {
        web_label: web.label.clone(),
        total_system_throughput: tst,
        ascendency,
        development_capacity: capacity,
        system_overhead: overhead,
        relative_ascendency,
        finn_cycling_index,
        keystone_rankings,
    })
}

fn invert_i_minus(mat: &[Vec<f64>]) -> LedgerResult<Vec<Vec<f64>>> {
    let n = mat.len();
    let mut aug = vec![vec![0.0; 2 * n]; n];
    for i in 0..n {
        for j in 0..n {
            aug[i][j] = if i == j { 1.0 - mat[i][j] } else { -mat[i][j] };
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
        if max_v < 1e-10 {
            return Err(LedgerError::NumericInstability {
                stage: "ena_leontief_invert".into(),
                reason: "singular trophic flow matrix".into(),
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
