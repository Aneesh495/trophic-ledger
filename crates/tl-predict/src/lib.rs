//! Trained ecological relation predictors comparing abundance/taxonomy baselines
//! against bilinear trait, MLP, and GBDT graph+trait models with Platt/isotonic
//! calibration, budget precision/recall, and coverage-stratified error reporting.

pub mod benchmark;
pub mod calibration;
pub mod ensemble;
pub mod gnn_message_passing;
pub mod models;
pub mod shap_interactions;
pub mod venn_abers;

pub use benchmark::{
    run_full_benchmark_suite, BenchmarkEntry, BenchmarkSuiteReport, ModelHoldoutAggregate,
};
pub use calibration::{
    evaluate_predictions, CalibrationBin, CoverageBucketMetrics, EvaluationMetrics,
    IsotonicCalibrator, PlattCalibrator,
};
pub use ensemble::{
    compute_ablation_importance, fit_split_conformal, ConformalBand, FeatureImportanceRow,
    StackedEnsemble,
};
pub use gnn_message_passing::TrophicMessagePassingNet;
pub use models::{
    sigmoid, train_relation_model, PredictorKind, TrainedRelationModel, TrainingReceipt,
};
pub use shap_interactions::{
    compute_pairwise_interaction_attributions, PairwiseInteractionContribution,
    ShapleyInteractionSummary,
};
pub use venn_abers::{
    compute_venn_abers_intervals, VennAbersCalibrationReport, VennAbersInterval,
};
