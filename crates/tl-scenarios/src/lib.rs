//! Counterfactual ecological scenarios, bootstrap parameter-family comparisons,
//! observation-gap atlas analysis, and the required conflicting-edge demonstration.

pub mod demonstration;
pub mod gaps;
pub mod interventions;
pub mod sampling_counterfactuals;
pub mod sensitivity_rank;
pub mod temporal_replay;

pub use demonstration::{
    run_conflicting_edge_demonstration, EffortProbabilityPoint, PortfolioDemonstrationReceipt,
    RemovalScenarioProjection,
};
pub use gaps::{compute_observation_gaps, ObservationGapCell};
pub use interventions::{
    run_counterfactual_campaign, BootstrapScenarioStats, CounterfactualCampaignReport,
    ParameterFamilySpec, ScenarioIntervention, ScenarioOutcome, SpeciesProjectionDelta,
};
pub use sampling_counterfactuals::{
    simulate_sampling_process_distortions, SamplingDistortionReport,
};
pub use sensitivity_rank::{
    rank_dynamics_parameter_sensitivity, GlobalSensitivityReport, ParameterMorrisSensitivity,
};
pub use temporal_replay::{
    replay_ecosystem_across_eras, EraSnapshotMetrics, TemporalReplayReport,
};
