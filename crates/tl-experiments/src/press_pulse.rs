use serde::{Deserialize, Serialize};
use tl_dynamics::{build_system_from_web, integrate_rk4, DynamicsFamily, DynamicsParameters};
use tl_graph::FoodWeb;
use tl_types::LedgerResult;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PerturbationRegime {
    PulseAcuteShock,
    PressChronicStress,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PressPulseTrajectory {
    pub regime: PerturbationRegime,
    pub surviving_species: usize,
    pub nadir_biomass_g_m2: f64,
    pub terminal_biomass_g_m2: f64,
    pub recovery_fraction: f64,
    pub return_half_life_years: Option<f64>,
    pub resistance_index: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PressPulseComparison {
    pub web_name: String,
    pub baseline_terminal_biomass: f64,
    pub pulse: PressPulseTrajectory,
    pub press: PressPulseTrajectory,
    pub hysteresis_gap_g_m2: f64,
}

fn state_total(s: &[f64]) -> f64 {
    s.iter().sum()
}

/// Contrasts acute pulse mortality shock against sustained press warming/carrying-capacity stress
/// using verified ATN bioenergetic integration.
pub fn compare_press_vs_pulse(
    web: &FoodWeb,
    params: &DynamicsParameters,
    shock_intensity: f64,
) -> LedgerResult<PressPulseComparison> {
    let mut base_params = params.clone();
    base_params.family = DynamicsFamily::AllometricTrophicNetwork;
    let base_sys = build_system_from_web(web, base_params.clone())?;
    let base_traj = integrate_rk4(&base_sys)?;
    let base_final = base_traj.total_final_biomass;

    let keep = (1.0 - shock_intensity.clamp(0.1, 0.85)).max(0.1);

    // 1. Pulse: instantaneous biomass drop on initial conditions, then unperturbed recovery
    let mut pulse_sys = base_sys.clone();
    for (i, b0) in pulse_sys.initial_biomass.iter_mut().enumerate() {
        if i % 2 == 0 {
            *b0 *= keep;
        }
    }
    let pulse_traj = integrate_rk4(&pulse_sys)?;
    let pulse_nadir = pulse_traj
        .states
        .iter()
        .map(|s| state_total(s))
        .fold(f64::INFINITY, f64::min);
    let pulse_final = pulse_traj.total_final_biomass;

    let mid_target = pulse_nadir + 0.5 * (base_final - pulse_nadir).max(0.0);
    let half_life = pulse_traj
        .times
        .iter()
        .zip(&pulse_traj.states)
        .find(|(&t, s)| t > 0.05 && state_total(s) >= mid_target)
        .map(|(&t, _)| t);

    // 2. Press: sustained lowered carrying capacity + metabolic warming stress
    let mut press_params = base_params;
    press_params.carrying_capacity *= keep;
    press_params.temperature_kelvin += 3.5 * shock_intensity.clamp(0.1, 0.85);
    let press_sys = build_system_from_web(web, press_params)?;
    let press_traj = integrate_rk4(&press_sys)?;
    let press_nadir = press_traj
        .states
        .iter()
        .map(|s| state_total(s))
        .fold(f64::INFINITY, f64::min);
    let press_final = press_traj.total_final_biomass;

    let denom = base_final.max(1e-6);
    Ok(PressPulseComparison {
        web_name: web.label.clone(),
        baseline_terminal_biomass: base_final,
        pulse: PressPulseTrajectory {
            regime: PerturbationRegime::PulseAcuteShock,
            surviving_species: pulse_traj.surviving_species,
            nadir_biomass_g_m2: pulse_nadir,
            terminal_biomass_g_m2: pulse_final,
            recovery_fraction: (pulse_final / denom).clamp(0.0, 1.5),
            return_half_life_years: half_life,
            resistance_index: (pulse_nadir / denom).clamp(0.0, 1.0),
        },
        press: PressPulseTrajectory {
            regime: PerturbationRegime::PressChronicStress,
            surviving_species: press_traj.surviving_species,
            nadir_biomass_g_m2: press_nadir,
            terminal_biomass_g_m2: press_final,
            recovery_fraction: (press_final / denom).clamp(0.0, 1.5),
            return_half_life_years: None,
            resistance_index: (press_nadir / denom).clamp(0.0, 1.0),
        },
        hysteresis_gap_g_m2: pulse_final - press_final,
    })
}
