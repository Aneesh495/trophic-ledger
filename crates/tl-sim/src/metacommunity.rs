use serde::{Deserialize, Serialize};
use tl_dynamics::{build_system_from_web, eval_rhs, DynamicsParameters};
use tl_graph::FoodWeb;
use tl_spatial::haversine_km;
use tl_types::{LedgerError, LedgerResult};

/// Habitat patch in a spatially coupled trophic metacommunity.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetacommunityPatch {
    pub patch_id: String,
    pub lat: f64,
    pub lon: f64,
    pub habitat_quality: f64,
    pub dispersal_barrier: bool,
}

/// Configuration for multi-patch food-web metacommunity simulation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetacommunityConfig {
    pub base_dispersal_rate: f64,
    pub horizon_years: f64,
    pub dt_years: f64,
}

impl Default for MetacommunityConfig {
    fn default() -> Self {
        Self {
            base_dispersal_rate: 0.08,
            horizon_years: 15.0,
            dt_years: 0.05,
        }
    }
}

/// Per-patch biomass and persistence outcome after spatial coupling.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PatchOutcome {
    pub patch_id: String,
    pub habitat_quality: f64,
    pub isolated_surviving: usize,
    pub coupled_surviving: usize,
    pub rescue_effect_species: i64,
    pub total_biomass_g_m2: f64,
}

/// Multi-patch metacommunity simulation summary quantifying spatial rescue effects.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MetacommunityReport {
    pub patch_count: usize,
    pub species_count: usize,
    pub total_rescue_gain: i64,
    pub patches: Vec<PatchOutcome>,
}

/// Simulates a spatially coupled multi-patch metacommunity where species disperse across
/// habitat patches exponentially with `exp(-distance_km / characteristic_dispersal_km)`.
pub fn simulate_metacommunity(
    web: &FoodWeb,
    patches: &[MetacommunityPatch],
    dispersal_km_per_species: &[f64],
    cfg: &MetacommunityConfig,
) -> LedgerResult<MetacommunityReport> {
    let p_cnt = patches.len();
    let s_cnt = web.species_count();
    if p_cnt == 0 || s_cnt == 0 {
        return Ok(MetacommunityReport {
            patch_count: p_cnt,
            species_count: s_cnt,
            total_rescue_gain: 0,
            patches: Vec::new(),
        });
    }

    let mut patch_systems = Vec::with_capacity(p_cnt);
    let mut isolated_surv = Vec::with_capacity(p_cnt);
    for patch in patches {
        let mut params = DynamicsParameters::default();
        params.carrying_capacity *= patch.habitat_quality.clamp(0.1, 2.0);
        params.horizon_years = cfg.horizon_years;
        params.dt_years = cfg.dt_years;
        let sys = build_system_from_web(web, params)?;
        let iso_traj = tl_dynamics::integrate_rk4(&sys)?;
        isolated_surv.push(iso_traj.surviving_species);
        patch_systems.push(sys);
    }

    // Build patch-to-patch distance matrix
    let mut dist = vec![vec![0.0; p_cnt]; p_cnt];
    for a in 0..p_cnt {
        for b in 0..p_cnt {
            dist[a][b] = haversine_km(patches[a].lat, patches[a].lon, patches[b].lat, patches[b].lon);
        }
    }

    // Coupled Euler/RK2 integration over patches x species
    let steps = ((cfg.horizon_years / cfg.dt_years).ceil() as usize).max(1);
    let dt = cfg.dt_years;
    let mut state: Vec<Vec<f64>> = patch_systems
        .iter()
        .map(|s| s.initial_biomass.clone())
        .collect();

    for _ in 0..steps {
        let mut next_state = state.clone();
        for p in 0..p_cnt {
            let local_rhs = eval_rhs(&patch_systems[p], &state[p])?;
            for i in 0..s_cnt {
                let d_scale = dispersal_km_per_species
                    .get(i)
                    .copied()
                    .unwrap_or(10.0)
                    .max(0.5);
                let mut migration = 0.0;
                if !patches[p].dispersal_barrier {
                    for q in 0..p_cnt {
                        if q == p || patches[q].dispersal_barrier {
                            continue;
                        }
                        let kernel = cfg.base_dispersal_rate * (-dist[p][q] / d_scale).exp();
                        migration += kernel * (state[q][i] - state[p][i]);
                    }
                }
                let updated = state[p][i] + dt * (local_rhs[i] + migration);
                if !updated.is_finite() {
                    return Err(LedgerError::NumericInstability {
                        stage: "metacommunity".into(),
                        reason: "non-finite coupled biomass".into(),
                    });
                }
                next_state[p][i] = if updated < 1e-4 { 0.0 } else { updated };
            }
        }
        state = next_state;
    }

    let mut patch_outcomes = Vec::with_capacity(p_cnt);
    let mut total_rescue = 0i64;
    for p in 0..p_cnt {
        let coupled_surv = state[p].iter().filter(|&&b| b > 0.0).count();
        let rescue = (coupled_surv as i64) - (isolated_surv[p] as i64);
        total_rescue += rescue;
        patch_outcomes.push(PatchOutcome {
            patch_id: patches[p].patch_id.clone(),
            habitat_quality: patches[p].habitat_quality,
            isolated_surviving: isolated_surv[p],
            coupled_surviving: coupled_surv,
            rescue_effect_species: rescue,
            total_biomass_g_m2: state[p].iter().sum(),
        });
    }

    Ok(MetacommunityReport {
        patch_count: p_cnt,
        species_count: s_cnt,
        total_rescue_gain: total_rescue,
        patches: patch_outcomes,
    })
}
