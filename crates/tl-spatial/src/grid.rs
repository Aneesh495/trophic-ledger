use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use tl_types::geo::{Biome, GeneralizedLocation, SpatialCoordinate};
use tl_types::{LedgerResult, TaxonId};

pub const EARTH_RADIUS_KM: f64 = 6371.0088;

/// Computes great-circle distance in kilometers between two WGS-84 coordinates.
pub fn haversine_km(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    let phi1 = lat1.to_radians();
    let phi2 = lat2.to_radians();
    let dphi = (lat2 - lat1).to_radians();
    let dlam = (lon2 - lon1).to_radians();
    let a = (dphi * 0.5).sin().powi(2) + phi1.cos() * phi2.cos() * (dlam * 0.5).sin().powi(2);
    let c = 2.0 * a.sqrt().atan2((1.0 - a).max(0.0).sqrt());
    EARTH_RADIUS_KM * c
}

/// Aggregated summary for a single discrete spatial grid cell.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GridCellSummary {
    pub grid_id: String,
    pub center_lat: f64,
    pub center_lon: f64,
    pub resolution_deg: f64,
    pub cell_area_km2: f64,
    pub dominant_biome: Biome,
    pub observation_count: usize,
    pub distinct_taxa_count: usize,
    pub total_effort_hours: f64,
    pub contains_sensitive_taxa: bool,
}

/// Spatial index aggregating observations and interaction records into discrete WGS-84 cells.
#[derive(Debug, Clone, Default)]
pub struct DiscreteGridIndex {
    cells: BTreeMap<String, CellState>,
}

#[derive(Debug, Clone)]
struct CellState {
    center_lat: f64,
    center_lon: f64,
    resolution_deg: f64,
    area_km2: f64,
    biome_counts: BTreeMap<Biome, usize>,
    taxa: BTreeSet<TaxonId>,
    obs_count: usize,
    effort_hours: f64,
    sensitive: bool,
}

impl DiscreteGridIndex {
    pub fn new() -> Self {
        Self::default()
    }

    /// Inserts an observation at a generalized location without ever storing raw sensitive points.
    pub fn insert_observation(
        &mut self,
        loc: &GeneralizedLocation,
        taxon_id: &TaxonId,
        biome: Biome,
        effort_hours: f64,
        is_sensitive: bool,
    ) {
        let st = self.cells.entry(loc.grid_id.clone()).or_insert_with(|| CellState {
            center_lat: loc.cell_center_lat,
            center_lon: loc.cell_center_lon,
            resolution_deg: loc.resolution_deg,
            area_km2: loc.cell_area_km2,
            biome_counts: BTreeMap::new(),
            taxa: BTreeSet::new(),
            obs_count: 0,
            effort_hours: 0.0,
            sensitive: false,
        });
        st.obs_count += 1;
        st.effort_hours += effort_hours.max(0.0);
        st.taxa.insert(taxon_id.clone());
        *st.biome_counts.entry(biome).or_insert(0) += 1;
        st.sensitive |= is_sensitive || loc.generalized;
    }

    /// Produces sorted per-cell summaries for atlas mapping and spatial autocorrelation checks.
    pub fn summarize_cells(&self) -> Vec<GridCellSummary> {
        self.cells
            .iter()
            .map(|(grid_id, st)| {
                let dom_biome = st
                    .biome_counts
                    .iter()
                    .max_by_key(|(_, &c)| c)
                    .map(|(&b, _)| b)
                    .unwrap_or(Biome::Unknown);
                GridCellSummary {
                    grid_id: grid_id.clone(),
                    center_lat: st.center_lat,
                    center_lon: st.center_lon,
                    resolution_deg: st.resolution_deg,
                    cell_area_km2: st.area_km2,
                    dominant_biome: dom_biome,
                    observation_count: st.obs_count,
                    distinct_taxa_count: st.taxa.len(),
                    total_effort_hours: st.effort_hours,
                    contains_sensitive_taxa: st.sensitive,
                }
            })
            .collect()
    }

    /// Finds all grid cells within `radius_km` of a reference coordinate.
    pub fn query_radius(&self, coord: SpatialCoordinate, radius_km: f64) -> Vec<GridCellSummary> {
        self.summarize_cells()
            .into_iter()
            .filter(|c| haversine_km(coord.lat, coord.lon, c.center_lat, c.center_lon) <= radius_km)
            .collect()
    }
}

/// Computes Global Moran's I spatial autocorrelation over grid-cell values (`value_fn`)
/// using inverse-distance spatial weights within `bandwidth_km`.
pub fn compute_morans_i<F>(cells: &[GridCellSummary], bandwidth_km: f64, value_fn: F) -> LedgerResult<f64>
where
    F: Fn(&GridCellSummary) -> f64,
{
    let n = cells.len();
    if n < 3 {
        return Ok(0.0);
    }
    let vals: Vec<f64> = cells.iter().map(value_fn).collect();
    let mean = vals.iter().sum::<f64>() / (n as f64);
    let denom: f64 = vals.iter().map(|v| (v - mean).powi(2)).sum();
    if denom < 1e-12 {
        return Ok(0.0);
    }

    let mut w_sum = 0.0;
    let mut num = 0.0;
    let bw = bandwidth_km.max(50.0);
    for i in 0..n {
        for j in 0..n {
            if i == j {
                continue;
            }
            let d = haversine_km(
                cells[i].center_lat,
                cells[i].center_lon,
                cells[j].center_lat,
                cells[j].center_lon,
            );
            if d <= bw {
                let w = 1.0 / (1.0 + d / (bw * 0.25));
                w_sum += w;
                num += w * (vals[i] - mean) * (vals[j] - mean);
            }
        }
    }
    if w_sum <= 1e-12 {
        return Ok(0.0);
    }
    Ok(((n as f64) / w_sum) * (num / denom))
}
