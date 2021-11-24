//! May (1972) complexity-stability criterion evaluation (`sigma sqrt(S * C) < d`)
//! and Yodzis (1988) press-perturbation inverse community sensitivity matrix `(-J)^-1`.

pub mod may_criterion;
pub mod net_press_sensitivity;
pub mod structural_feasibility;

pub use may_criterion::{evaluate_may_complexity_criterion, MayComplexityReport};
pub use net_press_sensitivity::{
    compute_yodzis_press_sensitivity, PressEffectSummary, YodzisSensitivityReport,
};
pub use structural_feasibility::{
    estimate_structural_feasibility_omega, StructuralFeasibilityDomain,
};
