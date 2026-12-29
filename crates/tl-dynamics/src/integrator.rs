use crate::models::{eval_rhs, TrophicOdeSystem};
use serde::{Deserialize, Serialize};
use tl_types::{LedgerError, LedgerResult};

/// Outcome of integrating a trophic ODE system over `[0, horizon_years]`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TrajectoryResult {
    pub times: Vec<f64>,
    pub states: Vec<Vec<f64>>,
    pub final_biomass: Vec<f64>,
    pub surviving_species: usize,
    pub extinct_species: usize,
    pub total_final_biomass: f64,
    pub method: String,
    pub steps_taken: usize,
}

/// Fixed-step 4th-order Runge-Kutta integrator with extinction floor and finiteness guard.
pub fn integrate_rk4(sys: &TrophicOdeSystem) -> LedgerResult<TrajectoryResult> {
    let n = sys.species_names.len();
    let dt = sys.params.dt_years;
    let horizon = sys.params.horizon_years;
    if !dt.is_finite() || dt <= 0.0 || !horizon.is_finite() || horizon < 0.0 {
        return Err(LedgerError::InvalidConfigValue {
            field: "rk4_time".into(),
            reason: "requires finite positive step and finite nonnegative horizon".into(),
        });
    }
    let ratio = horizon / dt;
    if !ratio.is_finite() || ratio >= usize::MAX as f64 {
        return Err(LedgerError::InvalidConfigValue {
            field: "rk4_steps".into(),
            reason: "step count exceeds representable range".into(),
        });
    }
    let mut total_steps = if horizon == 0.0 { 0 } else { (ratio.ceil() as usize).max(1) };
    // A rounded quotient can ceil past a representable exact endpoint.
    if total_steps > 1 && ((total_steps - 1) as f64) * dt >= horizon {
        total_steps -= 1;
    }
    let mut y = sys.initial_biomass.clone();
    let floor = sys.params.extinction_floor;

    let mut times = vec![0.0];
    let mut states = vec![y.clone()];
    let sample_stride = (total_steps / 50).max(1);

    for step in 1..=total_steps {
        let h = if step == total_steps {
            horizon - ((step - 1) as f64) * dt
        } else {
            dt
        };
        let k1 = eval_rhs(sys, &y)?;
        let y2: Vec<f64> = (0..n).map(|i| (y[i] + 0.5 * h * k1[i]).max(0.0)).collect();
        let k2 = eval_rhs(sys, &y2)?;
        let y3: Vec<f64> = (0..n).map(|i| (y[i] + 0.5 * h * k2[i]).max(0.0)).collect();
        let k3 = eval_rhs(sys, &y3)?;
        let y4: Vec<f64> = (0..n).map(|i| (y[i] + h * k3[i]).max(0.0)).collect();
        let k4 = eval_rhs(sys, &y4)?;

        for i in 0..n {
            if y[i] > 0.0 {
                let next = y[i] + (h / 6.0) * (k1[i] + 2.0 * k2[i] + 2.0 * k3[i] + k4[i]);
                if !next.is_finite() {
                    return Err(LedgerError::NumericInstability {
                        stage: "integrate_rk4".into(),
                        reason: format!("non-finite biomass for species {}", i),
                    });
                }
                y[i] = if next < floor { 0.0 } else { next };
            }
        }
        if step % sample_stride == 0 || step == total_steps {
            times.push(if step == total_steps { horizon } else { (step as f64) * dt });
            states.push(y.clone());
        }
    }

    let surviving = y.iter().filter(|&&b| b > 0.0).count();
    let total_final = y.iter().sum();
    Ok(TrajectoryResult {
        times,
        states,
        final_biomass: y,
        surviving_species: surviving,
        extinct_species: n - surviving,
        total_final_biomass: total_final,
        method: "RK4".to_string(),
        steps_taken: total_steps,
    })
}

