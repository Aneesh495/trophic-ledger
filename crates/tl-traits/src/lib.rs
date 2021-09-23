//! Ecological allometry scaling laws, taxonomic lineage Bayesian trait imputation,
//! elemental C:N:P stoichiometry tables, and stable-isotope trophic fractionation.

pub mod allometry;
pub mod phylogenetic_imputation;
pub mod stoichiometry_db;

pub use allometry::{
    damuth_population_density, optimal_prey_mass_ratio_log10, peterson_ingestion_rate,
    ricker_foraging_suitability, AllometricProfile,
};
pub use phylogenetic_imputation::{
    impute_traits_from_lineage, ImputationProvenance, TraitImputationReport,
};
pub use stoichiometry_db::{
    estimate_isotope_trophic_position, stoichiometric_guild_profile, ElementalProfile,
};
