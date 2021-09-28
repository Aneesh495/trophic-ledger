use serde::{Deserialize, Serialize};
use tl_dynamics::{build_system_from_web, eval_rhs, integrate_rk4, DynamicsParameters};
use tl_graph::FoodWeb;
use tl_types::{LedgerError, LedgerResult};

/// Comparison between rigid fixed-diet food-web dynamics and Kondoh (2003) adaptive foraging.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AdaptiveRewiringReport {
    pub web_label: String,
    pub adaptation_rate: f64,
    pub rigid_surviving: usize,
    pub adaptive_surviving: usize,
    pub rigid_total_biomass: f64,
    pub adaptive_total_biomass: f64,
    pub mean_diet_shift_l1: f64,
}

/// Simulates Kondoh (2003) adaptive foraging effort reallocation: consumers shift foraging
/// effort `preference[i][j]` toward prey `j` yielding above-average net biomass gain,
/// subject to the simplex constraint `sum_j preference[i][j] = 1`.
pub fn simulate_adaptive_rewiring(
    web: &FoodWeb,
    params: &DynamicsParameters,
    adaptation_rate: f64,
) -> LedgerResult<AdaptiveRewiringReport> {
    let rigid_sys = build_system_from_web(web, params.clone())?;
    let rigid_traj = integrate_rk4(&rigid_sys)?;

    let mut sys = rigid_sys.clone();
    let n = sys.species_names.len();
    let initial_pref = sys.preference.clone();
    let mut b = sys.initial_biomass.clone();
    let dt = sys.params.dt_years;
    let steps = ((sys.params.horizon_years / dt).ceil() as usize).max(1);
    let g_rate = adaptation_rate.clamp(0.0, 2.0);

    for _ in 0..steps {
        let deriv = eval_rhs(&sys, &b)?;
        for i in 0..n {
            if b[i] > 0.0 {
                let next = b[i] + dt * deriv[i];
                if !next.is_finite() {
                    return Err(LedgerError::NumericInstability {
                        stage: "adaptive_rewiring".into(),
                        reason: "non-finite adaptive biomass".into(),
                    });
                }
                b[i] = if next < sys.params.extinction_floor {
                    0.0
                } else {
                    next
                };
            }
        }

        // Replicator equation update on consumer foraging weights: da_{ij}/dt = G * a_{ij} * (gain_j - mean_gain)
        for i in 0..n {
            if sys.is_basal[i] || b[i] <= 0.0 {
                continue;
            }
            let mut gains = vec![0.0; n];
            let mut mean_gain = 0.0;
            for j in 0..n {
                if sys.preference[i][j] > 0.0 {
                    gains[j] = sys.assimilation[i][j] * b[j];
                    mean_gain += sys.preference[i][j] * gains[j];
                }
            }
            let mut sum_p = 0.0;
            for j in 0..n {
                if sys.preference[i][j] > 0.0 {
                    let dp = g_rate * sys.preference[i][j] * (gains[j] - mean_gain);
                    sys.preference[i][j] = (sys.preference[i][j] + dt * dp).max(1e-4);
                    sum_p += sys.preference[i][j];
                }
            }
            if sum_p > 0.0 {
                for j in 0..n {
                    sys.preference[i][j] /= sum_p;
                }
            }
        }
    }

    let mut l1_sum = 0.0;
    let mut consumer_cnt = 0usize;
    for i in 0..n {
        if !sys.is_basal[i] {
            let diff: f64 = (0..n)
                .map(|j| (sys.preference[i][j] - initial_pref[i][j]).abs())
                .sum();
            l1_sum += diff;
            consumer_cnt += 1;
        }
    }

    Ok(AdaptiveRewiringReport {
        web_label: web.label.clone(),
        adaptation_rate: g_rate,
        rigid_surviving: rigid_traj.surviving_species,
        adaptive_surviving: b.iter().filter(|&&x| x > 0.0).count(),
        rigid_total_biomass: rigid_traj.total_final_biomass,
        adaptive_total_biomass: b.iter().sum(),
        mean_diet_shift_l1: if consumer_cnt > 0 {
            l1_sum / (consumer_cnt as f64)
        } else {
            0.0
        },
    })
}
