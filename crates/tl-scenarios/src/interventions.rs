use rand::Rng;
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};
use tl_dynamics::stability::analyze_stability;
use tl_dynamics::{
    build_system_from_web, integrate_rk4, DynamicsFamily, DynamicsParameters, StabilityMetrics,
};
use tl_graph::FoodWeb;
use tl_types::{LedgerResult, TaxonId};

/// Ecological counterfactual intervention applied to a food web.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ScenarioIntervention {
    Baseline,
    SpeciesRemoval {
        taxon_id: TaxonId,
        label: String,
    },
    PrimaryProducerShock {
        capacity_scale: f64,
        label: String,
    },
    WarmingMetabolicShift {
        delta_celsius: f64,
        label: String,
    },
    HarvestingPress {
        prey_taxon_id: TaxonId,
        mortality_add: f64,
        label: String,
    },
}

impl ScenarioIntervention {
    pub fn name(&self) -> String {
        match self {
            Self::Baseline => "Baseline".to_string(),
            Self::SpeciesRemoval { label, .. } => label.clone(),
            Self::PrimaryProducerShock { label, .. } => label.clone(),
            Self::WarmingMetabolicShift { label, .. } => label.clone(),
            Self::HarvestingPress { label, .. } => label.clone(),
        }
    }
}

/// Explicitly declared dynamical parameter family tested across scenarios (Gate G04).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParameterFamilySpec {
    pub family_name: String,
    pub params: DynamicsParameters,
}

/// Per-species projected biomass change relative to unperturbed baseline.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpeciesProjectionDelta {
    pub taxon_id: String,
    pub accepted_name: String,
    pub baseline_biomass: f64,
    pub scenario_biomass: f64,
    pub relative_change: f64,
    pub extirpated: bool,
}

/// Bootstrap confidence interval summary across edge-weight and efficiency perturbations.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BootstrapScenarioStats {
    pub replicates: usize,
    pub surviving_mean: f64,
    pub surviving_ci95_low: f64,
    pub surviving_ci95_high: f64,
    pub total_biomass_mean: f64,
    pub total_biomass_sd: f64,
    pub spectral_abscissa_mean: f64,
}

/// Outcome of simulating one intervention under one declared parameter family.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScenarioOutcome {
    pub intervention_name: String,
    pub parameter_family: String,
    pub dynamics_family: DynamicsFamily,
    pub baseline_surviving: usize,
    pub scenario_surviving: usize,
    pub baseline_total_biomass: f64,
    pub scenario_total_biomass: f64,
    pub relative_total_biomass_change: f64,
    pub stability: StabilityMetrics,
    pub bootstrap: BootstrapScenarioStats,
    pub top_species_deltas: Vec<SpeciesProjectionDelta>,
    pub contrary_or_null_outcome: bool,
    pub interpretation_note: String,
}

/// Multi-family, multi-intervention counterfactual campaign report (Gate G04).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CounterfactualCampaignReport {
    pub web_label: String,
    pub parameter_families: Vec<ParameterFamilySpec>,
    pub outcomes: Vec<ScenarioOutcome>,
    pub contrary_outcomes_preserved: usize,
}

