use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Machine-readable error code emitted across CLI, HTTP API, and evidence bundles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    InvalidConfigVersion,
    InvalidConfigValue,
    LicenseRejected,
    SensitiveCoordinateDisclosure,
    ConfidenceLaundering,
    UnitConversionError,
    TimestampParseError,
    TaxonomyResolutionError,
    NumericInstability,
    ResourceLimitExceeded,
    DuplicateFoldDetected,
    VerificationMismatch,
    StorageIoError,
    SerializationError,
    NotFound,
}

/// Typed error for all Trophic Ledger domain operations.
#[derive(Debug, Error)]
pub enum LedgerError {
    #[error("unsupported config schema version '{found}', expected '{expected}'")]
    InvalidConfigVersion { expected: String, found: String },

    #[error("invalid configuration value for '{field}': {reason}")]
    InvalidConfigValue { field: String, reason: String },

    #[error("dataset '{source_id}' rejected due to license '{license}': {reason}")]
    LicenseRejected {
        source_id: String,
        license: String,
        reason: String,
    },

    #[error("sensitive species '{taxon}' cannot expose raw coordinates (tier {tier})")]
    SensitiveCoordinateDisclosure { taxon: String, tier: String },

    #[error("confidence laundering detected on edge '{edge_id}': {reason}")]
    ConfidenceLaundering { edge_id: String, reason: String },

    #[error("unit conversion error for '{unit}': {reason}")]
    UnitConversionError { unit: String, reason: String },

    #[error("timestamp error for input '{input}': {reason}")]
    TimestampParseError { input: String, reason: String },

    #[error("taxonomy resolution error for '{query}': {reason}")]
    TaxonomyResolutionError { query: String, reason: String },

    #[error("numeric instability in '{stage}': {reason}")]
    NumericInstability { stage: String, reason: String },

    #[error("resource limit exceeded for '{resource}': used {used}, limit {limit}")]
    ResourceLimitExceeded {
        resource: String,
        used: u64,
        limit: u64,
    },

    #[error("duplicate survey fold detected between '{fold_a}' and '{fold_b}': {reason}")]
    DuplicateFoldDetected {
        fold_a: String,
        fold_b: String,
        reason: String,
    },

    #[error("verification mismatch in '{check}': {reason}")]
    VerificationMismatch { check: String, reason: String },

    #[error("storage I/O failure at '{path}': {reason}")]
    StorageIoError { path: String, reason: String },

    #[error("serialization failure: {0}")]
    SerializationError(#[from] serde_json::Error),

    #[error("entity not found: {0}")]
    NotFound(String),
}

impl LedgerError {
    /// Returns the stable machine-readable error code for structured status payloads.
    pub fn code(&self) -> ErrorCode {
        match self {
            Self::InvalidConfigVersion { .. } => ErrorCode::InvalidConfigVersion,
            Self::InvalidConfigValue { .. } => ErrorCode::InvalidConfigValue,
            Self::LicenseRejected { .. } => ErrorCode::LicenseRejected,
            Self::SensitiveCoordinateDisclosure { .. } => ErrorCode::SensitiveCoordinateDisclosure,
            Self::ConfidenceLaundering { .. } => ErrorCode::ConfidenceLaundering,
            Self::UnitConversionError { .. } => ErrorCode::UnitConversionError,
            Self::TimestampParseError { .. } => ErrorCode::TimestampParseError,
            Self::TaxonomyResolutionError { .. } => ErrorCode::TaxonomyResolutionError,
            Self::NumericInstability { .. } => ErrorCode::NumericInstability,
            Self::ResourceLimitExceeded { .. } => ErrorCode::ResourceLimitExceeded,
            Self::DuplicateFoldDetected { .. } => ErrorCode::DuplicateFoldDetected,
            Self::VerificationMismatch { .. } => ErrorCode::VerificationMismatch,
            Self::StorageIoError { .. } => ErrorCode::StorageIoError,
            Self::SerializationError(_) => ErrorCode::SerializationError,
            Self::NotFound(_) => ErrorCode::NotFound,
        }
    }
}

pub type LedgerResult<T> = Result<T, LedgerError>;
