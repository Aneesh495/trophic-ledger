use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use tl_types::taxonomy::TaxonId;
use tl_types::{LedgerError, LedgerResult};

/// Coarse spatial planning unit (`>= 1.0 deg` when containing sensitive species) for reserve selection.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CandidatePlanningUnit {
    pub unit_id: String,
    pub area_km2: f64,
    pub annual_management_cost: f64,
    pub contains_sensitive_taxa: bool,
    pub taxa_present: Vec<TaxonId>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReservePlanReport {
    pub planning_units_evaluated: usize,
    pub selected_units: Vec<String>,
    pub total_selected_area_km2: f64,
    pub total_cost: f64,
    pub target_taxa_count: usize,
    pub covered_taxa_count: usize,
    pub representation_fraction: f64,
}

/// Solves greedy cost-weighted complementarity set cover selecting minimum planning units
/// to represent target keystone/sensitive taxa across all biomes.
pub fn select_minimum_reserve_set(
    units: &[CandidatePlanningUnit],
    target_taxa: &BTreeSet<TaxonId>,
    max_units: usize,
) -> LedgerResult<ReservePlanReport> {
    if units.is_empty() || target_taxa.is_empty() {
        return Err(LedgerError::InvalidConfigValue {
            field: "reserve_selection".into(),
            reason: "non-empty planning units and target taxa required".into(),
        });
    }

    let mut uncovered = target_taxa.clone();
    let mut chosen = Vec::new();
    let mut used = vec![false; units.len()];
    let mut total_area = 0.0;
    let mut total_cost = 0.0;

    while !uncovered.is_empty() && chosen.len() < max_units.max(1) {
        let mut best_idx = None;
        let mut best_score = -1.0_f64;
        for (idx, u) in units.iter().enumerate() {
            if used[idx] {
                continue;
            }
            let gain = u
                .taxa_present
                .iter()
                .filter(|t| uncovered.contains(*t))
                .count();
            if gain == 0 {
                continue;
            }
            let bonus = if u.contains_sensitive_taxa { 1.35 } else { 1.0 };
            let score = (gain as f64 * bonus) / u.annual_management_cost.max(1.0);
            if score > best_score {
                best_score = score;
                best_idx = Some(idx);
            }
        }
        let Some(pick) = best_idx else {
            break;
        };
        used[pick] = true;
        chosen.push(units[pick].unit_id.clone());
        total_area += units[pick].area_km2;
        total_cost += units[pick].annual_management_cost;
        for t in &units[pick].taxa_present {
            uncovered.remove(t);
        }
    }

    let covered = target_taxa.len() - uncovered.len();
    Ok(ReservePlanReport {
        planning_units_evaluated: units.len(),
        selected_units: chosen,
        total_selected_area_km2: total_area,
        total_cost,
        target_taxa_count: target_taxa.len(),
        covered_taxa_count: covered,
        representation_fraction: covered as f64 / target_taxa.len() as f64,
    })
}
