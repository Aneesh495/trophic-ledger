use serde::{Deserialize, Serialize};
use tl_types::{LedgerError, LedgerResult};

/// Longitudinal Vannote et al. (1980) River Continuum Concept community guild profile.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RiverReachContinuum {
    pub strahler_order: u8,
    pub canopy_cover_fraction: f64,
    pub production_to_respiration_ratio: f64,
    pub shredder_fraction: f64,
    pub grazer_scraper_fraction: f64,
    pub collector_fraction: f64,
    pub predator_fraction: f64,
    pub metabolic_regime: String,
}

/// Evaluates longitudinal functional-feeding-group transitions and P/R autotrophy
/// across Strahler stream orders 1 (shaded headwater) to 8+ (large turbid river).
pub fn compute_river_continuum_profile(
    strahler_order: u8,
    riparian_canopy_override: Option<f64>,
) -> LedgerResult<RiverReachContinuum> {
    if strahler_order == 0 || strahler_order > 12 {
        return Err(LedgerError::InvalidConfigValue {
            field: "strahler_order".into(),
            reason: "Strahler stream order must be in 1..=12".into(),
        });
    }
    let ord = strahler_order as f64;
    let canopy = riparian_canopy_override
        .unwrap_or_else(|| (0.92 * (-0.38 * (ord - 1.0)).exp()).clamp(0.02, 0.95))
        .clamp(0.0, 1.0);

    // P/R peaks in open mid-order reaches (order 4-6), heterotrophic (< 1) in shaded headwaters & deep turbid rivers.
    let turbidity_atten = (-0.28 * (ord - 5.5).max(0.0)).exp();
    let pr_ratio = ((1.0 - canopy) * 1.65 * turbidity_atten + 0.35).clamp(0.25, 1.85);

    let shredders = (0.36 * (-0.42 * (ord - 1.0)).exp()).clamp(0.02, 0.45);
    let grazers = (0.32 * (-(ord - 4.2).powi(2) / 5.5).exp()).clamp(0.04, 0.35);
    let predators = (0.14 + 0.012 * ord).clamp(0.12, 0.25);
    let collectors = (1.0 - shredders - grazers - predators).max(0.15);
    let norm = shredders + grazers + collectors + predators;

    let regime = if pr_ratio >= 1.0 {
        "autotrophic_periphyton_driven"
    } else if strahler_order <= 3 {
        "heterotrophic_allochthonous_leaf_litter"
    } else {
        "heterotrophic_fdom_turbid_transport"
    }
    .into();

    Ok(RiverReachContinuum {
        strahler_order,
        canopy_cover_fraction: canopy,
        production_to_respiration_ratio: pr_ratio,
        shredder_fraction: shredders / norm,
        grazer_scraper_fraction: grazers / norm,
        collector_fraction: collectors / norm,
        predator_fraction: predators / norm,
        metabolic_regime: regime,
    })
}
