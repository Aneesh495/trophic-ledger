//! Multidimensional ecological niche analysis: Levins normalized dietary niche breadth,
//! Pianka and Schoener symmetric diet overlap matrices, Villeger functional richness/evenness
//! in standardized trait hypervolumes, and resource-mediated apparent competition projections.

pub mod competition_graph;
pub mod hypervolume;
pub mod niche_width;

pub use competition_graph::{
    build_competition_projection, CompetitionLink, CompetitionProjectionReport,
};
pub use hypervolume::{
    compute_functional_hypervolume, FunctionalDiversitySummary, TraitCoordinate,
};
pub use niche_width::{
    compute_diet_niche_breadth_and_overlap, NicheOverlapPair, NicheReport, TaxonNicheBreadth,
};
