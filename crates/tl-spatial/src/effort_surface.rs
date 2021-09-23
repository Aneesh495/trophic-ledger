use crate::grid::{haversine_km, GridCellSummary};
use serde::{Deserialize, Serialize};

/// Spatial kernel-density estimate of ecological sampling effort and predicted under-sampled cells.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EffortSurfaceCell {
    pub grid_id: String,
    pub center_lat: f64,
    pub center_lon: f64,
    pub raw_effort_hours: f64,
    pub kde_effort_density: f64,
    pub relative_effort_percentile: f64,
    pub under_sampled_flag: bool,
}

/// Summary statistics for a spatial sampling-effort kernel surface.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EffortSurfaceSummary {
    pub cell_count: usize,
    pub bandwidth_km: f64,
    pub gini_inequality: f64,
    pub under_sampled_cells: usize,
    pub cells: Vec<EffortSurfaceCell>,
}

/// Computes a Gaussian-kernel spatial density surface of survey effort hours across grid cells
/// and computes the Gini coefficient of spatial sampling inequality.
pub fn compute_effort_kde_surface(
    cells: &[GridCellSummary],
    bandwidth_km: f64,
) -> EffortSurfaceSummary {
    let n = cells.len();
    if n == 0 {
        return EffortSurfaceSummary {
            cell_count: 0,
            bandwidth_km,
            gini_inequality: 0.0,
            under_sampled_cells: 0,
            cells: Vec::new(),
        };
    }

    let bw = bandwidth_km.max(50.0);
    let mut densities = Vec::with_capacity(n);
    for i in 0..n {
        let mut kde = 0.0;
        for j in 0..n {
            let d = haversine_km(
                cells[i].center_lat,
                cells[i].center_lon,
                cells[j].center_lat,
                cells[j].center_lon,
            );
            let k = (-0.5 * (d / bw).powi(2)).exp();
            kde += cells[j].total_effort_hours.max(0.1) * k;
        }
        densities.push(kde);
    }

    let mut sorted_idx: Vec<usize> = (0..n).collect();
    sorted_idx.sort_by(|&a, &b| {
        densities[a]
            .partial_cmp(&densities[b])
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    let mut percentiles = vec![0.0; n];
    for (rank, &idx) in sorted_idx.iter().enumerate() {
        percentiles[idx] = if n > 1 {
            (rank as f64) / ((n - 1) as f64)
        } else {
            1.0
        };
    }

    let mut out_cells = Vec::with_capacity(n);
    let mut under_sampled = 0usize;
    for i in 0..n {
        let under = percentiles[i] < 0.25;
        if under {
            under_sampled += 1;
        }
        out_cells.push(EffortSurfaceCell {
            grid_id: cells[i].grid_id.clone(),
            center_lat: cells[i].center_lat,
            center_lon: cells[i].center_lon,
            raw_effort_hours: cells[i].total_effort_hours,
            kde_effort_density: densities[i],
            relative_effort_percentile: percentiles[i],
            under_sampled_flag: under,
        });
    }

    // Gini inequality over raw effort hours
    let mut sorted_eff: Vec<f64> = cells.iter().map(|c| c.total_effort_hours).collect();
    sorted_eff.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let sum_eff: f64 = sorted_eff.iter().sum();
    let gini = if sum_eff > 1e-12 && n > 1 {
        let mut weighted = 0.0;
        for (i, &val) in sorted_eff.iter().enumerate() {
            weighted += (2.0 * ((i + 1) as f64) - (n as f64) - 1.0) * val;
        }
        (weighted / ((n as f64) * sum_eff)).clamp(0.0, 1.0)
    } else {
        0.0
    };

    EffortSurfaceSummary {
        cell_count: n,
        bandwidth_km: bw,
        gini_inequality: gini,
        under_sampled_cells: under_sampled,
        cells: out_cells,
    }
}
