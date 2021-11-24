use serde::{Deserialize, Serialize};
use tl_types::{LedgerError, LedgerResult};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ThermalRefugeStatus {
    pub stream_temp_c: f64,
    pub dissolved_oxygen_mg_l: f64,
    pub oxythermal_habitat_suitability: f64,
    pub coldwater_salmonid_squeeze: bool,
    pub physiological_stress_note: String,
}

/// Evaluates coupled temperature-oxygen oxythermal niche viability for cold-water stenotherms.
pub fn assess_coldwater_refuge_squeeze(
    stream_temp_c: f64,
    dissolved_oxygen_mg_l: f64,
) -> LedgerResult<ThermalRefugeStatus> {
    if !stream_temp_c.is_finite() || !dissolved_oxygen_mg_l.is_finite() || dissolved_oxygen_mg_l < 0.0 {
        return Err(LedgerError::InvalidConfigValue {
            field: "oxythermal".into(),
            reason: "finite temperature and non-negative dissolved oxygen required".into(),
        });
    }
    let temp_fit = (-(stream_temp_c - 12.5).powi(2) / (2.0 * 5.0_f64.powi(2))).exp();
    let do_fit = (1.0 / (1.0 + (-(dissolved_oxygen_mg_l - 6.2) * 1.4).exp())).clamp(0.0, 1.0);
    let hsi = (temp_fit * do_fit).sqrt().clamp(0.0, 1.0);
    let squeeze = stream_temp_c > 19.5 || dissolved_oxygen_mg_l < 5.5;
    let note = if squeeze {
        "oxythermal refuge squeeze active: thermal/hypoxic threshold exceeded"
    } else if hsi > 0.75 {
        "optimal cold-water trophic corridor"
    } else {
        "suboptimal thermal-metabolic margin"
    }
    .into();

    Ok(ThermalRefugeStatus {
        stream_temp_c,
        dissolved_oxygen_mg_l,
        oxythermal_habitat_suitability: hsi,
        coldwater_salmonid_squeeze: squeeze,
        physiological_stress_note: note,
    })
}
