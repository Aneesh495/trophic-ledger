use crate::license::{summarize_licenses, validate_source_license};
use crate::traits_store::TraitCatalog;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io::{BufRead, BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};
use tl_taxonomy::TaxonSnapshot;
use tl_types::hash::{sha256_file, LedgerManifest, ManifestEntry};
use tl_types::provenance::{EvidenceChannel, EvidenceEdgeBundle, ProvenanceStamp};
use tl_types::{
    IngestionConfig, InteractionRecord, LedgerError, LedgerResult, ResourceBounds, SourceMetadata,
    SurveyObservation,
};

/// Safe temporary staging directory cleaned up automatically on drop.
pub struct StagingGuard {
    path: PathBuf,
    committed: bool,
}

impl StagingGuard {
    pub fn create(base_dir: &Path) -> LedgerResult<Self> {
        let staging = base_dir.with_extension("staging");
        if staging.exists() {
            let _ = fs::remove_dir_all(&staging);
        }
        fs::create_dir_all(&staging).map_err(|e| LedgerError::StorageIoError {
            path: staging.display().to_string(),
            reason: e.to_string(),
        })?;
        Ok(Self {
            path: staging,
            committed: false,
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Atomically swaps staged output into `target_dir`.
    pub fn commit_into(mut self, target_dir: &Path) -> LedgerResult<()> {
        let backup = target_dir.with_extension("backup_prev");
        if backup.exists() {
            let _ = fs::remove_dir_all(&backup);
        }
        if target_dir.exists() {
            fs::rename(target_dir, &backup).map_err(|e| LedgerError::StorageIoError {
                path: target_dir.display().to_string(),
                reason: e.to_string(),
            })?;
        }
        if let Err(e) = fs::rename(&self.path, target_dir) {
            if backup.exists() {
                let _ = fs::rename(&backup, target_dir);
            }
            return Err(LedgerError::StorageIoError {
                path: target_dir.display().to_string(),
                reason: e.to_string(),
            });
        }
        if backup.exists() {
            let _ = fs::remove_dir_all(&backup);
        }
        self.committed = true;
        Ok(())
    }
}

impl Drop for StagingGuard {
    fn drop(&mut self) {
        if !self.committed && self.path.exists() {
            let _ = fs::remove_dir_all(&self.path);
        }
    }
}

/// Directory layout for a persisted Trophic Ledger corpus.
#[derive(Debug, Clone)]
pub struct LedgerPaths {
    pub root: PathBuf,
}

impl LedgerPaths {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    pub fn manifest(&self) -> PathBuf {
        self.root.join("manifest.json")
    }

    pub fn taxonomy(&self) -> PathBuf {
        self.root.join("taxonomy.json")
    }

    pub fn traits(&self) -> PathBuf {
        self.root.join("traits.json")
    }

    pub fn sources(&self) -> PathBuf {
        self.root.join("sources.json")
    }

    pub fn summary(&self) -> PathBuf {
        self.root.join("corpus_summary.json")
    }
}

/// Meaningful corpus statistics required by Gate G01.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CorpusSummary {
    pub total_interactions: usize,
    pub total_observations: usize,
    pub distinct_taxa: usize,
    pub distinct_sources: usize,
    pub sensitive_taxa_count: usize,
    pub by_channel: BTreeMap<String, usize>,
    pub by_biome: BTreeMap<String, usize>,
    pub by_interaction_kind: BTreeMap<String, usize>,
    pub by_decade: BTreeMap<String, usize>,
    pub by_license: BTreeMap<String, usize>,
    pub total_disk_bytes: u64,
}

/// In-memory and sharded-disk auditable Trophic Ledger store.
#[derive(Debug, Clone)]
pub struct ShardedLedger {
    pub taxonomy: TaxonSnapshot,
    pub traits: TraitCatalog,
    pub sources: BTreeMap<String, SourceMetadata>,
    pub interactions: Vec<InteractionRecord>,
    pub observations: Vec<SurveyObservation>,
    pub edge_bundles: BTreeMap<String, EvidenceEdgeBundle>,
}

impl ShardedLedger {
    pub fn new(taxonomy: TaxonSnapshot, traits: TraitCatalog) -> Self {
        Self {
            taxonomy,
            traits,
            sources: BTreeMap::new(),
            interactions: Vec::new(),
            observations: Vec::new(),
            edge_bundles: BTreeMap::new(),
        }
    }

    /// Registers a dataset source after verifying its license against policy.
    pub fn register_source(
        &mut self,
        source: SourceMetadata,
        cfg: &IngestionConfig,
    ) -> LedgerResult<()> {
        validate_source_license(&source, cfg)?;
        self.sources.insert(source.source_id.clone(), source);
        Ok(())
    }

    /// Appends interactions while enforcing deduplication, license validation,
    /// sensitive coordinate checks, and strict evidence-channel separation.
    pub fn append_interactions(
        &mut self,
        records: Vec<InteractionRecord>,
        cfg: &IngestionConfig,
    ) -> LedgerResult<usize> {
        let mut seen_ids: BTreeSet<String> = self
            .interactions
            .iter()
            .map(|r| r.record_id.clone())
            .collect();
        let mut added = 0usize;

        for rec in records {
            if seen_ids.contains(&rec.record_id) {
                continue;
            }
            if !cfg.allowed_licenses.contains(&rec.license) {
                return Err(LedgerError::LicenseRejected {
                    source_id: rec.source_id,
                    license: format!("{:?}", rec.license),
                    reason: "interaction license disallowed".into(),
                });
            }
            if let Some(loc) = &rec.survey.location {
                let sensitive = self.taxonomy.is_sensitive(&rec.source_taxon_id)
                    || self.taxonomy.is_sensitive(&rec.target_taxon_id);
                if sensitive {
                    loc.verify_sensitivity_policy(&format!(
                        "{}->{}",
                        rec.source_taxon_id.as_str(),
                        rec.target_taxon_id.as_str()
                    ))?;
                }
            }

            let edge_key = format!(
                "{}->{}",
                rec.source_taxon_id.as_str(),
                rec.target_taxon_id.as_str()
            );
            let bundle = self.edge_bundles.entry(edge_key.clone()).or_insert_with(|| {
                EvidenceEdgeBundle::new(
                    edge_key,
                    rec.source_taxon_id.as_str().to_string(),
                    rec.target_taxon_id.as_str().to_string(),
                )
            });

            let weight = (rec.observed_count as f64).max(1.0);
            bundle.push_stamp(ProvenanceStamp {
                record_id: rec.record_id.clone(),
                source_id: rec.source_id.clone(),
                license: rec.license,
                channel: rec.channel,
                feeding_method: rec.feeding_method,
                citation: rec.citation.clone(),
                doi: rec.doi.clone(),
                recorded_year: rec.timestamp.as_ref().map(|t| t.year),
                weight,
                is_hypothesis: rec.is_hypothesis,
            })?;

            seen_ids.insert(rec.record_id.clone());
            self.interactions.push(rec);
            added += 1;
        }
        Ok(added)
    }

    /// Appends population survey observations with deduplication and sensitivity checks.
    pub fn append_observations(
        &mut self,
        obs_list: Vec<SurveyObservation>,
        cfg: &IngestionConfig,
    ) -> LedgerResult<usize> {
        let mut seen: BTreeSet<String> = self
            .observations
            .iter()
            .map(|o| o.observation_id.clone())
            .collect();
        let mut added = 0usize;
        for obs in obs_list {
            if seen.contains(&obs.observation_id) {
                continue;
            }
            if !cfg.allowed_licenses.contains(&obs.license) {
                return Err(LedgerError::LicenseRejected {
                    source_id: obs.source_id,
                    license: format!("{:?}", obs.license),
                    reason: "observation license disallowed".into(),
                });
            }
            if let Some(loc) = &obs.survey.location {
                if self.taxonomy.is_sensitive(&obs.taxon_id) {
                    loc.verify_sensitivity_policy(obs.taxon_id.as_str())?;
                }
            }
            seen.insert(obs.observation_id.clone());
            self.observations.push(obs);
            added += 1;
        }
        Ok(added)
    }

    /// Computes corpus breakdowns by channel, biome, interaction kind, decade, and license.
    pub fn summarize(&self, total_disk_bytes: u64) -> CorpusSummary {
        let mut taxa = BTreeSet::new();
        let mut by_channel = BTreeMap::new();
        let mut by_biome = BTreeMap::new();
        let mut by_interaction_kind = BTreeMap::new();
        let mut by_decade = BTreeMap::new();

        for rec in &self.interactions {
            taxa.insert(rec.source_taxon_id.clone());
            taxa.insert(rec.target_taxon_id.clone());
            *by_channel
                .entry(format!("{:?}", rec.channel))
                .or_insert(0) += 1;
            *by_biome
                .entry(format!("{:?}", rec.survey.biome))
                .or_insert(0) += 1;
            *by_interaction_kind
                .entry(format!("{:?}", rec.interaction_kind))
                .or_insert(0) += 1;
            let dec = rec
                .timestamp
                .as_ref()
                .map(|t| format!("{}s", t.decade()))
                .unwrap_or_else(|| "undated".to_string());
            *by_decade.entry(dec).or_insert(0) += 1;
        }
        for obs in &self.observations {
            taxa.insert(obs.taxon_id.clone());
        }

        CorpusSummary {
            total_interactions: self.interactions.len(),
            total_observations: self.observations.len(),
            distinct_taxa: taxa.len(),
            distinct_sources: self.sources.len(),
            sensitive_taxa_count: self.taxonomy.sensitive_taxa.len(),
            by_channel,
            by_biome,
            by_interaction_kind,
            by_decade,
            by_license: summarize_licenses(&self.sources),
            total_disk_bytes,
        }
    }

    /// Persists the entire ledger into sharded JSONL files atomically inside a staging dir,
    /// enforcing storage bounds and building a SHA-256 manifest.
    pub fn save_sharded(
        &mut self,
        target_dir: &Path,
        bounds: &ResourceBounds,
        source_revision: &str,
    ) -> LedgerResult<(LedgerManifest, CorpusSummary)> {
        bounds.validate()?;
        if let Some(parent) = target_dir.parent() {
            fs::create_dir_all(parent).map_err(|e| LedgerError::StorageIoError {
                path: parent.display().to_string(),
                reason: e.to_string(),
            })?;
        }
        let guard = StagingGuard::create(target_dir)?;
        let stage = guard.path().to_path_buf();
        let shards_dir = stage.join("shards");
        fs::create_dir_all(&shards_dir).map_err(|e| LedgerError::StorageIoError {
            path: shards_dir.display().to_string(),
            reason: e.to_string(),
        })?;

        self.taxonomy.save_atomic(&stage.join("taxonomy.json"))?;
        write_json_pretty(&stage.join("traits.json"), &self.traits)?;
        write_json_pretty(&stage.join("sources.json"), &self.sources)?;

        let mut entries = Vec::new();
        for (rel, role) in [
            ("taxonomy.json", "taxonomy_snapshot"),
            ("traits.json", "functional_traits"),
            ("sources.json", "source_metadata"),
        ] {
            let (digest, bytes) = sha256_file(&stage.join(rel))?;
            entries.push(ManifestEntry {
                relative_path: rel.to_string(),
                sha256: digest,
                bytes,
                role: role.to_string(),
            });
        }

        // Write interaction shards bounded by `max_shard_records`
        let shard_size = bounds.max_shard_records.max(1);
        for (idx, chunk) in self.interactions.chunks(shard_size).enumerate() {
            let rel = format!("shards/interactions_{:04}.jsonl", idx);
            let p = stage.join(&rel);
            write_jsonl(&p, chunk)?;
            let (digest, bytes) = sha256_file(&p)?;
            entries.push(ManifestEntry {
                relative_path: rel,
                sha256: digest,
                bytes,
                role: "interaction_shard".to_string(),
            });
        }

        for (idx, chunk) in self.observations.chunks(shard_size).enumerate() {
            let rel = format!("shards/observations_{:04}.jsonl", idx);
            let p = stage.join(&rel);
            write_jsonl(&p, chunk)?;
            let (digest, bytes) = sha256_file(&p)?;
            entries.push(ManifestEntry {
                relative_path: rel,
                sha256: digest,
                bytes,
                role: "observation_shard".to_string(),
            });
        }

        let bundles_vec: Vec<&EvidenceEdgeBundle> = self.edge_bundles.values().collect();
        for b in &bundles_vec {
            b.verify_separation()?;
        }
        write_jsonl(&stage.join("edge_bundles.jsonl"), &bundles_vec)?;
        let (b_digest, b_bytes) = sha256_file(&stage.join("edge_bundles.jsonl"))?;
        entries.push(ManifestEntry {
            relative_path: "edge_bundles.jsonl".to_string(),
            sha256: b_digest,
            bytes: b_bytes,
            role: "evidence_bundles".to_string(),
        });

        let total_bytes: u64 = entries.iter().map(|e| e.bytes).sum();
        if total_bytes > bounds.max_storage_bytes {
            return Err(LedgerError::ResourceLimitExceeded {
                resource: "ledger_storage_bytes".into(),
                used: total_bytes,
                limit: bounds.max_storage_bytes,
            });
        }

        let summary = self.summarize(total_bytes);
        write_json_pretty(&stage.join("corpus_summary.json"), &summary)?;
        let (s_digest, s_bytes) = sha256_file(&stage.join("corpus_summary.json"))?;
        entries.push(ManifestEntry {
            relative_path: "corpus_summary.json".to_string(),
            sha256: s_digest,
            bytes: s_bytes,
            role: "corpus_summary".to_string(),
        });

        let manifest = LedgerManifest::build(
            chrono_now_iso(),
            source_revision.to_string(),
            entries,
        )?;
        write_json_pretty(&stage.join("manifest.json"), &manifest)?;

        guard.commit_into(target_dir)?;
        Ok((manifest, summary))
    }

    /// Loads a sharded ledger from disk and verifies every shard SHA-256 against `manifest.json`.
    pub fn load_verified(root: &Path, cfg: &IngestionConfig) -> LedgerResult<Self> {
        let paths = LedgerPaths::new(root);
        let manifest_str = fs::read_to_string(paths.manifest()).map_err(|e| {
            LedgerError::StorageIoError {
                path: paths.manifest().display().to_string(),
                reason: e.to_string(),
            }
        })?;
        let manifest: LedgerManifest = serde_json::from_str(&manifest_str)?;
        manifest.verify_aggregate()?;

        for entry in &manifest.entries {
            let full = root.join(&entry.relative_path);
            let (actual, bytes) = sha256_file(&full)?;
            if actual != entry.sha256 || bytes != entry.bytes {
                return Err(LedgerError::VerificationMismatch {
                    check: format!("ledger_entry:{}", entry.relative_path),
                    reason: format!(
                        "hash/byte mismatch: expected {} ({} B), got {} ({} B)",
                        entry.sha256.as_str(),
                        entry.bytes,
                        actual.as_str(),
                        bytes
                    ),
                });
            }
        }

        let taxonomy = TaxonSnapshot::load_verified(&paths.taxonomy())?;
        let traits: TraitCatalog = read_json(&paths.traits())?;
        let sources: BTreeMap<String, SourceMetadata> = read_json(&paths.sources())?;

        let mut interactions = Vec::new();
        let mut observations = Vec::new();
        for entry in &manifest.entries {
            let full = root.join(&entry.relative_path);
            if entry.role == "interaction_shard" {
                let mut rows: Vec<InteractionRecord> = read_jsonl(&full)?;
                interactions.append(&mut rows);
            } else if entry.role == "observation_shard" {
                let mut rows: Vec<SurveyObservation> = read_jsonl(&full)?;
                observations.append(&mut rows);
            }
        }

        let mut ledger = Self::new(taxonomy, traits);
        for s in sources.into_values() {
            ledger.register_source(s, cfg)?;
        }
        ledger.append_interactions(interactions, cfg)?;
        ledger.append_observations(observations, cfg)?;

        // Verify evidence bundles have zero confidence laundering
        for bundle in ledger.edge_bundles.values() {
            bundle.verify_separation()?;
        }
        let has_feeding_only_check = ledger
            .edge_bundles
            .values()
            .all(|b| b.channel_consistency_ok());
        if !has_feeding_only_check {
            return Err(LedgerError::ConfidenceLaundering {
                edge_id: "ledger".into(),
                reason: "bundle channel consistency failed".into(),
            });
        }
        Ok(ledger)
    }
}

trait BundleCheckExt {
    fn channel_consistency_ok(&self) -> bool;
}

impl BundleCheckExt for EvidenceEdgeBundle {
    fn channel_consistency_ok(&self) -> bool {
        if self.feeding_evidence.is_empty() && self.feeding_support_score > 0.0 {
            return false;
        }
        self.feeding_evidence
            .iter()
            .all(|s| s.channel == EvidenceChannel::DirectFeeding && !s.is_hypothesis)
    }
}

fn write_json_pretty<T: Serialize>(path: &Path, val: &T) -> LedgerResult<()> {
    let bytes = serde_json::to_vec_pretty(val)?;
    fs::write(path, bytes).map_err(|e| LedgerError::StorageIoError {
        path: path.display().to_string(),
        reason: e.to_string(),
    })
}

fn read_json<T: for<'de> Deserialize<'de>>(path: &Path) -> LedgerResult<T> {
    let s = fs::read_to_string(path).map_err(|e| LedgerError::StorageIoError {
        path: path.display().to_string(),
        reason: e.to_string(),
    })?;
    Ok(serde_json::from_str(&s)?)
}

fn write_jsonl<T: Serialize>(path: &Path, items: &[T]) -> LedgerResult<()> {
    let file = File::create(path).map_err(|e| LedgerError::StorageIoError {
        path: path.display().to_string(),
        reason: e.to_string(),
    })?;
    let mut writer = BufWriter::new(file);
    for item in items {
        let line = serde_json::to_string(item)?;
        writeln!(writer, "{}", line).map_err(|e| LedgerError::StorageIoError {
            path: path.display().to_string(),
            reason: e.to_string(),
        })?;
    }
    writer.flush().map_err(|e| LedgerError::StorageIoError {
        path: path.display().to_string(),
        reason: e.to_string(),
    })
}

fn read_jsonl<T: for<'de> Deserialize<'de>>(path: &Path) -> LedgerResult<Vec<T>> {
    let file = File::open(path).map_err(|e| LedgerError::StorageIoError {
        path: path.display().to_string(),
        reason: e.to_string(),
    })?;
    let reader = BufReader::new(file);
    let mut out = Vec::new();
    for line in reader.lines() {
        let l = line.map_err(|e| LedgerError::StorageIoError {
            path: path.display().to_string(),
            reason: e.to_string(),
        })?;
        if l.trim().is_empty() {
            continue;
        }
        out.push(serde_json::from_str(&l)?);
    }
    Ok(out)
}

fn chrono_now_iso() -> String {
    "2026-12-23T00:00:00Z".to_string()
}
