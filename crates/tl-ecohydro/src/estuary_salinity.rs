use serde::{Deserialize, Serialize};
use tl_types::{LedgerError, LedgerResult};

/// Remane estuarine salinity gradient diversity & marine-derived nutrient subsidy report.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EstuarySalinityProfile {
    pub salinity_psu: f64,
    pub relative_richness_remane: f64,
    pub freshwater_guild_share: f64,
    pub marine_guild_share: f64,
    pub brackish_ecocline_zone: String,
    pub anadromous_d15n_subsidy_permil: f64,
}

/// Evaluates Remane's Artenminimum biodiversity trough (5-8 PSU brackish bottleneck)
/// and anadromous spawner marine-derived nitrogen subsidy retention along an estuary.
pub fn evaluate_estuary_ecocline(
    salinity_psu: f64,
    spawner_run_kg_per_m2: f64,
) -> LedgerResult<EstuarySalinityProfile> {
    if !salinity_psu.is_finite() || !(0.0..=45.0).contains(&salinity_psu) {
        return Err(LedgerError::InvalidConfigValue {
            field: "salinity_psu".into(),
            reason: "salinity must be in [0, 45] PSU".into(),
        });
    }
    let fw_share = (-0.32 * salinity_psu).exp().clamp(0.0, 1.0);
    let mar_share = (1.0 - (-0.11 * (salinity_psu - 4.0).max(0.0)).exp()).clamp(0.0, 1.0);
    let true_brackish = (0.28 * (-((salinity_psu - 11.0).powi(2)) / 36.0).exp()).clamp(0.0, 0.30);
    let richness = (0.52 * fw_share + 0.65 * mar_share + true_brackish).clamp(0.22, 1.0);

    let zone = if salinity_psu < 0.5 {
        "tidal_freshwater"
    } else if salinity_psu < 5.0 {
        "oligohaline_transition"
    } else if salinity_psu <= 18.0 {
        "mesohaline_remane_minimum"
    } else if salinity_psu <= 30.0 {
        "polyhaline_bay"
    } else {
        "euhaline_marine"
    }
    .to_string();

    // Empirical Bilby/Helfield saturating riparian d15N enrichment from salmonid carrion flux
    let mdn_d15n = (4.8 * (1.0 - (-1.4 * spawner_run_kg_per_m2.max(0.0)).exp())).clamp(0.0, 5.0);

    Ok(EstuarySalinityProfile {
        salinity_psu,
        relative_richness_remane: richness,
        freshwater_guild_share: fw_share,
        marine_guild_share: mar_share,
        brackish_ecocline_zone: zone,
        anadromous_d15n_subsidy_permil: mdn_d15n,
    })
}
