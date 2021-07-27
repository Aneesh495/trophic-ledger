use crate::models::{eval_rhs, TrophicOdeSystem};
use serde::{Deserialize, Serialize};
use tl_types::{LedgerError, LedgerResult};

/// Ecological C:N stoichiometry mismatch and seasonal forcing configuration
/// for modeling tangled survey seasons and nutrient-limited cascades.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SeasonalStoichiometryConfig {
    pub seasonal_amplitude: f64,
    pub period_years: f64,
    pub phase_offset_rad: f64,
    pub basal_cn_ratio: f64,
    pub consumer_cn_ratio: f64,
}

impl Default for SeasonalStoichiometryConfig {
    fn default() -> Self {
        Self {
            seasonal_amplitude: 0.35,
            period_years: 1.0,
            phase_offset_rad: 0.0,
            basal_cn_ratio: 18.0,
            consumer_cn_ratio: 6.5,
        }
    }
}

/// Summary of a seasonally forced, stoichiometrically constrained trajectory.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SeasonalTrajectorySummary {
    pub stoichiometric_efficiency_factor: f64,
    pub spring_mean_biomass: f64,
    pub winter_mean_biomass: f64,
    pub seasonal_amplitude_cv: f64,
    pub surviving_species: usize,
    pub final_biomass: Vec<f64>,
}

/// Computes Liebig-style trophic transfer efficiency penalty due to C:N mismatch
/// (`min(1, consumer_N_demand_ratio / resource_N_supply_ratio)`).
pub fn stoichiometric_transfer_multiplier(basal_cn: f64, consumer_cn: f64) -> f64 {
    if basal_cn <= 0.0 || consumer_cn <= 0.0 {
        return 1.0;
    }
    (consumer_cn / basal_cn).clamp(0.25, 1.0)
}

/// Integrates the ODE system under sinusoidal seasonal forcing of basal productivity
/// and stoichiometric assimilation limits, recording spring vs winter survey snapshots.
pub fn integrate_seasonal_stoichiometry(
    base_sys: &TrophicOdeSystem,
    cfg: &SeasonalStoichiometryConfig,
) -> LedgerResult<SeasonalTrajectorySummary> {
    let mut sys = base_sys.clone();
    let stoich_mult = stoichiometric_transfer_multiplier(cfg.basal_cn_ratio, cfg.consumer_cn_ratio);
    let n = sys.species_names.len();

    for i in 0..n {
        for j in 0..n {
            if sys.assimilation[i][j] > 0.0 && sys.is_basal[j] {
                sys.assimilation[i][j] = (sys.assimilation[i][j] * stoich_mult).clamp(0.05, 0.92);
            }
        }
    }

    let dt = sys.params.dt_years;
    let steps = ((sys.params.horizon_years / dt).ceil() as usize).max(1);
    let floor = sys.params.extinction_floor;
    let mut y = sys.initial_biomass.clone();
    let base_growth = sys.growth_or_mortality.clone();

    let mut spring_samples = Vec::new();
    let mut winter_samples = Vec::new();
    let mut all_totals = Vec::new();

    for step in 1..=steps {
        let t = (step as f64) * dt;
        let phase = 2.0 * std::f64::consts::PI * t / cfg.period_years.max(0.1) + cfg.phase_offset_rad;
        let season_mult = (1.0 + cfg.seasonal_amplitude * phase.sin()).max(0.15);

        for i in 0..n {
            if sys.is_basal[i] {
                sys.growth_or_mortality[i] = base_growth[i] * season_mult;
            }
        }

        let k1 = eval_rhs(&sys, &y)?;
        let y2: Vec<f64> = (0..n).map(|i| (y[i] + 0.5 * dt * k1[i]).max(0.0)).collect();
        let k2 = eval_rhs(&sys, &y2)?;
        let y3: Vec<f64> = (0..n).map(|i| (y[i] + 0.5 * dt * k2[i]).max(0.0)).collect();
        let k3 = eval_rhs(&sys, &y3)?;
        let y4: Vec<f64> = (0..n).map(|i| (y[i] + dt * k3[i]).max(0.0)).collect();
        let k4 = eval_rhs(&sys, &y4)?;

        for i in 0..n {
            if y[i] > 0.0 {
                let next = y[i] + (dt / 6.0) * (k1[i] + 2.0 * k2[i] + 2.0 * k3[i] + k4[i]);
                if !next.is_finite() {
                    return Err(LedgerError::NumericInstability {
                        stage: "seasonal_stoichiometry".into(),
                        reason: "non-finite seasonal biomass".into(),
                    });
                }
                y[i] = if next < floor { 0.0 } else { next };
            }
        }

        let tot: f64 = y.iter().sum();
        if t > sys.params.horizon_years * 0.5 {
            all_totals.push(tot);
            let s_val = phase.sin();
            if s_val > 0.6 {
                spring_samples.push(tot);
            } else if s_val < -0.6 {
                winter_samples.push(tot);
            }
        }
    }

    let spring_mean = mean(&spring_samples);
    let winter_mean = mean(&winter_samples);
    let overall_mean = mean(&all_totals).max(1e-6);
    let var = all_totals
        .iter()
        .map(|v| (v - overall_mean).powi(2))
        .sum::<f64>()
        / ((all_totals.len().saturating_sub(1)).max(1) as f64);

    Ok(SeasonalTrajectorySummary {
        stoichiometric_efficiency_factor: stoich_mult,
        spring_mean_biomass: spring_mean,
        winter_mean_biomass: winter_mean,
        seasonal_amplitude_cv: var.sqrt() / overall_mean,
        surviving_species: y.iter().filter(|&&b| b > 0.0).count(),
        final_biomass: y,
    })
}

fn mean(vals: &[f64]) -> f64 {
    if vals.is_empty() {
        0.0
    } else {
        vals.iter().sum::<f64>() / (vals.len() as f64)
    }
}
