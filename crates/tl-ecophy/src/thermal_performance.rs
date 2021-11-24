use serde::{Deserialize, Serialize};
use tl_types::{LedgerError, LedgerResult};

/// Deutsch et al. (2008) asymmetric Gaussian-exponential Thermal Performance Curve parameters.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ThermalPerformanceCurve {
    pub t_opt_c: f64,
    pub ct_max_c: f64,
    pub ct_min_c: f64,
    pub sigma_low_c: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ThermalPerformanceResult {
    pub temperature_c: f64,
    pub relative_performance: f64,
    pub warming_tolerance_margin_c: f64,
    pub regime: String,
}

/// Evaluates normalized biological performance `P(T) in [0, 1]` following Deutsch et al. (2008):
/// Gaussian ascent up to `t_opt_c`, parabolic decline down to lethal `ct_max_c`.
pub fn evaluate_deutsch_tpc(
    curve: &ThermalPerformanceCurve,
    temperature_c: f64,
) -> LedgerResult<ThermalPerformanceResult> {
    if curve.ct_max_c <= curve.t_opt_c || curve.t_opt_c <= curve.ct_min_c {
        return Err(LedgerError::InvalidConfigValue {
            field: "tpc_bounds".into(),
            reason: "requires CT_min < T_opt < CT_max".into(),
        });
    }
    let perf = if temperature_c <= curve.ct_min_c || temperature_c >= curve.ct_max_c {
        0.0
    } else if temperature_c <= curve.t_opt_c {
        let s = curve.sigma_low_c.max(1.0);
        (-((temperature_c - curve.t_opt_c) / (2.0 * s)).powi(2)).exp()
    } else {
        let span = (curve.t_opt_c - curve.ct_max_c).abs().max(0.5);
        (1.0 - ((temperature_c - curve.t_opt_c) / span).powi(2)).max(0.0)
    };
    let margin = curve.ct_max_c - temperature_c;
    let regime = if perf <= 0.05 {
        "thermal_collapse"
    } else if temperature_c > curve.t_opt_c {
        "supraoptimal_heat_stress"
    } else if perf >= 0.85 {
        "optimal_thermal_niche"
    } else {
        "suboptimal_cool_limitation"
    }
    .into();

    Ok(ThermalPerformanceResult {
        temperature_c,
        relative_performance: perf.clamp(0.0, 1.0),
        warming_tolerance_margin_c: margin,
        regime,
    })
}

/// Evaluates consumer-prey asymmetric thermal performance mismatch under warming scenario `temp_c`.
pub fn evaluate_thermal_mismatch_risk(
    predator_tpc: &ThermalPerformanceCurve,
    prey_tpc: &ThermalPerformanceCurve,
    temp_c: f64,
) -> LedgerResult<(ThermalPerformanceResult, ThermalPerformanceResult, f64)> {
    let p_res = evaluate_deutsch_tpc(predator_tpc, temp_c)?;
    let r_res = evaluate_deutsch_tpc(prey_tpc, temp_c)?;
    let gap = p_res.relative_performance - r_res.relative_performance;
    Ok((p_res, r_res, gap))
}
