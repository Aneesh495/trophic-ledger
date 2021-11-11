use crate::integrator::integrate_rk4;
use crate::models::build_system_from_web;
use crate::params::{DynamicsFamily, DynamicsParameters};
use serde::{Deserialize, Serialize};
use tl_graph::FoodWeb;
use tl_types::LedgerResult;

/// Maximal Lyapunov Exponent (MLE) dynamical regime classification across twin-trajectory divergence.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LyapunovTrajectoryReport {
    pub web_label: String,
    pub family: DynamicsFamily,
    pub initial_separation: f64,
    pub terminal_separation: f64,
    pub horizon_years: f64,
    pub maximal_lyapunov_exponent: f64,
    pub attractor_regime: String,
}

/// Estimates Maximal Lyapunov Exponent (`lambda_1`) by integrating twin ATN/GLV trajectories
/// separated initially by `delta_0 = 1e-6` and measuring logarithmic state-space divergence.
pub fn estimate_maximal_lyapunov_exponent(
    web: &FoodWeb,
    params: &DynamicsParameters,
) -> LedgerResult<LyapunovTrajectoryReport> {
    let sys_a = build_system_from_web(web, params.clone())?;
    let mut sys_b = sys_a.clone();
    let delta0 = 1e-5_f64;
    for (idx, b) in sys_b.initial_biomass.iter_mut().enumerate() {
        let sign = if idx % 2 == 0 { 1.0 } else { -1.0 };
        *b = (*b + sign * delta0).max(sys_b.params.extinction_floor);
    }

    let traj_a = integrate_rk4(&sys_a)?;
    let traj_b = integrate_rk4(&sys_b)?;
    let n = traj_a.final_biomass.len();
    let init_sep = ((n.max(1) as f64) * delta0.powi(2)).sqrt();
    let end_sep = traj_a
        .final_biomass
        .iter()
        .zip(&traj_b.final_biomass)
        .map(|(a, b)| (a - b).powi(2))
        .sum::<f64>()
        .sqrt()
        .max(1e-12);

    let horizon = params.horizon_years.max(1.0);
    let mle = ((end_sep / init_sep.max(1e-12)).ln() / horizon).clamp(-5.0, 5.0);
    let regime = if mle > 0.02 {
        "chaotic_or_sensitive_oscillation"
    } else if mle > -0.02 {
        "neutral_limit_cycle"
    } else {
        "asymptotically_stable_attractor"
    }
    .to_string();

    Ok(LyapunovTrajectoryReport {
        web_label: web.label.clone(),
        family: params.family,
        initial_separation: init_sep,
        terminal_separation: end_sep,
        horizon_years: horizon,
        maximal_lyapunov_exponent: mle,
        attractor_regime: regime,
    })
}
