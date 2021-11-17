use serde::{Deserialize, Serialize};
use tl_types::{LedgerError, LedgerResult};

/// Detrital organic matter cohort characterized by lignin:N recalcitrance and decay constant.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DetritusCohort {
    pub label: String,
    pub initial_mass_g_m2: f64,
    pub reference_k_per_year: f64,
    pub reference_temp_c: f64,
    pub q10_sensitivity: f64,
    pub c_n_ratio: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DecompositionKineticResult {
    pub label: String,
    pub temperature_c: f64,
    pub adjusted_k_per_year: f64,
    pub half_life_years: f64,
    pub remaining_mass_g_m2: f64,
    pub mineralized_carbon_g_m2: f64,
    pub microbial_n_immobilized: bool,
}

/// Integrates first-order exponential detritus breakdown `M(t) = M0 exp(-k(T) * t)` with `Q10` thermal scaling.
pub fn simulate_detrital_decomposition(
    cohort: &DetritusCohort,
    temperature_c: f64,
    horizon_years: f64,
) -> LedgerResult<DecompositionKineticResult> {
    if cohort.initial_mass_g_m2 < 0.0 || cohort.reference_k_per_year <= 0.0 || horizon_years < 0.0 {
        return Err(LedgerError::InvalidConfigValue {
            field: "decomposition".into(),
            reason: "positive reference decay rate and non-negative mass/horizon required".into(),
        });
    }
    let dt = (temperature_c - cohort.reference_temp_c) / 10.0;
    let k_adj = cohort.reference_k_per_year * cohort.q10_sensitivity.clamp(1.1, 4.0).powf(dt);
    let rem = cohort.initial_mass_g_m2 * (-k_adj * horizon_years).exp();
    let half_life = std::f64::consts::LN_2 / k_adj;
    // Above critical litter C:N (~25-30), heterotrophic bacteria immobilize inorganic N from porewater.
    let immob = cohort.c_n_ratio > 28.0;

    Ok(DecompositionKineticResult {
        label: cohort.label.clone(),
        temperature_c,
        adjusted_k_per_year: k_adj,
        half_life_years: half_life,
        remaining_mass_g_m2: rem,
        mineralized_carbon_g_m2: (cohort.initial_mass_g_m2 - rem) * 0.48,
        microbial_n_immobilized: immob,
    })
}
