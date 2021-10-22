//! Ecological time-series analytics: seasonal phenology mismatch, non-parametric
//! regime-shift & changepoint detection (Pettitt, CUSUM, Mann-Kendall), shifting-baseline
//! beta-diversity turnover/nestedness partitioning, and community synchrony metrics.

pub mod baseline_shift;
pub mod changepoint;
pub mod phenology;
pub mod synchrony;

pub use baseline_shift::{
    compare_epoch_webs, partition_beta_diversity, BetaDiversityPartition, EpochShiftReport,
};
pub use changepoint::{
    detect_regime_changepoint, mann_kendall_sen, ChangepointResult, MannKendallResult,
};
pub use phenology::{
    compute_phenological_mismatch, circular_mean_day_of_year, PhenologyObservation,
    PhenologyMismatchReport,
};
pub use synchrony::{
    compute_community_synchrony, lagged_cross_correlation, CommunitySynchronyReport, TaxonTimeSeries,
};