/// Adaptive Dormand-Prince RK45 integrator with step-size control for stiff or high-mass-ratio webs.
pub fn integrate_rk45(
    sys: &TrophicOdeSystem,
    rtol: f64,
    atol: f64,
) -> LedgerResult<TrajectoryResult> {
    let n = sys.species_names.len();
    let t_end = sys.params.horizon_years;
    let initial_step = sys.params.dt_years;
    if !t_end.is_finite() || t_end < 0.0 || !initial_step.is_finite() || initial_step <= 0.0 {
        return Err(LedgerError::InvalidConfigValue {
            field: "rk45_time".into(),
            reason: "requires finite positive step and finite nonnegative horizon".into(),
        });
    }
    if !rtol.is_finite() || rtol < 0.0 || !atol.is_finite() || atol <= 0.0 {
        return Err(LedgerError::InvalidConfigValue {
            field: "rk45_tolerance".into(),
            reason: "requires finite nonnegative relative and positive absolute tolerance".into(),
        });
    }
    let floor = sys.params.extinction_floor;
    let mut t = 0.0;
    let mut dt = initial_step.min(0.05);
    let mut y = sys.initial_biomass.clone();
    let mut times = vec![0.0];
    let mut states = vec![y.clone()];
    let mut steps_taken = 0usize;
    let max_steps = 20_000usize;

    // A fixed absolute time epsilon silently omitted valid short horizons.
    // Explicitly clip the final step and retain the declared endpoint.
    while t < t_end {
        if steps_taken >= max_steps {
            return Err(LedgerError::ResourceLimitExceeded {
                resource: "rk45_steps".into(),
                used: steps_taken as u64,
                limit: max_steps as u64,
            });
        }
        let remaining = t_end - t;
        dt = dt.min(remaining);
        let next_t = if dt == remaining { t_end } else { t + dt };
        if next_t <= t {
            return Err(LedgerError::NumericInstability {
                stage: "integrate_rk45".into(),
                reason: "time step cannot advance the represented time".into(),
            });
        }
        let k1 = eval_rhs(sys, &y)?;
        let y2: Vec<f64> = (0..n).map(|i| (y[i] + dt * (1.0 / 5.0) * k1[i]).max(0.0)).collect();
        let k2 = eval_rhs(sys, &y2)?;
        let y3: Vec<f64> = (0..n)
            .map(|i| (y[i] + dt * ((3.0 / 40.0) * k1[i] + (9.0 / 40.0) * k2[i])).max(0.0))
            .collect();
        let k3 = eval_rhs(sys, &y3)?;
        let y4: Vec<f64> = (0..n)
            .map(|i| {
                (y[i]
                    + dt * ((44.0 / 45.0) * k1[i] - (56.0 / 15.0) * k2[i] + (32.0 / 9.0) * k3[i]))
                    .max(0.0)
            })
            .collect();
        let k4 = eval_rhs(sys, &y4)?;
        let y5: Vec<f64> = (0..n)
            .map(|i| {
                (y[i]
                    + dt * ((19372.0 / 6561.0) * k1[i] - (25360.0 / 2187.0) * k2[i]
                        + (64448.0 / 6561.0) * k3[i]
                        - (212.0 / 729.0) * k4[i]))
                    .max(0.0)
            })
            .collect();
        let k5 = eval_rhs(sys, &y5)?;
        let y6: Vec<f64> = (0..n)
            .map(|i| {
                (y[i]
                    + dt * ((9017.0 / 3168.0) * k1[i] - (355.0 / 33.0) * k2[i]
                        + (46732.0 / 5247.0) * k3[i]
                        + (49.0 / 176.0) * k4[i]
                        - (5103.0 / 18656.0) * k5[i]))
                    .max(0.0)
            })
            .collect();
        let k6 = eval_rhs(sys, &y6)?;

        let mut y_high = vec![0.0; n];
        for i in 0..n {
            y_high[i] = (y[i]
                + dt * ((35.0 / 384.0) * k1[i]
                    + (500.0 / 1113.0) * k3[i]
                    + (125.0 / 192.0) * k4[i]
                    - (2187.0 / 6784.0) * k5[i]
                    + (11.0 / 84.0) * k6[i]))
                .max(0.0);
        }
        let k7 = eval_rhs(sys, &y_high)?;

        let mut err_norm = 0.0_f64;
        for i in 0..n {
            let err = dt
                * ((71.0 / 57600.0) * k1[i] - (71.0 / 16695.0) * k3[i]
                    + (71.0 / 1920.0) * k4[i]
                    - (17253.0 / 339200.0) * k5[i]
                    + (22.0 / 525.0) * k6[i]
                    - (1.0 / 40.0) * k7[i]);
            let scale = atol + rtol * y[i].abs().max(y_high[i].abs());
            err_norm += (err / scale).powi(2);
        }
        err_norm = (err_norm / (n.max(1) as f64)).sqrt();
        if !err_norm.is_finite() {
            return Err(LedgerError::NumericInstability {
                stage: "integrate_rk45".into(),
                reason: "non-finite adaptive error estimate".into(),
            });
        }

        if err_norm <= 1.0 || dt <= 1e-4 {
            t = next_t;
            for i in 0..n {
                if y[i] > 0.0 {
                    y[i] = if y_high[i] < floor { 0.0 } else { y_high[i] };
                }
            }
            steps_taken += 1;
            if steps_taken % 5 == 0 || t == t_end {
                times.push(t);
                states.push(y.clone());
            }
            let factor = if err_norm < 1e-12 {
                2.0
            } else {
                (0.9 * err_norm.powf(-0.2)).clamp(0.5, 2.0)
            };
            dt = (dt * factor).clamp(1e-4, 0.25);
        } else {
            let factor = (0.9 * err_norm.powf(-0.25)).clamp(0.2, 0.7);
            dt = (dt * factor).max(1e-4);
        }
    }

    let surviving = y.iter().filter(|&&b| b > 0.0).count();
    let total_final = y.iter().sum();
    Ok(TrajectoryResult {
        times,
        states,
        final_biomass: y,
        surviving_species: surviving,
        extinct_species: n - surviving,
        total_final_biomass: total_final,
        method: "RK45-DormandPrince".to_string(),
        steps_taken,
    })
}
