use serde::{Deserialize, Serialize};
use tl_types::{LedgerError, LedgerResult};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FunctionalResponseKind {
    HollingTypeI,
    HollingTypeII,
    HollingTypeIII,
    BeddingtonDeAngelis,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FunctionalResponsePoint {
    pub prey_density_g_m2: f64,
    pub predator_density_g_m2: f64,
    pub ingestion_rate_per_day: f64,
    pub fraction_of_max_saturation: f64,
}

/// Evaluates consumer foraging functional response across Holling Type I-III and
/// Beddington-DeAngelis predator-interference equations.
pub fn evaluate_functional_response(
    kind: FunctionalResponseKind,
    prey_density: f64,
    predator_density: f64,
    attack_rate: f64,
    handling_time_days: f64,
    interference_c: f64,
    hill_q: f64,
) -> LedgerResult<FunctionalResponsePoint> {
    if prey_density < 0.0 || predator_density < 0.0 || attack_rate < 0.0 || handling_time_days < 0.0 {
        return Err(LedgerError::InvalidConfigValue {
            field: "functional_response".into(),
            reason: "non-negative densities, attack rate, and handling time required".into(),
        });
    }
    let a = attack_rate;
    let h = handling_time_days.max(1e-6);
    let q = hill_q.clamp(1.0, 3.0);
    let max_rate = 1.0 / h;

    let rate = match kind {
        FunctionalResponseKind::HollingTypeI => (a * prey_density).min(max_rate),
        FunctionalResponseKind::HollingTypeII => (a * prey_density) / (1.0 + a * h * prey_density),
        FunctionalResponseKind::HollingTypeIII => {
            let nq = prey_density.powf(q);
            (a * nq) / (1.0 + a * h * nq)
        }
        FunctionalResponseKind::BeddingtonDeAngelis => {
            let interf = interference_c.max(0.0) * (predator_density - 1.0).max(0.0);
            (a * prey_density) / (1.0 + a * h * prey_density + interf)
        }
    };

    Ok(FunctionalResponsePoint {
        prey_density_g_m2: prey_density,
        predator_density_g_m2: predator_density,
        ingestion_rate_per_day: rate,
        fraction_of_max_saturation: (rate / max_rate).clamp(0.0, 1.0),
    })
}

/// Evaluates consumer ingestion across a sequence of prey densities for response-shape comparison.
pub fn sweep_functional_response_curve(
    kind: FunctionalResponseKind,
    prey_grid: &[f64],
    predator_density: f64,
    attack_rate: f64,
    handling_time_days: f64,
    interference_c: f64,
) -> LedgerResult<Vec<FunctionalResponsePoint>> {
    prey_grid
        .iter()
        .map(|&n| {
            evaluate_functional_response(
                kind,
                n,
                predator_density,
                attack_rate,
                handling_time_days,
                interference_c,
                2.0,
            )
        })
        .collect()
}
