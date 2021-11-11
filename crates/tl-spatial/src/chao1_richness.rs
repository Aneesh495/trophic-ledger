use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use tl_types::geo::GeneralizedLocation;
use tl_types::taxonomy::TaxonId;

/// Non-parametric Chao1 asymptotic species richness estimate for one spatial survey grid cell.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GridCellChao1Estimate {
    pub grid_id: String,
    pub observed_species: usize,
    pub singletons_f1: usize,
    pub doubletons_f2: usize,
    pub chao1_richness: f64,
    pub inventory_completeness: f64,
}

/// Computes Chao1 bias-corrected richness `S_chao1 = S_obs + f1*(f1-1) / (2*(f2+1))`
/// across aggregated spatial cells without inspecting any raw protected point coordinates.
pub fn estimate_spatial_chao1_completeness(
    observations: &[(GeneralizedLocation, TaxonId)],
) -> Vec<GridCellChao1Estimate> {
    let mut cell_taxa: BTreeMap<String, BTreeMap<TaxonId, usize>> = BTreeMap::new();
    for (loc, tid) in observations {
        *cell_taxa
            .entry(loc.grid_id.clone())
            .or_default()
            .entry(tid.clone())
            .or_insert(0) += 1;
    }

    let mut out = Vec::with_capacity(cell_taxa.len());
    for (grid_id, counts) in cell_taxa {
        let s_obs = counts.len();
        let f1 = counts.values().filter(|&&c| c == 1).count();
        let f2 = counts.values().filter(|&&c| c == 2).count();
        let chao1 = s_obs as f64 + (f1.saturating_mul(f1.saturating_sub(1)) as f64) / (2.0 * (f2 + 1) as f64);
        let completeness = if chao1 > 1e-9 {
            (s_obs as f64 / chao1).clamp(0.0, 1.0)
        } else {
            1.0
        };
        out.push(GridCellChao1Estimate {
            grid_id,
            observed_species: s_obs,
            singletons_f1: f1,
            doubletons_f2: f2,
            chao1_richness: chao1,
            inventory_completeness: completeness,
        });
    }
    out.sort_by(|a, b| a.inventory_completeness.total_cmp(&b.inventory_completeness));
    out
}
