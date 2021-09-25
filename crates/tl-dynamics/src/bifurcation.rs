use crate::integrator::integrate_rk4;
use crate::models::build_system_from_web;
use crate::params::DynamicsParameters;
use crate::stability::analyze_stability;
use serde::{Deserialize, Serialize};
use tl_graph::FoodWeb;
use tl_types::LedgerResult;

/// Single point on a Rosenzweig-MacArthur paradox-of-enrichment bifurcation sweep.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EnrichmentBifurcationPoint {
    pub carrying_capacity: f64,
    pub surviving_species: usize,
    pub total_final_biomass: f64,
    pub tail_oscillation_cv: f64,
    pub spectral_abscissa: f64,
    pub oscillatory_regime: bool,
}

/// Complete bifurcation sweep over carrying capacity `K` detecting enrichment destabilization.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EnrichmentSweepReport {
    pub web_label: String,
    pub points: Vec<EnrichmentBifurcationPoint>,
    pub critical_destabilization_k: Option<f64>,
}

/// Sweeps primary-producer carrying capacity `K` across `k_values` under the declared
/// dynamical family, measuring late-horizon biomass coefficient of variation (CV) and
/// Jacobian stability to detect paradox-of-enrichment limit cycles.
pub fn sweep_enrichment_bifurcation(
    web: &FoodWeb,
    base_params: &DynamicsParameters,
    k_values: &[f64],
) -> LedgerResult<EnrichmentSweepReport> {
    let mut points = Vec::with_capacity(k_values.len());
    let mut crit_k = None;

    for &k_val in k_values {
        let mut p = base_params.clone();
        p.carrying_capacity = k_val.max(5.0);
        let sys = build_system_from_web(web, p)?;
        let traj = integrate_rk4(&sys)?;
        let stab = analyze_stability(&sys, &traj.final_biomass)?;

        // Measure tail-half biomass variance across sampled timepoints to detect limit cycles
        let mid = traj.states.len() / 2;
        let tail_totals: Vec<f64> = traj.states[mid..]
            .iter()
            .map(|st| st.iter().sum::<f64>())
            .collect();
        let mean_t = if tail_totals.is_empty() {
            0.0
        } else {
            tail_totals.iter().sum::<f64>() / (tail_totals.len() as f64)
        };
        let var_t = if tail_totals.len() > 1 {
            tail_totals
                .iter()
                .map(|x| (x - mean_t).powi(2))
                .sum::<f64>()
                / ((tail_totals.len() - 1) as f64)
        } else {
            0.0
        };
        let cv = if mean_t > 1e-6 {
            var_t.sqrt() / mean_t
        } else {
            0.0
        };
        let oscillatory = cv > 0.03 || stab.spectral_abscissa > 0.0;
        if oscillatory && crit_k.is_none() {
            crit_k = Some(k_val);
        }

        points.push(EnrichmentBifurcationPoint {
            carrying_capacity: k_val,
            surviving_species: traj.surviving_species,
            total_final_biomass: traj.total_final_biomass,
            tail_oscillation_cv: cv,
            spectral_abscissa: stab.spectral_abscissa,
            oscillatory_regime: oscillatory,
        });
    }

    Ok(EnrichmentSweepReport {
        web_label: web.label.clone(),
        points,
        critical_destabilization_k: crit_k,
    })
}
