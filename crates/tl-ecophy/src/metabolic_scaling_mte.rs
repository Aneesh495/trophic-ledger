use serde::{Deserialize, Serialize};
use tl_types::{LedgerError, LedgerResult};

/// Boltzmann constant in electron-volts per Kelvin (`8.617333262e-5 eV K^-1`).
pub const BOLTZMANN_EV_K: f64 = 8.617_333_262e-5;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MteMetabolicEstimate {
    pub body_mass_g: f64,
    pub temperature_c: f64,
    pub activation_energy_ev: f64,
    pub whole_organism_rate_watts: f64,
    pub mass_specific_rate_watts_g: f64,
    pub bergmann_projected_mass_g: f64,
}

/// Evaluates Brown et al. (2004) Metabolic Theory of Ecology power-Arrhenius rate
/// `B = b0 * M^{0.75} * exp(-E / (k * T_K))` alongside Atkinson-Bergmann warming size reduction.
pub fn arrhenius_mte_rate(
    body_mass_g: f64,
    temperature_c: f64,
    activation_energy_ev: f64,
    normalization_b0: f64,
) -> LedgerResult<MteMetabolicEstimate> {
    if body_mass_g <= 0.0 || !temperature_c.is_finite() || temperature_c < -50.0 || temperature_c > 70.0 {
        return Err(LedgerError::InvalidConfigValue {
            field: "mte_params".into(),
            reason: "positive mass and plausible ecological temperature [-50, 70] C required".into(),
        });
    }
    let tk = temperature_c + 273.15;
    let t_ref = 288.15; // 15 C reference
    let e = activation_energy_ev.clamp(0.2, 1.2);
    let boltz = (-e * (1.0 / tk - 1.0 / t_ref) / BOLTZMANN_EV_K).exp();
    let b_tot = normalization_b0.max(1e-6) * body_mass_g.powf(0.75) * boltz;
    let b_spec = b_tot / body_mass_g;
    let shrunk = predict_bergmann_warming_mass_g(body_mass_g, temperature_c - 15.0, -0.025);

    Ok(MteMetabolicEstimate {
        body_mass_g,
        temperature_c,
        activation_energy_ev: e,
        whole_organism_rate_watts: b_tot,
        mass_specific_rate_watts_g: b_spec,
        bergmann_projected_mass_g: shrunk,
    })
}

/// Applies the empirical temperature-size rule (`~ -2.5%` adult body mass per +1 C in ectotherms).
pub fn predict_bergmann_warming_mass_g(
    baseline_mass_g: f64,
    delta_temp_c: f64,
    fractional_shift_per_c: f64,
) -> f64 {
    (baseline_mass_g * (1.0 + fractional_shift_per_c * delta_temp_c)).clamp(baseline_mass_g * 0.25, baseline_mass_g * 2.5)
}
