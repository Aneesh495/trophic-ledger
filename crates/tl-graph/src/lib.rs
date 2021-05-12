//! Weighted food web construction, fractional trophic level calculation with
//! Dirichlet uncertainty, structural metrics, modularity, motif census, and an
//! independent verification oracle for chains, closed cycles, and isolated nodes.

pub mod metrics;
pub mod oracle;
pub mod trophic_level;
pub mod web;

pub use metrics::{compute_web_metrics, MotifCensus, WebMetrics};
pub use oracle::{verify_graph_against_oracle, GraphOracleReport};
pub use trophic_level::{
    compute_trophic_levels, compute_trophic_levels_with_uncertainty, TrophicLevelEstimate,
};
pub use web::{EdgeLayerFilter, FoodWeb, WebEdge, WebNode};
