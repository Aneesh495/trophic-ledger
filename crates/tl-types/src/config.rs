use crate::error::{LedgerError, LedgerResult};
use crate::provenance::LicenseKind;
use serde::{Deserialize, Serialize};

/// Canonical schema version tag required by all persisted and CLI configurations.
pub const CONFIG_SCHEMA_V1: &str = "trophic-ledger/v1";

/// Maximum local storage footprint permitted per attributed project (5 GB).
pub const MAX_PROJECT_STORAGE_BYTES: u64 = 5_000_000_000;

/// Hard resource limits enforced prior to ingestion, training, or simulation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResourceBounds {
    pub max_memory_bytes: u64,
    pub max_storage_bytes: u64,
    pub max_transfer_bytes: u64,
    pub max_runtime_seconds: u64,
    pub max_shard_records: usize,
    pub max_workers: usize,
}

impl Default for ResourceBounds {
    fn default() -> Self {
        Self {
            max_memory_bytes: 2_000_000_000,
            max_storage_bytes: 2_500_000_000,
            max_transfer_bytes: 250_000_000,
            max_runtime_seconds: 900,
            max_shard_records: 25_000,
            max_workers: 4,
        }
    }
}

impl ResourceBounds {
    /// Validates resource bounds before allocating buffers or staging downloads.
    pub fn validate(&self) -> LedgerResult<()> {
        if self.max_memory_bytes < 64 * 1024 * 1024 {
            return Err(LedgerError::InvalidConfigValue {
                field: "resource_bounds.max_memory_bytes".into(),
                reason: "must be at least 64 MiB".into(),
            });
        }
        if self.max_storage_bytes == 0 || self.max_storage_bytes > MAX_PROJECT_STORAGE_BYTES {
            return Err(LedgerError::InvalidConfigValue {
                field: "resource_bounds.max_storage_bytes".into(),
                reason: format!("must be between 1 and {} bytes", MAX_PROJECT_STORAGE_BYTES),
            });
        }
        if self.max_transfer_bytes == 0 || self.max_transfer_bytes > self.max_storage_bytes {
            return Err(LedgerError::InvalidConfigValue {
                field: "resource_bounds.max_transfer_bytes".into(),
                reason: "must be positive and <= max_storage_bytes".into(),
            });
        }
        if self.max_runtime_seconds == 0 {
            return Err(LedgerError::InvalidConfigValue {
                field: "resource_bounds.max_runtime_seconds".into(),
                reason: "must be > 0".into(),
            });
        }
        if self.max_shard_records == 0 {
            return Err(LedgerError::InvalidConfigValue {
                field: "resource_bounds.max_shard_records".into(),
                reason: "must be > 0".into(),
            });
        }
        if self.max_workers == 0 || self.max_workers > 64 {
            return Err(LedgerError::InvalidConfigValue {
                field: "resource_bounds.max_workers".into(),
                reason: "must be between 1 and 64".into(),
            });
        }
        Ok(())
    }
}

/// Ingestion policy and sensitivity enforcement settings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IngestionConfig {
    pub allowed_licenses: Vec<LicenseKind>,
    pub allow_unverified_citation_only: bool,
    pub sensitive_min_grid_deg: f64,
    pub public_display_grid_deg: f64,
    pub min_taxon_rank_depth: usize,
    pub reject_url_taxon_tokens: bool,
}

impl Default for IngestionConfig {
    fn default() -> Self {
        Self {
            allowed_licenses: vec![
                LicenseKind::Cc0,
                LicenseKind::CcBy,
                LicenseKind::CcBySa,
                LicenseKind::CcByNc,
                LicenseKind::OpenGovernment,
                LicenseKind::CustomPermissive,
            ],
            allow_unverified_citation_only: false,
            sensitive_min_grid_deg: 1.0,
            public_display_grid_deg: 0.25,
            min_taxon_rank_depth: 2,
            reject_url_taxon_tokens: true,
        }
    }
}

impl IngestionConfig {
    /// Checks ingestion thresholds and ensures sensitive species are strictly coarser than 0.5 deg.
    pub fn validate(&self) -> LedgerResult<()> {
        if self.allowed_licenses.is_empty() {
            return Err(LedgerError::InvalidConfigValue {
                field: "ingestion.allowed_licenses".into(),
                reason: "at least one license must be permitted".into(),
            });
        }
        if self.allowed_licenses.contains(&LicenseKind::Restricted) {
            return Err(LedgerError::InvalidConfigValue {
                field: "ingestion.allowed_licenses".into(),
                reason: "restricted license cannot be allowed".into(),
            });
        }
        if !self.sensitive_min_grid_deg.is_finite() || self.sensitive_min_grid_deg < 0.5 {
            return Err(LedgerError::InvalidConfigValue {
                field: "ingestion.sensitive_min_grid_deg".into(),
                reason: "sensitive grid resolution must be finite and >= 0.5 degrees".into(),
            });
        }
        if !self.public_display_grid_deg.is_finite() || self.public_display_grid_deg <= 0.0 {
            return Err(LedgerError::InvalidConfigValue {
                field: "ingestion.public_display_grid_deg".into(),
                reason: "public display grid resolution must be > 0".into(),
            });
        }
        Ok(())
    }
}

