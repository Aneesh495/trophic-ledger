use serde::{Deserialize, Serialize};
use tl_traits::stoichiometric_guild_profile;
use tl_types::taxonomy::TaxonId;
use tl_types::traits::{MetabolicGroup, TrophicGuild};
use tl_types::{LedgerError, LedgerResult};

/// Homeostatic consumer nutrient excretion budget (molar N:P recycled back into ambient pool).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ConsumerExcretionBudget {
    pub consumer_taxon_id: TaxonId,
    pub c_intake_mmol_day: f64,
    pub n_excreted_mmol_day: f64,
    pub p_excreted_mmol_day: f64,
    pub excreted_n_p_molar_ratio: Option<f64>,
    pub somatic_growth_c_mmol_day: f64,
}

/// Solves Liebig-homeostatic mass balance partitioning C intake into somatic growth + respiration
/// while excreting surplus ingested N and P at consumer homeostasis (`Q_consumer`).
pub fn compute_consumer_excretion_stoichiometry(
    consumer_taxon_id: TaxonId,
    consumer_guild: TrophicGuild,
    metabolic_group: MetabolicGroup,
    c_intake_mmol_day: f64,
    diet_c_n: f64,
    diet_c_p: f64,
    gge_c_max: f64,
) -> LedgerResult<ConsumerExcretionBudget> {
    if c_intake_mmol_day < 0.0 || diet_c_n <= 0.5 || diet_c_p <= 1.0 {
        return Err(LedgerError::InvalidConfigValue {
            field: "excretion_budget".into(),
            reason: "non-negative intake and positive dietary C:N / C:P required".into(),
        });
    }
    let profile = stoichiometric_guild_profile(consumer_guild, metabolic_group);
    let n_intake = c_intake_mmol_day / diet_c_n;
    let p_intake = c_intake_mmol_day / diet_c_p;

    let c_cap_from_c = c_intake_mmol_day * gge_c_max.clamp(0.05, 0.70);
    let c_cap_from_n = n_intake * 0.85 * profile.c_to_n_molar;
    let c_cap_from_p = p_intake * 0.85 * profile.c_to_p_molar;
    let growth_c = c_cap_from_c.min(c_cap_from_n).min(c_cap_from_p);

    let growth_n = growth_c / profile.c_to_n_molar;
    let growth_p = growth_c / profile.c_to_p_molar;

    let n_excreted = (n_intake - growth_n).max(0.0);
    let p_excreted = (p_intake - growth_p).max(0.0);
    let np_ratio = if p_excreted > 1e-12 {
        Some(n_excreted / p_excreted)
    } else {
        None
    };

    Ok(ConsumerExcretionBudget {
        consumer_taxon_id,
        c_intake_mmol_day,
        n_excreted_mmol_day: n_excreted,
        p_excreted_mmol_day: p_excreted,
        excreted_n_p_molar_ratio: np_ratio,
        somatic_growth_c_mmol_day: growth_c,
    })
}
