use serde::{Deserialize, Serialize};
use tl_types::{LedgerError, LedgerResult};

/// Pelagic-benthic nutrient coupling & sediment redox P-release model following Vollenweider / Redfield.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PelagicBenthicBudget {
    pub pelagic_pom_sinking_mmol_c_m2_d: f64,
    pub sediment_oxygen_demand_mmol_m2_d: f64,
    pub bottom_dissolved_oxygen_mg_l: f64,
    pub internal_p_loading_mmol_m2_d: f64,
    pub redfield_n_p_deviation: f64,
    pub eutrophication_feedback: String,
}

/// Evaluates benthic sediment oxygen demand and iron-bound internal phosphorus release
/// when bottom water becomes hypoxic (`DO < 2.0 mg/L`) under excess organic sinking flux.
pub fn evaluate_pelagic_benthic_coupling(
    sinking_pom_mmol_c_m2_d: f64,
    bottom_do_mg_l: f64,
    ambient_no3_umol_l: f64,
    ambient_po4_umol_l: f64,
) -> LedgerResult<PelagicBenthicBudget> {
    if sinking_pom_mmol_c_m2_d < 0.0 || bottom_do_mg_l < 0.0 || ambient_po4_umol_l <= 0.0 {
        return Err(LedgerError::InvalidConfigValue {
            field: "pelagic_benthic".into(),
            reason: "non-negative sinking flux/DO and positive PO4 concentration required".into(),
        });
    }
    let sod = sinking_pom_mmol_c_m2_d * 1.3;
    // Hypoxic iron-oxyhydroxide reduction liberates legacy sediment phosphate exponentially below 2 mg/L DO.
    let anoxia_factor = 1.0 / (1.0 + ((bottom_do_mg_l - 2.0) * 2.5).exp());
    let p_release = (sinking_pom_mmol_c_m2_d / 106.0) * (0.25 + 3.8 * anoxia_factor);
    let obs_np = ambient_no3_umol_l / ambient_po4_umol_l;
    let redfield_dev = obs_np - 16.0;

    let feedback = if bottom_do_mg_l < 2.0 && p_release > 0.25 {
        "hysteretic_anoxic_p_release_loop"
    } else if redfield_dev < -4.0 {
        "nitrogen_deficit_cyanobacteria_risk"
    } else {
        "oxic_pelagic_benthic_coupled"
    }
    .into();

    Ok(PelagicBenthicBudget {
        pelagic_pom_sinking_mmol_c_m2_d: sinking_pom_mmol_c_m2_d,
        sediment_oxygen_demand_mmol_m2_d: sod,
        bottom_dissolved_oxygen_mg_l: bottom_do_mg_l,
        internal_p_loading_mmol_m2_d: p_release,
        redfield_n_p_deviation: redfield_dev,
        eutrophication_feedback: feedback,
    })
}
