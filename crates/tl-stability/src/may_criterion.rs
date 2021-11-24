use serde::{Deserialize, Serialize};
use tl_dynamics::{build_system_from_web, compute_jacobian, DynamicsParameters};
use tl_graph::FoodWeb;
use tl_types::LedgerResult;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MayComplexityReport {
    pub web_label: String,
    pub species_s: usize,
    pub connectance_c: f64,
    pub interaction_sd_sigma: f64,
    pub mean_self_regulation_d: f64,
    pub may_complexity_product: f64,
    pub ratio_to_self_regulation: f64,
    pub satisfies_may_bound: bool,
}

/// Evaluates Robert May's (1972) random-matrix complexity-stability threshold
/// `sigma * sqrt(S * C) < d` directly from the linearized GLV/ATN community Jacobian.
pub fn evaluate_may_complexity_criterion(
    web: &FoodWeb,
    params: &DynamicsParameters,
) -> LedgerResult<MayComplexityReport> {
    let sys = build_system_from_web(web, params.clone())?;
    let j = compute_jacobian(&sys, &sys.initial_biomass)?;
    let n = j.len().max(1);
    let mut diag_vals = Vec::with_capacity(n);
    let mut off_vals = Vec::new();
    let mut nz_off = 0usize;

    for row in 0..n {
        for col in 0..n {
            if row == col {
                diag_vals.push((-j[row][col]).max(1e-4));
            } else {
                off_vals.push(j[row][col]);
                if j[row][col].abs() > 1e-9 {
                    nz_off += 1;
                }
            }
        }
    }

    let d = diag_vals.iter().sum::<f64>() / diag_vals.len().max(1) as f64;
    let c = if n > 1 {
        nz_off as f64 / (n * (n - 1)) as f64
    } else {
        0.0
    };
    let mean_off = off_vals.iter().sum::<f64>() / off_vals.len().max(1) as f64;
    let var_off = off_vals
        .iter()
        .map(|&v| (v - mean_off).powi(2))
        .sum::<f64>()
        / off_vals.len().max(1) as f64;
    let sigma = var_off.sqrt();
    let prod = sigma * ((n as f64) * c).sqrt();

    Ok(MayComplexityReport {
        web_label: web.label.clone(),
        species_s: n,
        connectance_c: c,
        interaction_sd_sigma: sigma,
        mean_self_regulation_d: d,
        may_complexity_product: prod,
        ratio_to_self_regulation: prod / d.max(1e-9),
        satisfies_may_bound: prod < d,
    })
}
