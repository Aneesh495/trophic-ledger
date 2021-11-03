use crate::grid::{haversine_km, GridCellSummary};
use serde::{Deserialize, Serialize};
use tl_types::{LedgerError, LedgerResult};

/// Getis-Ord Gi* local spatial clustering z-score summary for one survey grid cell.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LocalHotspotCell {
    pub cell_key: String,
    pub lat_deg: f64,
    pub lon_deg: f64,
    pub observed_value: f64,
    pub gi_star_z: f64,
    pub regime: String,
    pub taxon_richness: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HotspotAnalysisReport {
    pub bandwidth_km: f64,
    pub cell_count: usize,
    pub global_mean: f64,
    pub global_sd: f64,
    pub hot_spot_count: usize,
    pub cold_spot_count: usize,
    pub cells: Vec<LocalHotspotCell>,
}

/// Computes Getis-Ord Gi* local spatial clustering statistics on grid cell effort or observation counts,
/// identifying statistically concentrated sampling hotspots (`z > 1.96`) and undersampled coldspots (`z < -1.96`).
pub fn compute_getis_ord_hotspots<F>(
    cells: &[GridCellSummary],
    bandwidth_km: f64,
    extractor: F,
) -> LedgerResult<HotspotAnalysisReport>
where
    F: Fn(&GridCellSummary) -> f64,
{
    let n = cells.len();
    if n < 3 {
        return Err(LedgerError::InvalidConfigValue {
            field: "cells".into(),
            reason: "Getis-Ord Gi* hotspot analysis requires at least 3 grid cells".into(),
        });
    }
    let bw = bandwidth_km.max(25.0);
    let vals: Vec<f64> = cells.iter().map(&extractor).collect();
    let nf = n as f64;
    let x_bar = vals.iter().sum::<f64>() / nf;
    let s2 = vals.iter().map(|&v| v.powi(2)).sum::<f64>() / nf - x_bar.powi(2);
    let s = s2.max(1e-12).sqrt();

    let mut out_cells = Vec::with_capacity(n);
    let mut hot = 0usize;
    let mut cold = 0usize;

    for (i, ci) in cells.iter().enumerate() {
        let mut weights = Vec::with_capacity(n);
        for cj in cells {
            let d = haversine_km(ci.center_lat, ci.center_lon, cj.center_lat, cj.center_lon);
            // Gaussian spatial kernel with self-weight 1.0 (Gi* convention)
            let w = if d <= bw * 3.0 {
                (-0.5 * (d / bw).powi(2)).exp()
            } else {
                0.0
            };
            weights.push(w);
        }
        let sum_w: f64 = weights.iter().sum();
        let sum_w2: f64 = weights.iter().map(|w| w.powi(2)).sum();
        let sum_wx: f64 = weights.iter().zip(&vals).map(|(w, x)| w * x).sum();

        let denom = s * ((nf * sum_w2 - sum_w.powi(2)) / (nf - 1.0)).max(0.0).sqrt();
        let z = if denom > 1e-12 {
            (sum_wx - x_bar * sum_w) / denom
        } else {
            0.0
        };
        let regime = if z >= 1.96 {
            hot += 1;
            "sampling_hotspot_p05"
        } else if z <= -1.96 {
            cold += 1;
            "undersampled_coldspot_p05"
        } else {
            "background_neutral"
        }
        .to_string();

        out_cells.push(LocalHotspotCell {
            cell_key: ci.grid_id.clone(),
            lat_deg: ci.center_lat,
            lon_deg: ci.center_lon,
            observed_value: vals[i],
            gi_star_z: z,
            regime,
            taxon_richness: ci.distinct_taxa_count,
        });
    }

    out_cells.sort_by(|a, b| b.gi_star_z.total_cmp(&a.gi_star_z));
    Ok(HotspotAnalysisReport {
        bandwidth_km: bw,
        cell_count: n,
        global_mean: x_bar,
        global_sd: s,
        hot_spot_count: hot,
        cold_spot_count: cold,
        cells: out_cells,
    })
}