/// Runs counterfactual interventions across two declared parameter families (ATN + GLV)
/// with bootstrap assumption resampling, preserving null and contrary trophic cascades.
pub fn run_counterfactual_campaign(
    web: &FoodWeb,
    interventions: &[ScenarioIntervention],
    bootstrap_replicates: usize,
    seed: u64,
) -> LedgerResult<CounterfactualCampaignReport> {
    let families = vec![
        ParameterFamilySpec {
            family_name: "ATN-Bioenergetic-Allometric".to_string(),
            params: DynamicsParameters {
                family: DynamicsFamily::AllometricTrophicNetwork,
                horizon_years: 20.0,
                dt_years: 0.05,
                ..Default::default()
            },
        },
        ParameterFamilySpec {
            family_name: "GLV-LotkaVolterra-Reference".to_string(),
            params: DynamicsParameters {
                family: DynamicsFamily::GeneralizedLotkaVolterra,
                horizon_years: 20.0,
                dt_years: 0.05,
                ..Default::default()
            },
        },
    ];

    let mut outcomes = Vec::new();
    for fam in &families {
        let base_sys = build_system_from_web(web, fam.params.clone())?;
        let base_traj = integrate_rk4(&base_sys)?;

        for intv in interventions {
            let mut scen_sys = base_sys.clone();
            apply_intervention(web, &mut scen_sys, intv);
            let scen_traj = integrate_rk4(&scen_sys)?;
            let stability = analyze_stability(&scen_sys, &scen_traj.final_biomass)?;
            let bootstrap = run_bootstrap(
                web,
                &fam.params,
                intv,
                bootstrap_replicates.max(8),
                seed,
            )?;

            let mut deltas = Vec::with_capacity(web.species_count());
            for i in 0..web.species_count() {
                let b0 = base_traj.final_biomass[i];
                let b1 = scen_traj.final_biomass[i];
                let rel = if b0 > 1e-6 { (b1 - b0) / b0 } else { 0.0 };
                deltas.push(SpeciesProjectionDelta {
                    taxon_id: web.nodes[i].taxon_id.as_str().to_string(),
                    accepted_name: web.nodes[i].accepted_name.clone(),
                    baseline_biomass: b0,
                    scenario_biomass: b1,
                    relative_change: rel,
                    extirpated: b0 > 0.0 && b1 <= 0.0,
                });
            }
            deltas.sort_by(|a, b| {
                b.relative_change
                    .abs()
                    .partial_cmp(&a.relative_change.abs())
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
            deltas.truncate(8);

            let rel_total = if base_traj.total_final_biomass > 1e-6 {
                (scen_traj.total_final_biomass - base_traj.total_final_biomass)
                    / base_traj.total_final_biomass
            } else {
                0.0
            };

            // Null or contrary result: perturbation yields < 1% net biomass change or increases stability
            let contrary_or_null = !matches!(intv, ScenarioIntervention::Baseline)
                && (rel_total.abs() < 0.015
                    || (matches!(intv, ScenarioIntervention::SpeciesRemoval { .. })
                        && scen_traj.total_final_biomass > base_traj.total_final_biomass));

            let note = if contrary_or_null {
                format!(
                    "Null or compensatory cascade under {}: net biomass delta {:+.2}%",
                    fam.family_name,
                    rel_total * 100.0
                )
            } else {
                format!(
                    "Projected biomass shift {:+.2}%, surviving {}/{}",
                    rel_total * 100.0,
                    scen_traj.surviving_species,
                    web.species_count()
                )
            };

            outcomes.push(ScenarioOutcome {
                intervention_name: intv.name(),
                parameter_family: fam.family_name.clone(),
                dynamics_family: fam.params.family,
                baseline_surviving: base_traj.surviving_species,
                scenario_surviving: scen_traj.surviving_species,
                baseline_total_biomass: base_traj.total_final_biomass,
                scenario_total_biomass: scen_traj.total_final_biomass,
                relative_total_biomass_change: rel_total,
                stability,
                bootstrap,
                top_species_deltas: deltas,
                contrary_or_null_outcome: contrary_or_null,
                interpretation_note: note,
            });
        }
    }

    let contrary_count = outcomes
        .iter()
        .filter(|o| o.contrary_or_null_outcome)
        .count();

    Ok(CounterfactualCampaignReport {
        web_label: web.label.clone(),
        parameter_families: families,
        outcomes,
        contrary_outcomes_preserved: contrary_count,
    })
}

fn apply_intervention(
    web: &FoodWeb,
    sys: &mut tl_dynamics::TrophicOdeSystem,
    intv: &ScenarioIntervention,
) {
    match intv {
        ScenarioIntervention::Baseline => {}
        ScenarioIntervention::SpeciesRemoval { taxon_id, .. } => {
            if let Some(&idx) = web.taxon_to_idx.get(taxon_id) {
                sys.initial_biomass[idx] = 0.0;
            }
        }
        ScenarioIntervention::PrimaryProducerShock { capacity_scale, .. } => {
            let s = capacity_scale.clamp(0.05, 2.0);
            for i in 0..sys.is_basal.len() {
                if sys.is_basal[i] {
                    sys.carrying_capacity[i] *= s;
                }
            }
        }
        ScenarioIntervention::WarmingMetabolicShift { delta_celsius, .. } => {
            sys.params.temperature_kelvin = (sys.params.temperature_kelvin + delta_celsius).max(260.0);
            let mult = (delta_celsius * 0.065).exp().clamp(0.5, 2.5);
            for x in &mut sys.metabolic_rate_x {
                *x *= mult;
            }
        }
        ScenarioIntervention::HarvestingPress {
            prey_taxon_id,
            mortality_add,
            ..
        } => {
            if let Some(&idx) = web.taxon_to_idx.get(prey_taxon_id) {
                sys.growth_or_mortality[idx] -= mortality_add.max(0.0);
                sys.metabolic_rate_x[idx] += mortality_add.max(0.0);
            }
        }
    }
}

fn run_bootstrap(
    web: &FoodWeb,
    params: &DynamicsParameters,
    intv: &ScenarioIntervention,
    replicates: usize,
    seed: u64,
) -> LedgerResult<BootstrapScenarioStats> {
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let mut surv = Vec::with_capacity(replicates);
    let mut bms = Vec::with_capacity(replicates);
    let mut abs_list = Vec::with_capacity(replicates);

    let mut base_sys = build_system_from_web(web, params.clone())?;
    apply_intervention(web, &mut base_sys, intv);

    for _ in 0..replicates {
        let mut sys = base_sys.clone();
        for i in 0..sys.species_names.len() {
            if sys.initial_biomass[i] > 0.0 {
                sys.initial_biomass[i] *= rng.gen_range(0.85..1.15);
            }
            for j in 0..sys.species_names.len() {
                if sys.assimilation[i][j] > 0.0 {
                    let delta = rng.gen_range(-1.0..1.0) * sys.assimilation_sd[i][j];
                    sys.assimilation[i][j] = (sys.assimilation[i][j] + delta).clamp(0.05, 0.92);
                }
            }
        }
        let traj = integrate_rk4(&sys)?;
        let stab = analyze_stability(&sys, &traj.final_biomass)?;
        surv.push(traj.surviving_species as f64);
        bms.push(traj.total_final_biomass);
        abs_list.push(stab.spectral_abscissa);
    }

    surv.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let k = replicates as f64;
    let s_mean = surv.iter().sum::<f64>() / k;
    let bm_mean = bms.iter().sum::<f64>() / k;
    let bm_var = bms
        .iter()
        .map(|v| (v - bm_mean).powi(2))
        .sum::<f64>()
        / ((replicates.saturating_sub(1)).max(1) as f64);
    let abs_mean = abs_list.iter().sum::<f64>() / k;
    let lo_idx = ((replicates as f64) * 0.025).floor() as usize;
    let hi_idx = (((replicates as f64) * 0.975).ceil() as usize).min(replicates - 1);

    Ok(BootstrapScenarioStats {
        replicates,
        surviving_mean: s_mean,
        surviving_ci95_low: surv[lo_idx],
        surviving_ci95_high: surv[hi_idx],
        total_biomass_mean: bm_mean,
        total_biomass_sd: bm_var.sqrt(),
        spectral_abscissa_mean: abs_mean,
    })
}
