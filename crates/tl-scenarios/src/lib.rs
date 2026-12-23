//! Counterfactual ecological scenarios, bootstrap parameter-family comparisons,
//! observation-gap atlas analysis, and the required conflicting-edge demonstration.

pub mod demonstration;
pub mod gaps;
pub mod interventions;

pub use demonstration::{
    run_conflicting_edge_demonstration, EffortProbabilityPoint, PortfolioDemonstrationReceipt,
    RemovalScenarioProjection,
};
pub use gaps::{compute_observation_gaps, ObservationGapCell};
pub use interventions::{
    run_counterfactual_campaign, BootstrapScenarioStats, CounterfactualCampaignReport,
    ParameterFamilySpec, ScenarioIntervention, ScenarioOutcome, SpeciesProjectionDelta,
};
