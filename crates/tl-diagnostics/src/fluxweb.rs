use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use tl_traits::peterson_ingestion_rate;
use tl_types::taxonomy::TaxonId;
use tl_types::traits::MetabolicGroup;
use tl_types::{LedgerError, LedgerResult};

/// Node energetic parameterization for FluxWeb steady-state flux inference (Gauzens et al. 2019).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FluxWebNodeInput {
    pub taxon_id: TaxonId,
    pub biomass_g_m2: f64,
    pub body_mass_g: f64,
    pub is_basal: bool,
    pub ectotherm: bool,
    pub efficiency_assimilation: f64,
}

/// Solved steady-state energy flux across a directed consumer -> prey link (`J m^-2 day^-1` equiv).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FluxWebEdge {
    pub consumer_taxon_id: TaxonId,
    pub resource_taxon_id: TaxonId,
    pub flux: f64,
    pub diet_share: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FluxWebSolution {
    pub node_count: usize,
    pub edge_count: usize,
    pub total_system_flux: f64,
    pub herbivory_flux: f64,
    pub carnivory_flux: f64,
    pub basal_respiration: f64,
    pub top_predator_respiration: f64,
    pub max_energy_balance_residual: f64,
    pub edges: Vec<FluxWebEdge>,
}

/// Dense Gaussian elimination with partial pivoting solving `A x = b`.
fn solve_linear_system(mut a: Vec<Vec<f64>>, mut b: Vec<f64>) -> LedgerResult<Vec<f64>> {
    let n = b.len();
    for col in 0..n {
        let mut pivot_row = col;
        let mut max_val = a[col][col].abs();
        for row in (col + 1)..n {
            let v = a[row][col].abs();
            if v > max_val {
                max_val = v;
                pivot_row = row;
            }
        }
        if max_val < 1e-12 {
            return Err(LedgerError::NumericInstability {
                stage: "fluxweb_linear_solve".into(),
                reason: format!("FluxWeb linear system singular at column {}", col),
            });
        }
        a.swap(col, pivot_row);
        b.swap(col, pivot_row);

        let diag = a[col][col];
        for row in (col + 1)..n {
            let factor = a[row][col] / diag;
            if factor.abs() < 1e-15 {
                continue;
            }
            for k in col..n {
                a[row][k] -= factor * a[col][k];
            }
            b[row] -= factor * b[col];
        }
    }

    let mut x = vec![0.0; n];
    for row in (0..n).rev() {
        let mut sum = b[row];
        for k in (row + 1)..n {
            sum -= a[row][k] * x[k];
        }
        x[row] = sum / a[row][row];
    }
    Ok(x)
}

