//! Ecological experimental design engine: press vs pulse perturbation recovery dynamics,
//! statistical power analysis for feeding-vs-co-occurrence discrimination, factorial predator
//! exclusion simulations, and feature-family ablation harnesses.

pub mod factorial_design;
pub mod power_analysis;
pub mod press_pulse;

pub use factorial_design::{
    run_factorial_removal_design, FactorialEffectSummary, FactorialExperimentReport,
};
pub use power_analysis::{
    estimate_detection_power, minimum_survey_effort_curve, DetectionPowerResult,
    EffortPowerPoint,
};
pub use press_pulse::{
    compare_press_vs_pulse, PerturbationRegime, PressPulseComparison, PressPulseTrajectory,
};
