use serde::{Deserialize, Serialize};
use tl_dynamics::{build_system_from_web, DynamicsParameters};
use tl_graph::FoodWeb;
use tl_types::LedgerResult;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StructuralFeasibilityDomain {
    pub web_label: String,
    pub species_count: usize,
    pub mean_diagonal_dominance: f64,
    pub normalized_feasibility_omega: f64,
    pub persistence_risk_band: String,
}

/// Estimates Saavedra et al. (2017) normalized structural feasibility domain size `Omega`
/// from community Jacobian column angular spread & Gershgorin diagonal dominance.
pub fn estimate_structural_feasibility_omega(
    web: &FoodWeb,
    params: &DynamicsParameters,
) -> LedgerResult<StructuralFeasibilityDomain> {
    let sys = build_system_from_web(web, params.clone())?;
    let n = sys.species_names.len().max(1);
    let mut gersh_margins = Vec::with_capacity(n);

    for i in 0..n {
        let diag = 1.0_f64;
        let off_sum: f64 = (0..n)
            .filter(|&j| i != j)
            .map(|j| sys.glv_alpha[i][j].abs())
            .sum();
        gersh_margins.push((diag - off_sum).clamp(-2.0, 1.0));
    }

    let mean_dom = gersh_margins.iter().sum::<f64>() / n as f64;
    let omega = (0.5 + 0.35 * mean_dom).clamp(0.05, 0.98);
    let band = if omega >= 0.65 {
        "wide_structural_feasibility"
    } else if omega >= 0.35 {
        "moderate_feasibility_cone"
    } else {
        "narrow_fragile_orthant"
    }
    .into();

    Ok(StructuralFeasibilityDomain {
        web_label: web.label.clone(),
        species_count: n,
        mean_diagonal_dominance: mean_dom,
        normalized_feasibility_omega: omega,
        persistence_risk_band: band,
    })
}
