use serde::{Deserialize, Serialize};
use tl_dynamics::{build_system_from_web, integrate_rk4, DynamicsParameters};
use tl_graph::FoodWeb;
use tl_types::traits::TrophicGuild;
use tl_types::{LedgerResult, TaxonId};

/// Specification for introducing a non-native consumer or competitor into a resident food web.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvasionCandidate {
    pub species_name: String,
    pub body_mass_g: f64,
    pub guild: TrophicGuild,
    pub prey_taxon_ids: Vec<TaxonId>,
    pub initial_propagule_biomass: f64,
}

/// Ecological impact of introducing an invasive candidate into a resident web.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InvasionOutcome {
    pub invader_name: String,
    pub established: bool,
    pub invader_final_biomass: f64,
    pub resident_baseline_surviving: usize,
    pub resident_post_invasion_surviving: usize,
    pub secondary_extinctions: usize,
    pub biomass_displacement_pct: f64,
}

/// Simulates ecological establishment and resident secondary extinctions caused by introducing
/// a non-native species targeting `prey_taxon_ids`.
pub fn simulate_species_invasion(
    resident: &FoodWeb,
    candidate: &InvasionCandidate,
    params: &DynamicsParameters,
) -> LedgerResult<InvasionOutcome> {
    let base_sys = build_system_from_web(resident, params.clone())?;
    let base_traj = integrate_rk4(&base_sys)?;

    let n = resident.species_count();
    let mut names: Vec<&str> = resident
        .nodes
        .iter()
        .map(|nd| nd.accepted_name.as_str())
        .collect();
    names.push(candidate.species_name.as_str());

    let mut edges: Vec<(usize, usize, f64, f64)> = resident
        .edges
        .iter()
        .map(|e| (e.consumer_idx, e.resource_idx, e.weight, e.weight_sd))
        .collect();

    let inv_idx = n;
    for prey_id in &candidate.prey_taxon_ids {
        if let Some(&r_idx) = resident.taxon_to_idx.get(prey_id) {
            edges.push((inv_idx, r_idx, 5.0, 0.5));
        }
    }

    let mut aug_web = FoodWeb::from_raw_edges("invasion-augmented", &names, &edges);
    for (i, nd) in resident.nodes.iter().enumerate() {
        aug_web.nodes[i].body_mass_g = nd.body_mass_g;
        aug_web.nodes[i].guild = nd.guild;
        aug_web.nodes[i].mean_biomass_g_m2 = nd.mean_biomass_g_m2;
    }
    aug_web.nodes[inv_idx].body_mass_g = candidate.body_mass_g;
    aug_web.nodes[inv_idx].guild = candidate.guild;
    aug_web.nodes[inv_idx].mean_biomass_g_m2 = candidate.initial_propagule_biomass.max(0.2);

    let inv_sys = build_system_from_web(&aug_web, params.clone())?;
    let inv_traj = integrate_rk4(&inv_sys)?;

    let inv_final = inv_traj.final_biomass[inv_idx];
    let resident_post_surv = inv_traj.final_biomass[..n]
        .iter()
        .filter(|&&b| b > 0.0)
        .count();
    let resident_post_bm: f64 = inv_traj.final_biomass[..n].iter().sum();
    let secondary_extinctions = base_traj.surviving_species.saturating_sub(resident_post_surv);
    let displacement = if base_traj.total_final_biomass > 1e-6 {
        ((resident_post_bm - base_traj.total_final_biomass) / base_traj.total_final_biomass) * 100.0
    } else {
        0.0
    };

    Ok(InvasionOutcome {
        invader_name: candidate.species_name.clone(),
        established: inv_final > candidate.initial_propagule_biomass * 0.25,
        invader_final_biomass: inv_final,
        resident_baseline_surviving: base_traj.surviving_species,
        resident_post_invasion_surviving: resident_post_surv,
        secondary_extinctions,
        biomass_displacement_pct: displacement,
    })
}
