//! Bayesian stable isotope diet-mixing solver, lipid normalization, continuous
//! two-baseline trophic position estimation, Layman isotopic niche metrics, and
//! strict provenance bridging into Trophic Ledger records.

pub mod ledger_bridge;
pub mod signatures;
pub mod simplex_sampler;
pub mod trophic_position;

pub use ledger_bridge::{
    build_isotope_hypothesis_bundle, curate_isotope_ledger_records, IsotopeEvidenceBridgeReport,
};
pub use signatures::{
    default_reference_isotope_library, lipid_correct_d13c, IsotopeMeasurement, IsotopicTissue,
    SourceIsotopeDistribution, TrophicDiscriminationFactor,
};
pub use simplex_sampler::{
    solve_bayesian_diet_mixture, DietFractionPosterior, IsotopeMixingConfig,
    IsotopeMixingPosterior,
};
pub use trophic_position::{
    compute_layman_niche_metrics, estimate_two_baseline_tp, LaymanNicheMetrics,
    TwoBaselineTpResult,
};
