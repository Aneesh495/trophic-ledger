use serde::{Deserialize, Serialize};

/// Reference dynamical model family for ecological projections.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DynamicsFamily {
    GeneralizedLotkaVolterra,
    AllometricTrophicNetwork,
}

/// Explicitly declared dynamical parameters for food-web ODE integration.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DynamicsParameters {
    pub family: DynamicsFamily,
    pub carrying_capacity: f64,
    pub basal_growth_rate: f64,
    pub half_saturation_b0: f64,
    pub hill_exponent_q: f64,
    pub predator_interference_c: f64,
    pub attack_rate_scale: f64,
    pub uniform_transfer_efficiency: Option<f64>,
    pub temperature_kelvin: f64,
    pub extinction_floor: f64,
    pub horizon_years: f64,
    pub dt_years: f64,
}

impl Default for DynamicsParameters {
    fn default() -> Self {
        Self {
            family: DynamicsFamily::AllometricTrophicNetwork,
            carrying_capacity: 120.0,
            basal_growth_rate: 1.4,
            half_saturation_b0: 18.0,
            hill_exponent_q: 1.35,
            predator_interference_c: 0.15,
            attack_rate_scale: 0.045,
            uniform_transfer_efficiency: None,
            temperature_kelvin: 288.15,
            extinction_floor: 1e-4,
            horizon_years: 25.0,
            dt_years: 0.05,
        }
    }
}

impl DynamicsParameters {
    /// Returns Boltzmann-Arrhenius metabolic multiplier relative to 15 C (288.15 K).
    pub fn thermal_rate_multiplier(&self) -> f64 {
        let ea_ev = 0.63;
        let k_b = 8.617333262e-5;
        let t_ref = 288.15;
        let exponent = -(ea_ev / k_b) * (1.0 / self.temperature_kelvin.max(250.0) - 1.0 / t_ref);
        exponent.clamp(-2.5, 2.5).exp()
    }
}
