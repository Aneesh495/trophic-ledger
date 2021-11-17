use serde::{Deserialize, Serialize};
use tl_traits::stoichiometric_guild_profile;
use tl_types::taxonomy::TaxonId;
use tl_types::traits::{MetabolicGroup, TrophicGuild};
use tl_types::{LedgerError, LedgerResult};

/// Threshold Elemental Ratio (`TER`) and growth-limiting element classification following
/// Sterner & Elser (2002) Ecological Stoichiometry.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StoichiometricLimitationReport {
    pub consumer_taxon_id: TaxonId,
    pub consumer_c_n_molar: f64,
    pub consumer_c_p_molar: f64,
    pub diet_c_n_molar: f64,
    pub diet_c_p_molar: f64,
    pub gross_growth_efficiency_c: f64,
    pub threshold_ter_c_n: f64,
    pub threshold_ter_c_p: f64,
    pub limiting_element: String,
    pub expected_efficiency_penalty: f64,
}

/// Evaluates whether a consumer feeding on resource tissue `(diet_c_n, diet_c_p)` is limited
/// by carbon energy or by nitrogen/phosphorus mineral imbalance.
pub fn evaluate_stoichiometric_limitation(
    consumer_taxon_id: TaxonId,
    consumer_guild: TrophicGuild,
    metabolic_group: MetabolicGroup,
    diet_c_n_molar: f64,
    diet_c_p_molar: f64,
    gge_carbon: f64,
    assimilation_n: f64,
    assimilation_p: f64,
) -> LedgerResult<StoichiometricLimitationReport> {
    if diet_c_n_molar <= 0.5 || diet_c_p_molar <= 1.0 {
        return Err(LedgerError::InvalidConfigValue {
            field: "diet_stoichiometry".into(),
            reason: "dietary C:N and C:P molar ratios must be strictly positive".into(),
        });
    }
    let profile = stoichiometric_guild_profile(consumer_guild, metabolic_group);
    let gge = gge_carbon.clamp(0.05, 0.70);
    let an = assimilation_n.clamp(0.20, 0.98);
    let ap = assimilation_p.clamp(0.20, 0.98);

    // Threshold Elemental Ratio: TER_{C:X} = (A_X / GGE_C) * Q_{C:X, consumer}
    let ter_cn = (an / gge) * profile.c_to_n_molar;
    let ter_cp = (ap / gge) * profile.c_to_p_molar;

    let n_ratio = diet_c_n_molar / ter_cn.max(1e-6);
    let p_ratio = diet_c_p_molar / ter_cp.max(1e-6);

    let (limiting, penalty) = if p_ratio > 1.0 && p_ratio >= n_ratio {
        ("phosphorus_limited", (1.0 - 1.0 / p_ratio).clamp(0.0, 0.85))
    } else if n_ratio > 1.0 {
        ("nitrogen_limited", (1.0 - 1.0 / n_ratio).clamp(0.0, 0.85))
    } else {
        ("carbon_energy_limited", 0.0)
    };

    Ok(StoichiometricLimitationReport {
        consumer_taxon_id,
        consumer_c_n_molar: profile.c_to_n_molar,
        consumer_c_p_molar: profile.c_to_p_molar,
        diet_c_n_molar,
        diet_c_p_molar,
        gross_growth_efficiency_c: gge,
        threshold_ter_c_n: ter_cn,
        threshold_ter_c_p: ter_cp,
        limiting_element: limiting.into(),
        expected_efficiency_penalty: penalty,
    })
}
