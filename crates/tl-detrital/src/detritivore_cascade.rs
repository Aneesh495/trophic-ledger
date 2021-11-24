use serde::{Deserialize, Serialize};
use tl_types::{LedgerError, LedgerResult};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DetritalFragmentationCascade {
    pub cpom_input_g_m2: f64,
    pub shredder_assimilated_g_m2: f64,
    pub fpom_generated_for_collectors_g_m2: f64,
    pub microbial_respired_co2_c_g_m2: f64,
    pub facilitation_efficiency: f64,
}

/// Models stream/forest detrital processing chains where shredders convert Coarse Particulate
/// Organic Matter (`CPOM`) into consumer biomass + Fine POM (`FPOM`) facilitating downstream collectors.
pub fn model_cpom_fpom_fragmentation(
    cpom_input_g_m2: f64,
    shredder_consumption_frac: f64,
    shredder_assimilation_eff: f64,
) -> LedgerResult<DetritalFragmentationCascade> {
    if cpom_input_g_m2 < 0.0 || shredder_consumption_frac < 0.0 || shredder_assimilation_eff < 0.0 {
        return Err(LedgerError::InvalidConfigValue {
            field: "cpom_fragmentation".into(),
            reason: "non-negative CPOM mass and rates required".into(),
        });
    }
    let f_cons = shredder_consumption_frac.clamp(0.0, 0.95);
    let e_ass = shredder_assimilation_eff.clamp(0.05, 0.50);
    let ingested = cpom_input_g_m2 * f_cons;
    let assimilated = ingested * e_ass;
    let fecal_fpom = ingested * (1.0 - e_ass) + cpom_input_g_m2 * (1.0 - f_cons) * 0.25;
    let respired_c = (cpom_input_g_m2 - assimilated - fecal_fpom).max(0.0) * 0.45;
    let fac_eff = if cpom_input_g_m2 > 1e-9 {
        fecal_fpom / cpom_input_g_m2
    } else {
        0.0
    };

    Ok(DetritalFragmentationCascade {
        cpom_input_g_m2,
        shredder_assimilated_g_m2: assimilated,
        fpom_generated_for_collectors_g_m2: fecal_fpom,
        microbial_respired_co2_c_g_m2: respired_c,
        facilitation_efficiency: fac_eff,
    })
}
