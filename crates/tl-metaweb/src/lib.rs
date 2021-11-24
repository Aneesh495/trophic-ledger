//! Metaweb realization fractions (Poisot et al. 2012) and functional-guild link
//! transferability matrices across terrestrial, freshwater, and marine subwebs.

pub mod cross_biome_jaccard;
pub mod realization;
pub mod transfer_matrix;

pub use cross_biome_jaccard::{compare_cross_biome_jaccard, CrossBiomeJaccardReport};
pub use realization::{compute_metaweb_realization, MetawebRealizationReport};
pub use transfer_matrix::{build_guild_flux_transfer_matrix, GuildTransferReport};