/// Machine learning and dynamical simulation configuration.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModelConfig {
    pub seeds: Vec<u64>,
    pub negative_sampling_ratio: f64,
    pub max_epochs: usize,
    pub learning_rate: f64,
    pub l2_regularization: f64,
    pub calibration_bins: usize,
    pub bootstrap_replicates: usize,
    pub ode_horizon_years: f64,
    pub ode_dt_years: f64,
}

impl Default for ModelConfig {
    fn default() -> Self {
        Self {
            seeds: vec![17, 42, 97],
            negative_sampling_ratio: 2.0,
            max_epochs: 80,
            learning_rate: 0.025,
            l2_regularization: 1e-3,
            calibration_bins: 10,
            bootstrap_replicates: 64,
            ode_horizon_years: 25.0,
            ode_dt_years: 0.05,
        }
    }
}

impl ModelConfig {
    /// Validates optimizer hyperparameters, seed diversity, and dynamical integration step sizes.
    pub fn validate(&self) -> LedgerResult<()> {
        if self.seeds.len() < 3 {
            return Err(LedgerError::InvalidConfigValue {
                field: "model.seeds".into(),
                reason: "at least 3 distinct random seeds are required".into(),
            });
        }
        let mut unique = self.seeds.clone();
        unique.sort_unstable();
        unique.dedup();
        if unique.len() != self.seeds.len() {
            return Err(LedgerError::InvalidConfigValue {
                field: "model.seeds".into(),
                reason: "seeds must be distinct".into(),
            });
        }
        if !self.negative_sampling_ratio.is_finite() || self.negative_sampling_ratio <= 0.0 {
            return Err(LedgerError::InvalidConfigValue {
                field: "model.negative_sampling_ratio".into(),
                reason: "must be finite and > 0".into(),
            });
        }
        if self.max_epochs == 0 {
            return Err(LedgerError::InvalidConfigValue {
                field: "model.max_epochs".into(),
                reason: "must be > 0".into(),
            });
        }
        if !self.learning_rate.is_finite() || self.learning_rate <= 0.0 || self.learning_rate > 1.0 {
            return Err(LedgerError::InvalidConfigValue {
                field: "model.learning_rate".into(),
                reason: "must be in (0, 1]".into(),
            });
        }
        if self.calibration_bins < 5 {
            return Err(LedgerError::InvalidConfigValue {
                field: "model.calibration_bins".into(),
                reason: "must be >= 5".into(),
            });
        }
        if !self.ode_horizon_years.is_finite()
            || self.ode_horizon_years <= 0.0
            || !self.ode_dt_years.is_finite()
            || self.ode_dt_years <= 0.0
            || self.ode_dt_years >= self.ode_horizon_years
        {
            return Err(LedgerError::InvalidConfigValue {
                field: "model.ode_dt_years".into(),
                reason: "ODE time step must be positive and smaller than horizon".into(),
            });
        }
        Ok(())
    }
}

/// Top-level versioned Trophic Ledger configuration.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ConfigV1 {
    pub schema_version: String,
    pub project_name: String,
    pub resource_bounds: ResourceBounds,
    pub ingestion: IngestionConfig,
    pub model: ModelConfig,
}

impl Default for ConfigV1 {
    fn default() -> Self {
        Self {
            schema_version: CONFIG_SCHEMA_V1.to_string(),
            project_name: "trophic-ledger".to_string(),
            resource_bounds: ResourceBounds::default(),
            ingestion: IngestionConfig::default(),
            model: ModelConfig::default(),
        }
    }
}

impl ConfigV1 {
    /// Parses JSON configuration and enforces schema version + invariant checks before mutation.
    pub fn from_json_str(raw: &str) -> LedgerResult<Self> {
        let cfg: Self = serde_json::from_str(raw)?;
        cfg.validate()?;
        Ok(cfg)
    }

    /// Validates all nested configuration subsections.
    pub fn validate(&self) -> LedgerResult<()> {
        if self.schema_version != CONFIG_SCHEMA_V1 {
            return Err(LedgerError::InvalidConfigVersion {
                expected: CONFIG_SCHEMA_V1.to_string(),
                found: self.schema_version.clone(),
            });
        }
        if self.project_name.trim().is_empty() {
            return Err(LedgerError::InvalidConfigValue {
                field: "project_name".into(),
                reason: "must be non-empty".into(),
            });
        }
        self.resource_bounds.validate()?;
        self.ingestion.validate()?;
        self.model.validate()?;
        Ok(())
    }
}
