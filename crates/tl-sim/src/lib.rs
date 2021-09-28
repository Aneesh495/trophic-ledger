//! Spatial food-web metacommunity dispersal, Kondoh adaptive foraging rewiring,
//! and ecological species-invasion risk simulation.

pub mod invasion;
pub mod metacommunity;
pub mod rewiring;

pub use invasion::{simulate_species_invasion, InvasionCandidate, InvasionOutcome};
pub use metacommunity::{
    simulate_metacommunity, MetacommunityConfig, MetacommunityPatch, MetacommunityReport,
};
pub use rewiring::{simulate_adaptive_rewiring, AdaptiveRewiringReport};
