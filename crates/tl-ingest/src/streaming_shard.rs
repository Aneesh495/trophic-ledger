use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use tl_types::hash::{sha256_canonical_json, ContentDigest};
use tl_types::{InteractionRecord, LedgerError, LedgerResult, ResourceBounds};

/// Restartable checkpoint persisted across long-running sharded ingestion sessions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IngestCheckpoint {
    pub schema_version: String,
    pub source_id: String,
    pub bytes_processed: u64,
    pub records_accepted: usize,
    pub records_skipped_duplicate: usize,
    pub records_rejected: usize,
    pub last_record_id: Option<String>,
    pub completed: bool,
    pub checkpoint_sha256: Option<ContentDigest>,
}

impl IngestCheckpoint {
    pub fn new(source_id: impl Into<String>) -> Self {
        Self {
            schema_version: "trophic-ingest-checkpoint/v1".to_string(),
            source_id: source_id.into(),
            bytes_processed: 0,
            records_accepted: 0,
            records_skipped_duplicate: 0,
            records_rejected: 0,
            last_record_id: None,
            completed: false,
            checkpoint_sha256: None,
        }
    }

    /// Saves the checkpoint atomically via a temporary file rename so partial crashes never corrupt state.
    pub fn save_atomic(&mut self, path: &Path) -> LedgerResult<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| LedgerError::StorageIoError {
                path: parent.display().to_string(),
                reason: e.to_string(),
            })?;
        }
        let mut copy = self.clone();
        copy.checkpoint_sha256 = None;
        self.checkpoint_sha256 = Some(sha256_canonical_json(&copy)?);

        let tmp = path.with_extension("ckpt.tmp");
        fs::write(&tmp, serde_json::to_vec_pretty(self)?).map_err(|e| LedgerError::StorageIoError {
            path: tmp.display().to_string(),
            reason: e.to_string(),
        })?;
        fs::rename(&tmp, path).map_err(|e| LedgerError::StorageIoError {
            path: path.display().to_string(),
            reason: e.to_string(),
        })?;
        Ok(())
    }

    /// Loads and digest-verifies a checkpoint prior to resuming interrupted ingestion.
    pub fn load_verified(path: &Path) -> LedgerResult<Self> {
        let raw = fs::read_to_string(path).map_err(|e| LedgerError::StorageIoError {
            path: path.display().to_string(),
            reason: e.to_string(),
        })?;
        let ckpt: Self = serde_json::from_str(&raw)?;
        let expected = ckpt
            .checkpoint_sha256
            .as_ref()
            .ok_or_else(|| LedgerError::VerificationMismatch {
                check: "ingest_checkpoint.sha256".into(),
                reason: "missing checkpoint digest".into(),
            })?;
        let mut copy = ckpt.clone();
        copy.checkpoint_sha256 = None;
        let actual = sha256_canonical_json(&copy)?;
        if &actual != expected {
            return Err(LedgerError::VerificationMismatch {
                check: "ingest_checkpoint.sha256".into(),
                reason: "checkpoint corrupted or tampered".into(),
            });
        }
        Ok(ckpt)
    }
}

/// Deterministic shard-merging deduplicator enforcing resource bounds and preserving
/// exact duplicate counts across restarts.
#[derive(Debug, Default)]
pub struct InteractionDeduplicator {
    seen_ids: BTreeSet<String>,
    per_source_counts: BTreeMap<String, usize>,
    max_records: usize,
}

impl InteractionDeduplicator {
    pub fn new(bounds: &ResourceBounds, max_total_records: usize) -> LedgerResult<Self> {
        bounds.validate()?;
        Ok(Self {
            seen_ids: BTreeSet::new(),
            per_source_counts: BTreeMap::new(),
            max_records: max_total_records.max(1),
        })
    }

    /// Deduplicates an incoming batch against already-committed IDs while checking capacity limits.
    pub fn filter_batch(
        &mut self,
        batch: Vec<InteractionRecord>,
        checkpoint: &mut IngestCheckpoint,
    ) -> LedgerResult<Vec<InteractionRecord>> {
        let mut accepted = Vec::with_capacity(batch.len());
        for rec in batch {
            if !self.seen_ids.insert(rec.record_id.clone()) {
                checkpoint.records_skipped_duplicate += 1;
                continue;
            }
            if self.seen_ids.len() > self.max_records {
                return Err(LedgerError::ResourceLimitExceeded {
                    resource: "interaction_records".into(),
                    used: self.seen_ids.len() as u64,
                    limit: self.max_records as u64,
                });
            }
            *self
                .per_source_counts
                .entry(rec.source_id.clone())
                .or_insert(0) += 1;
            checkpoint.last_record_id = Some(rec.record_id.clone());
            checkpoint.records_accepted += 1;
            accepted.push(rec);
        }
        Ok(accepted)
    }

    pub fn per_source_counts(&self) -> &BTreeMap<String, usize> {
        &self.per_source_counts
    }
}
