//! Landscape ecology patch-graph connectivity (Hanski incidence function model),
//! effective mesh size (`m_eff`), and edge-effect microclimate interior core area decay.

pub mod edge_effects;
pub mod habitat_connectivity;

pub use edge_effects::{compute_core_interior_fraction, HabitatPatchGeometry, PatchEdgeReport};
pub use habitat_connectivity::{
    compute_hanski_metapopulation_capacity, HanskiConnectivityReport, LandscapePatchNode,
};