/// Solves FluxWeb top-down steady-state fluxes:
/// For consumer `i` with incoming preference weights `w_{ij}` (over prey `j`),
/// energy balance imposes `sum_j e_{ij} F_{ij} - sum_k F_{ki} = X_i`,
/// parameterized by metabolic demand `X_i` and outgoing fraction `U_{ij} = w_{ij} / sum_m w_{im}`
/// giving the coupled linear solve for total consumption demand `F_i` of each consumer `i`.
pub fn solve_energetic_fluxweb(
    nodes: &[FluxWebNodeInput],
    preferences: &[(TaxonId, TaxonId, f64)],
) -> LedgerResult<FluxWebSolution> {
    if nodes.is_empty() {
        return Err(LedgerError::InvalidConfigValue {
            field: "nodes".into(),
            reason: "FluxWeb requires at least 1 node".into(),
        });
    }
    let n = nodes.len();
    let idx_map: BTreeMap<TaxonId, usize> = nodes
        .iter()
        .enumerate()
        .map(|(i, node)| (node.taxon_id.clone(), i))
        .collect();

    // Metabolic demand X_i (scaled W -> J m^-2 s^-1 equivalent biomass rate)
    let mut losses = vec![0.0; n];
    for (i, node) in nodes.iter().enumerate() {
        let mg = if node.is_basal {
            MetabolicGroup::PrimaryProducer
        } else if node.ectotherm {
            MetabolicGroup::EctothermVertebrate
        } else {
            MetabolicGroup::Endotherm
        };
        let bmr = peterson_ingestion_rate(node.body_mass_g.max(1e-6), mg).max(0.05);
        losses[i] = bmr * (node.biomass_g_m2.max(1e-4) / node.body_mass_g.max(1e-6)).powf(0.25);
    }

    // Build row-normalized preference matrix W[i][j] (i consumes j)
    let mut w = vec![vec![0.0_f64; n]; n];
    for (con, res, weight) in preferences {
        if let (Some(&i), Some(&j)) = (idx_map.get(con), idx_map.get(res)) {
            if i != j && *weight > 0.0 && !nodes[i].is_basal {
                w[i][j] += weight * nodes[j].biomass_g_m2.max(1e-4);
            }
        }
    }
    let mut eff_e = vec![0.0_f64; n];
    for i in 0..n {
        let row_sum: f64 = w[i].iter().sum();
        if row_sum > 0.0 {
            for v in &mut w[i] {
                *v /= row_sum;
            }
        }
        eff_e[i] = nodes[i].efficiency_assimilation.clamp(0.15, 0.95);
    }

    // Linear system for consumer total flux intake `F_tot[i]`:
    // `e_i * F_tot[i] - sum_k W[k][i] * F_tot[k] = X_i` for non-basal consumers with prey;
    // basal nodes satisfy `F_tot[i] = 0`.
    let mut a = vec![vec![0.0_f64; n]; n];
    let mut b = vec![0.0_f64; n];
    for i in 0..n {
        let has_prey = w[i].iter().any(|&v| v > 0.0);
        if nodes[i].is_basal || !has_prey {
            a[i][i] = 1.0;
            b[i] = 0.0;
        } else {
            a[i][i] = eff_e[i];
            for k in 0..n {
                if w[k][i] > 0.0 {
                    a[i][k] -= w[k][i];
                }
            }
            b[i] = losses[i];
        }
    }

    let f_tot = solve_linear_system(a, b)?;
    let mut edges = Vec::new();
    let mut total_flux = 0.0;
    let mut herbivory = 0.0;
    let mut carnivory = 0.0;

    for i in 0..n {
        let intake = f_tot[i].max(0.0);
        for j in 0..n {
            if w[i][j] > 0.0 && intake > 0.0 {
                let flux = intake * w[i][j];
                total_flux += flux;
                if nodes[j].is_basal {
                    herbivory += flux;
                } else {
                    carnivory += flux;
                }
                edges.push(FluxWebEdge {
                    consumer_taxon_id: nodes[i].taxon_id.clone(),
                    resource_taxon_id: nodes[j].taxon_id.clone(),
                    flux,
                    diet_share: w[i][j],
                });
            }
        }
    }

    // Verify per-consumer steady-state energetic balance residual.
    let mut max_res = 0.0_f64;
    for i in 0..n {
        let has_prey = w[i].iter().any(|&v| v > 0.0);
        if !nodes[i].is_basal && has_prey {
            let incoming: f64 = f_tot[i] * eff_e[i];
            let outgoing: f64 = (0..n).map(|k| f_tot[k] * w[k][i]).sum();
            let err = ((incoming - outgoing) - losses[i]).abs();
            max_res = max_res.max(err);
        }
    }

    let basal_resp: f64 = nodes
        .iter()
        .enumerate()
        .filter(|(_, node)| node.is_basal)
        .map(|(i, _)| losses[i])
        .sum();
    let top_resp: f64 = (0..n)
        .filter(|&i| !nodes[i].is_basal && (0..n).all(|k| w[k][i] == 0.0))
        .map(|i| losses[i])
        .sum();

    edges.sort_by(|a, b| b.flux.total_cmp(&a.flux));

    Ok(FluxWebSolution {
        node_count: n,
        edge_count: edges.len(),
        total_system_flux: total_flux,
        herbivory_flux: herbivory,
        carnivory_flux: carnivory,
        basal_respiration: basal_resp,
        top_predator_respiration: top_resp,
        max_energy_balance_residual: max_res,
        edges,
    })
}
