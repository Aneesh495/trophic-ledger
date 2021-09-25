//! Weighted food web construction, fractional trophic level calculation with
//! Dirichlet uncertainty, structural metrics, modularity, motif census, and an
//! independent verification oracle for chains, closed cycles, and isolated nodes.

pub mod flow_analysis;
pub mod metrics;
pub mod null_models;
pub mod oracle;
pub mod spectral;
pub mod trophic_level;
pub mod web;

pub use flow_analysis::{
    analyze_ecological_flows, EcologicalNetworkFlowReport, KeystoneSpeciesScore,
};
pub use metrics::{compute_web_metrics, MotifCensus, WebMetrics};
pub use null_models::{
    compare_web_to_null_ensemble, generate_cascade_web, generate_niche_web,
    rewire_degree_preserving, NullModelBenchmark, NullModelKind,
};
pub use oracle::{verify_graph_against_oracle, GraphOracleReport};
pub use spectral::{compute_trophic_incoherence, TrophicIncoherenceReport};
pub use trophic_level::{
    compute_trophic_levels, compute_trophic_levels_with_uncertainty, TrophicLevelEstimate,
};
pub use web::{EdgeLayerFilter, FoodWeb, WebEdge, WebNode};
