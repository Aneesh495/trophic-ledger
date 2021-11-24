use serde::{Deserialize, Serialize};
use tl_types::{LedgerError, LedgerResult};

/// MacArthur & Wilson (1967) dynamic island biogeography equilibrium richness projection.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IslandEquilibriumResult {
    pub area_km2: f64,
    pub isolation_km: f64,
    pub mainland_pool_size: usize,
    pub colonization_rate_i: f64,
    pub extinction_rate_e: f64,
    pub equilibrium_richness_s_star: f64,
    pub species_turnover_rate_t_star: f64,
    pub predator_extinction_elevation: f64,
}

/// Computes equilibrium richness `S* = P * I / (I + E)` and species turnover rate `T*`
/// accounting for Holt trophic island biogeography (elevated extinction of higher trophic predators).
pub fn evaluate_island_equilibrium(
    area_km2: f64,
    isolation_km: f64,
    mainland_pool_size: usize,
    trophic_level_mean: f64,
) -> LedgerResult<IslandEquilibriumResult> {
    if area_km2 <= 0.0 || isolation_km < 0.0 || mainland_pool_size == 0 {
        return Err(LedgerError::InvalidConfigValue {
            field: "island_params".into(),
            reason: "positive island area, non-negative isolation, and non-empty mainland pool required".into(),
        });
    }
    let p = mainland_pool_size as f64;
    // Colonization decays exponentially with isolation distance; extinction decreases as A^-0.35 and increases at higher TL.
    let i_rate = (0.45 * (-0.008 * isolation_km).exp()).clamp(1e-4, 1.0);
    let tl_mult = (1.0 + 0.42 * (trophic_level_mean - 1.0).max(0.0)).clamp(1.0, 4.0);
    let e_rate = (0.55 * area_km2.powf(-0.35) * tl_mult).clamp(1e-4, 2.0);
    let s_star = p * (i_rate / (i_rate + e_rate));
    let t_star = (i_rate * e_rate / (i_rate + e_rate)) * p;

    Ok(IslandEquilibriumResult {
        area_km2,
        isolation_km,
        mainland_pool_size,
        colonization_rate_i: i_rate,
        extinction_rate_e: e_rate,
        equilibrium_richness_s_star: s_star,
        species_turnover_rate_t_star: t_star,
        predator_extinction_elevation: tl_mult,
    })
}
