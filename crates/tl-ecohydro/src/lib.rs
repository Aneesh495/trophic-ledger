//! Ecohydrological longitudinal river-continuum trophic shifts, estuarine salinity
//! Remane ecocline richness dynamics, anadromous marine-derived nutrient subsidies,
//! and stream thermal refugia habitat squeeze evaluation.

pub mod estuary_salinity;
pub mod river_continuum;
pub mod thermal_refugia;

pub use estuary_salinity::{evaluate_estuary_ecocline, EstuarySalinityProfile};
pub use river_continuum::{compute_river_continuum_profile, RiverReachContinuum};
pub use thermal_refugia::{assess_coldwater_refuge_squeeze, ThermalRefugeStatus};
