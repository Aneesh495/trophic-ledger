use serde::{Deserialize, Serialize};
use tl_types::{LedgerError, LedgerResult};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SoilMicrobialLoopSummary {
    pub fungal_to_bacterial_ratio: f64,
    pub bacteria_c_n: f64,
    pub fungi_c_n: f64,
    pub net_n_mineralized_mg_kg_day: f64,
    pub microbivore_loop_multiplier: f64,
    pub soil_web_pathway: String,
}

/// Evaluates fungal-vs-bacterial biomass partitioning and protozoan/nematode grazing release
/// of plant-available ammonium (`N` mineralization from microbial C:N differential).
pub fn evaluate_fungal_bacterial_mineralization(
    fungal_biomass_ug_g: f64,
    bacterial_biomass_ug_g: f64,
    substrate_c_n: f64,
    microbivore_grazing_rate_day: f64,
) -> LedgerResult<SoilMicrobialLoopSummary> {
    if fungal_biomass_ug_g < 0.0
        || bacterial_biomass_ug_g <= 0.0
        || substrate_c_n <= 1.0
        || microbivore_grazing_rate_day < 0.0
    {
        return Err(LedgerError::InvalidConfigValue {
            field: "microbial_loop".into(),
            reason: "positive bacterial biomass and C:N > 1 required".into(),
        });
    }
    let fb = fungal_biomass_ug_g / bacterial_biomass_ug_g;
    let bac_cn = 5.2;
    let fun_cn = 10.5;
    let microbivore_cn = 7.5;

    let bact_n_pool = bacterial_biomass_ug_g / bac_cn;
    let fung_n_pool = fungal_biomass_ug_g / fun_cn;
    // Grazing release occurs because bacteria (~5.2 C:N) are N-richer than grazer assimilation (~7.5).
    let exc_bact = bact_n_pool * microbivore_grazing_rate_day * (1.0 - bac_cn / microbivore_cn);
    let exc_fung = fung_n_pool * microbivore_grazing_rate_day * 0.25;
    let substrate_mod = (25.0 / substrate_c_n).clamp(0.25, 1.5);
    let net_n = (exc_bact + exc_fung) * substrate_mod;

    let pathway = if fb > 1.5 {
        "fungal_slow_retentive_forest"
    } else if fb >= 0.5 {
        "balanced_fungal_bacterial"
    } else {
        "bacterial_fast_mineralizing_grassland"
    }
    .into();

    Ok(SoilMicrobialLoopSummary {
        fungal_to_bacterial_ratio: fb,
        bacteria_c_n: bac_cn,
        fungi_c_n: fun_cn,
        net_n_mineralized_mg_kg_day: net_n.max(0.0),
        microbivore_loop_multiplier: 1.0 + 1.8 * microbivore_grazing_rate_day,
        soil_web_pathway: pathway,
    })
}
