use serde::{Deserialize, Serialize};
use tl_spatial::haversine_km;
use tl_types::{LedgerError, LedgerResult};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LandscapePatchNode {
    pub patch_id: String,
    pub lat_deg: f64,
    pub lon_deg: f64,
    pub area_km2: f64,
    pub quality_weight: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HanskiConnectivityReport {
    pub patch_count: usize,
    pub effective_mesh_size_km2: f64,
    pub metapopulation_capacity_lambda_m: f64,
    pub mean_nearest_neighbor_km: f64,
    pub fragmentation_regime: String,
}

/// Evaluates Hanski & Ovaskainen (2000) metapopulation capacity `lambda_M` (leading eigenvalue
/// of the exponential-dispersal patch matrix `M_{ij} = exp(-alpha * d_{ij}) A_i A_j`) and Jaeger's effective mesh size.
pub fn compute_hanski_metapopulation_capacity(
    patches: &[LandscapePatchNode],
    mean_dispersal_km: f64,
) -> LedgerResult<HanskiConnectivityReport> {
    let n = patches.len();
    if n < 2 || mean_dispersal_km <= 0.1 {
        return Err(LedgerError::InvalidConfigValue {
            field: "patches".into(),
            reason: "metapopulation connectivity requires >= 2 patches and dispersal > 0.1 km".into(),
        });
    }
    let alpha = 1.0 / mean_dispersal_km;
    let total_area: f64 = patches.iter().map(|p| p.area_km2.max(0.0)).sum::<f64>().max(1e-6);
    let m_eff = patches.iter().map(|p| p.area_km2.powi(2)).sum::<f64>() / total_area;

    let mut m = vec![vec![0.0_f64; n]; n];
    let mut nn_sum = 0.0;
    for i in 0..n {
        let mut best = f64::INFINITY;
        for j in 0..n {
            if i != j {
                let d = haversine_km(
                    patches[i].lat_deg,
                    patches[i].lon_deg,
                    patches[j].lat_deg,
                    patches[j].lon_deg,
                );
                best = best.min(d);
                m[i][j] = (-alpha * d).exp()
                    * (patches[i].area_km2 * patches[i].quality_weight.max(0.1))
                    * (patches[j].area_km2 * patches[j].quality_weight.max(0.1));
            }
        }
        nn_sum += best;
    }

    // Power iteration for dominant eigenvalue of symmetric non-negative matrix M
    let mut v = vec![1.0 / (n as f64).sqrt(); n];
    let mut lambda = 0.0;
    for _ in 0..40 {
        let mut next = vec![0.0; n];
        for i in 0..n {
            for j in 0..n {
                next[i] += m[i][j] * v[j];
            }
        }
        let norm = next.iter().map(|x| x * x).sum::<f64>().sqrt().max(1e-12);
        lambda = norm;
        for x in &mut next {
            *x /= norm;
        }
        v = next;
    }

    let regime = if lambda > 200.0 && m_eff > 50.0 {
        "well_connected_viable_network"
    } else if lambda > 20.0 {
        "moderately_fragmented_stepping_stones"
    } else {
        "severely_fragmented_extinction_debt"
    }
    .into();

    Ok(HanskiConnectivityReport {
        patch_count: n,
        effective_mesh_size_km2: m_eff,
        metapopulation_capacity_lambda_m: lambda,
        mean_nearest_neighbor_km: nn_sum / n as f64,
        fragmentation_regime: regime,
    })
}
