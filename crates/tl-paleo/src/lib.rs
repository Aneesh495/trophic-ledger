//! Quaternary trophic downsizing baselines, megafaunal body-mass truncation diagnostics,
//! topological secondary-extinction cascade simulation, and functional guild response-diversity
//! (insurance hypothesis) scoring.

pub mod guild_redundancy;
pub mod megafauna_baseline;
pub mod secondary_extinction;

pub use guild_redundancy::{compute_guild_response_diversity, GuildRedundancySummary};
pub use megafauna_baseline::{
    compare_modern_vs_quaternary_mass, megafauna_reference_taxa, DownsizingComparisonReport,
    QuaternaryTaxonProfile,
};
pub use secondary_extinction::{
    simulate_size_selective_defaunation, DefaunationCascadeReport, ExtinctionStep,
};
