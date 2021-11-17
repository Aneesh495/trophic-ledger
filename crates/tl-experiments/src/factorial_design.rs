use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use tl_dynamics::{build_system_from_web, integrate_rk4, DynamicsFamily, DynamicsParameters};
use tl_graph::FoodWeb;
use tl_types::taxonomy::TaxonId;
use tl_types::{LedgerError, LedgerResult};

/// Outcome of one combination in a 2^k predator-removal / warming factorial design.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FactorialEffectSummary {
    pub factor_labels: Vec<String>,
    pub warming_applied: bool,
    pub surviving_species: usize,
    pub total_biomass_g_m2: f64,
    pub delta_biomass_pct: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FactorialExperimentReport {
    pub web_name: String,
    pub baseline_biomass_g_m2: f64,
    pub non_additive_interaction_g_m2: Option<f64>,
    pub treatments: Vec<FactorialEffectSummary>,
}

/// Evaluates all subsets of candidate taxa removals crossed with optional `+2.5 K` warming
/// to quantify additive vs synergistic non-additive trophic cascade interactions.
pub fn run_factorial_removal_design(
    web: &FoodWeb,
    candidate_taxa: &[TaxonId],
    params: &DynamicsParameters,
    include_warming_factor: bool,
) -> LedgerResult<FactorialExperimentReport> {
    if candidate_taxa.is_empty() || candidate_taxa.len() > 3 {
        return Err(LedgerError::InvalidConfigValue {
            field: "candidate_taxa".into(),
            reason: "factorial design supports 1..=3 candidate taxa (2..=16 cells)".into(),
        });
    }

    let mut base_params = params.clone();
    base_params.family = DynamicsFamily::GeneralizedLotkaVolterra;
    let base_sys = build_system_from_web(web, base_params.clone())?;
    let base_traj = integrate_rk4(&base_sys)?;
    let base_bio = base_traj.total_final_biomass;

    let k = candidate_taxa.len();
    let warm_levels: Vec<bool> = if include_warming_factor {
        vec![false, true]
    } else {
        vec![false]
    };

    let mut treatments = Vec::new();
    for &warm in &warm_levels {
        for mask in 0..(1usize << k) {
            let mut removed = BTreeSet::new();
            let mut labels = Vec::new();
            for (bit, tid) in candidate_taxa.iter().enumerate() {
                if (mask & (1 << bit)) != 0 {
                    removed.insert(tid.as_str().to_string());
                    labels.push(tid.as_str().to_string());
                }
            }
            let mut p = base_params.clone();
            if warm {
                p.temperature_kelvin += 2.5;
            }
            let mut sys = build_system_from_web(web, p)?;
            for (idx, nd) in web.nodes.iter().enumerate() {
                if removed.contains(nd.taxon_id.as_str()) {
                    sys.initial_biomass[idx] = 0.0;
                    sys.growth_or_mortality[idx] = 0.0;
                    for j in 0..sys.species_names.len() {
                        sys.preference[idx][j] = 0.0;
                        sys.preference[j][idx] = 0.0;
                        sys.glv_alpha[idx][j] = 0.0;
                        sys.glv_alpha[j][idx] = 0.0;
                    }
                }
            }
            let traj = integrate_rk4(&sys)?;
            let total_b = traj.total_final_biomass;
            let pct = if base_bio > 1e-9 {
                100.0 * (total_b - base_bio) / base_bio
            } else {
                0.0
            };
            treatments.push(FactorialEffectSummary {
                factor_labels: labels,
                warming_applied: warm,
                surviving_species: traj.surviving_species,
                total_biomass_g_m2: total_b,
                delta_biomass_pct: pct,
            });
        }
    }

    let epistasis = if k >= 2 && treatments.len() >= 4 {
        let b0 = treatments[0].total_biomass_g_m2;
        let ba = treatments[1].total_biomass_g_m2;
        let bb = treatments[2].total_biomass_g_m2;
        let bab = treatments[3].total_biomass_g_m2;
        Some(bab - ba - bb + b0)
    } else {
        None
    };

    Ok(FactorialExperimentReport {
        web_name: web.label.clone(),
        baseline_biomass_g_m2: base_bio,
        non_additive_interaction_g_m2: epistasis,
        treatments,
    })
}
