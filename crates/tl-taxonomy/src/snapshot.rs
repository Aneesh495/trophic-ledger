use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use tl_types::hash::{sha256_canonical_json, ContentDigest};
use tl_types::{LedgerError, LedgerResult, TaxonId, TaxonNameRecord, TaxonNode};

/// Versioned, content-addressed taxonomic backbone snapshot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TaxonSnapshot {
    pub schema_version: String,
    pub resolver_version: String,
    pub created_utc: String,
    pub nodes: BTreeMap<TaxonId, TaxonNode>,
    pub name_index: BTreeMap<String, Vec<TaxonNameRecord>>,
    pub sensitive_taxa: BTreeSet<TaxonId>,
    pub snapshot_sha256: Option<ContentDigest>,
}

impl TaxonSnapshot {
    /// Creates an empty snapshot with the requested resolver version tag.
    pub fn new(resolver_version: impl Into<String>, created_utc: impl Into<String>) -> Self {
        Self {
            schema_version: "trophic-taxonomy-snapshot/v1".to_string(),
            resolver_version: resolver_version.into(),
            created_utc: created_utc.into(),
            nodes: BTreeMap::new(),
            name_index: BTreeMap::new(),
            sensitive_taxa: BTreeSet::new(),
            snapshot_sha256: None,
        }
    }

    /// Inserts or updates a canonical taxon node and indexes its accepted name.
    pub fn insert_node(&mut self, node: TaxonNode) {
        let key = node.accepted_name.to_ascii_lowercase();
        let rec = TaxonNameRecord {
            raw_name: node.accepted_name.clone(),
            normalized_name: key.clone(),
            target_taxon_id: node.taxon_id.clone(),
            status: node.status,
            rank: node.rank,
            valid_from_year: node.valid_from_year,
            valid_to_year: node.valid_to_year,
            authority: node.authority.clone(),
            confidence: 1.0,
        };
        let entry = self.name_index.entry(key).or_default();
        if !entry.iter().any(|existing| existing.target_taxon_id == rec.target_taxon_id && existing.status == rec.status) {
            entry.push(rec);
        }
        self.nodes.insert(node.taxon_id.clone(), node);
    }

    /// Registers a historical synonym, homonym, or vernacular alias pointing to an existing taxon ID.
    pub fn insert_name_alias(&mut self, record: TaxonNameRecord) -> LedgerResult<()> {
        if !self.nodes.contains_key(&record.target_taxon_id) {
            return Err(LedgerError::TaxonomyResolutionError {
                query: record.raw_name,
                reason: format!("target taxon_id '{}' does not exist in snapshot", record.target_taxon_id.as_str()),
            });
        }
        let key = record.normalized_name.to_ascii_lowercase();
        let entry = self.name_index.entry(key).or_default();
        if !entry.iter().any(|e| e.target_taxon_id == record.target_taxon_id && e.raw_name == record.raw_name) {
            entry.push(record);
        }
        Ok(())
    }

    /// Marks a taxon ID as sensitive, enforcing spatial grid aggregation across the ledger.
    pub fn mark_sensitive(&mut self, taxon_id: TaxonId) {
        self.sensitive_taxa.insert(taxon_id);
    }

    /// Returns true if the taxon requires spatial generalization.
    pub fn is_sensitive(&self, taxon_id: &TaxonId) -> bool {
        self.sensitive_taxa.contains(taxon_id)
    }

    /// Computes and embeds the canonical SHA-256 digest of the snapshot body.
    pub fn seal(&mut self) -> LedgerResult<ContentDigest> {
        let mut copy = self.clone();
        copy.snapshot_sha256 = None;
        let digest = sha256_canonical_json(&copy)?;
        self.snapshot_sha256 = Some(digest.clone());
        Ok(digest)
    }

    /// Verifies the embedded snapshot digest matches the current content.
    pub fn verify_digest(&self) -> LedgerResult<()> {
        let expected = self
            .snapshot_sha256
            .as_ref()
            .ok_or_else(|| LedgerError::VerificationMismatch {
                check: "taxonomy_snapshot.sha256".into(),
                reason: "snapshot has not been sealed".into(),
            })?;
        let mut copy = self.clone();
        copy.snapshot_sha256 = None;
        let actual = sha256_canonical_json(&copy)?;
        if &actual != expected {
            return Err(LedgerError::VerificationMismatch {
                check: "taxonomy_snapshot.sha256".into(),
                reason: format!("expected {}, recomputed {}", expected.as_str(), actual.as_str()),
            });
        }
        Ok(())
    }

    /// Saves the sealed snapshot atomically via a temporary sibling file.
    pub fn save_atomic(&mut self, path: &Path) -> LedgerResult<ContentDigest> {
        let digest = self.seal()?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| LedgerError::StorageIoError {
                path: parent.display().to_string(),
                reason: e.to_string(),
            })?;
        }
        let tmp = path.with_extension("json.tmp");
        let bytes = serde_json::to_vec_pretty(self)?;
        fs::write(&tmp, bytes).map_err(|e| LedgerError::StorageIoError {
            path: tmp.display().to_string(),
            reason: e.to_string(),
        })?;
        fs::rename(&tmp, path).map_err(|e| LedgerError::StorageIoError {
            path: path.display().to_string(),
            reason: e.to_string(),
        })?;
        Ok(digest)
    }

    /// Loads and digest-verifies a snapshot JSON file.
    pub fn load_verified(path: &Path) -> LedgerResult<Self> {
        let text = fs::read_to_string(path).map_err(|e| LedgerError::StorageIoError {
            path: path.display().to_string(),
            reason: e.to_string(),
        })?;
        let snap: Self = serde_json::from_str(&text)?;
        snap.verify_digest()?;
        Ok(snap)
    }
}
