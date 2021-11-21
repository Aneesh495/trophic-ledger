use serde::{Deserialize, Serialize};
use tl_types::{LedgerError, LedgerResult};

/// Physicochemical profile of a hydrophobic persistent organic or organometallic contaminant.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChemicalCompoundProfile {
    pub compound_name: String,
    pub log_kow: f64,
    pub lipid_partition_efficiency: f64,
    pub metabolic_elimination_k_day: f64,
    pub reference_threshold_ug_g_lipid: f64,
}

impl ChemicalCompoundProfile {
    /// Default persistent methylmercury / PCB-153 ecological benchmark parameterization.
    pub fn pcb_153() -> Self {
        Self {
            compound_name: "PCB-153".into(),
            log_kow: 6.9,
            lipid_partition_efficiency: 0.72,
            metabolic_elimination_k_day: 0.002,
            reference_threshold_ug_g_lipid: 5.0,
        }
    }

    pub fn methylmercury() -> Self {
        Self {
            compound_name: "Methylmercury (MeHg+)".into(),
            log_kow: 4.5,
            lipid_partition_efficiency: 0.85,
            metabolic_elimination_k_day: 0.0035,
            reference_threshold_ug_g_lipid: 2.2,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TissueBiomagnificationFactor {
    pub compound_name: String,
    pub bmf_lipid_normalized: f64,
    pub dietary_uptake_rate_day: f64,
    pub total_elimination_rate_day: f64,
    pub magnifies: bool,
}

/// Estimates one-step consumer/prey biomagnification factor (`BMF_L`) from Arnot & Gobas (2004)
/// kinetic mass balance balancing dietary lipid assimilation against gill/fecal/metabolic loss.
pub fn estimate_tissue_bmf(
    compound: &ChemicalCompoundProfile,
    dietary_ingestion_g_g_day: f64,
    growth_dilution_k_day: f64,
    ectotherm: bool,
) -> LedgerResult<TissueBiomagnificationFactor> {
    if !compound.log_kow.is_finite() || dietary_ingestion_g_g_day < 0.0 || growth_dilution_k_day < 0.0 {
        return Err(LedgerError::InvalidConfigValue {
            field: "bioaccumulation_params".into(),
            reason: "finite log_Kow and non-negative ingestion/growth rates required".into(),
        });
    }
    let kow = 10.0_f64.powf(compound.log_kow.clamp(0.0, 10.0));
    let e_d = compound.lipid_partition_efficiency.clamp(0.05, 0.95);
    let k_diet = e_d * dietary_ingestion_g_g_day;
    // Respiratory/fecal diffusive elimination inversely scales with log K_ow; endotherms incur higher fecal loss.
    let gill_fecal = if ectotherm {
        0.18 / kow.powf(0.28).max(1.0)
    } else {
        0.42 / kow.powf(0.24).max(1.0)
    };
    let k_tot = (gill_fecal + compound.metabolic_elimination_k_day.max(0.0) + growth_dilution_k_day).max(1e-5);
    let bmf = (k_diet / k_tot).clamp(0.0, 100.0);

    Ok(TissueBiomagnificationFactor {
        compound_name: compound.compound_name.clone(),
        bmf_lipid_normalized: bmf,
        dietary_uptake_rate_day: k_diet,
        total_elimination_rate_day: k_tot,
        magnifies: bmf > 1.0,
    })
}
