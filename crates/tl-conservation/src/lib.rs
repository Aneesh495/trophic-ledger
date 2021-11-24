//! Spatial reserve complementarity selection, Pauly Mean Trophic Level (`MTL`)
//! multispecies harvest sustainability indexing, and trophic-dependency Viability Analysis.

pub mod harvest_msy;
pub mod reserve_selection;
pub mod trophic_viability;

pub use harvest_msy::{
    compute_pauly_mean_trophic_level, HarvestCatchRecord, MultispeciesMtlReport,
};
pub use reserve_selection::{
    select_minimum_reserve_set, CandidatePlanningUnit, ReservePlanReport,
};
pub use trophic_viability::{
    assess_trophic_viability, TaxonViabilityScore, TrophicViabilityReport,
};
