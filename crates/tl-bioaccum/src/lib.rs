//! Trophic biomagnification and bioaccumulation modeling along fractional food webs:
//! Gobas/Arnot fugacity-based tissue partitioning (`log K_ow`, metabolic biotransformation),
//! cross-web Trophic Magnification Factor (`TMF = 10^b`) regression across fractional TLs,
//! and apex predator toxicological threshold flagging.

pub mod partitioning;
pub mod risk_profile;
pub mod tmf_regression;

pub use partitioning::{
    estimate_tissue_bmf, ChemicalCompoundProfile, TissueBiomagnificationFactor,
};
pub use risk_profile::{evaluate_web_biomagnification, ApexRiskSummary, WebBioaccumReport};
pub use tmf_regression::{fit_trophic_magnification_factor, TmfRegressionResult, TrophicResiduePoint};
