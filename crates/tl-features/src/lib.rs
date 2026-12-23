//! Vectorized feature pipeline for biotic relation prediction with
//! sampling-intensity propensity correction, measured negative-control selection,
//! and strict geographic, taxonomic, and survey-fold holdout splitting.

pub mod embeddings;
pub mod propensity;
pub mod sampling;
pub mod splits;
pub mod vectorize;

pub use embeddings::BipartiteSpectralEmbeddings;
pub use propensity::{audit_sampling_bias, SamplingBiasAudit};
pub use sampling::{build_labeled_pairs, CandidatePair, PairLabel, SamplingSummary};
pub use splits::{
    build_geographic_holdout, build_survey_fold_split, build_taxon_holdout,
    verify_no_duplicate_folds, DatasetSplit, HoldoutKind,
};
pub use vectorize::{
    extract_pair_features, standardize_splits, FeatureMatrix, FEATURE_DIM, FEATURE_NAMES,
};
