use serde::{Deserialize, Serialize};
use tl_types::{LedgerError, LedgerResult};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DispersalKernelKind {
    Exponential,
    Gaussian,
    Clark2DtFatTailed,
    AsymmetricRiverDrift,
}

/// Evaluates normalized dispersal probability density at distance `d_km` under fat-tailed,
/// diffusive Gaussian, exponential, or advective river-drift kernels.
pub fn dispersal_kernel_density(
    kind: DispersalKernelKind,
    distance_km: f64,
    scale_km: f64,
    downstream_fraction: f64,
) -> LedgerResult<f64> {
    if distance_km < 0.0 || scale_km <= 0.0 {
        return Err(LedgerError::InvalidConfigValue {
            field: "dispersal_kernel".into(),
            reason: "non-negative distance and positive spatial scale required".into(),
        });
    }
    let a = scale_km;
    let val = match kind {
        DispersalKernelKind::Exponential => (1.0 / a) * (-distance_km / a).exp(),
        DispersalKernelKind::Gaussian => {
            (2.0 / (std::f64::consts::PI.sqrt() * a)) * (-(distance_km / a).powi(2)).exp()
        }
        DispersalKernelKind::Clark2DtFatTailed => {
            let p = 1.25_f64;
            (p / (a * (1.0 + (distance_km / a).powi(2)).powf(p + 1.0))).max(0.0)
        }
        DispersalKernelKind::AsymmetricRiverDrift => {
            let w = downstream_fraction.clamp(0.1, 0.95);
            w * (1.0 / a) * (-distance_km / (a * 1.6)).exp()
        }
    };
    Ok(val.max(0.0))
}

/// Estimates 95% cumulative quantile dispersal distance (km) comparing thin- vs fat-tailed kernels.
pub fn expected_dispersal_reach_km(kind: DispersalKernelKind, scale_km: f64) -> f64 {
    match kind {
        DispersalKernelKind::Exponential => 2.996 * scale_km,
        DispersalKernelKind::Gaussian => 1.386 * scale_km,
        DispersalKernelKind::Clark2DtFatTailed => 4.45 * scale_km,
        DispersalKernelKind::AsymmetricRiverDrift => 3.80 * scale_km,
    }
}
