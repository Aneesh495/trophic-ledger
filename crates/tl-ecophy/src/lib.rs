//! Ecophysiological Metabolic Theory of Ecology (Brown et al. 2004 Arrhenius MTE),
//! asymmetric Deutsch thermal performance curves (TPC), and Bergmann warming body-size shifts.

pub mod foraging_functional_response;
pub mod metabolic_scaling_mte;
pub mod thermal_performance;

pub use foraging_functional_response::{
    evaluate_functional_response, sweep_functional_response_curve, FunctionalResponseKind,
    FunctionalResponsePoint,
};

pub use metabolic_scaling_mte::{
    arrhenius_mte_rate, predict_bergmann_warming_mass_g, MteMetabolicEstimate,
};
pub use thermal_performance::{
    evaluate_deutsch_tpc, evaluate_thermal_mismatch_risk, ThermalPerformanceCurve,
    ThermalPerformanceResult,
};
