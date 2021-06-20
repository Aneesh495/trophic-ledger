use crate::error::{LedgerError, LedgerResult};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;

/// Hex-encoded lowercase SHA-256 digest wrapper.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct ContentDigest(pub String);

impl ContentDigest {
    /// Returns the raw 64-character hex digest string.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Computes SHA-256 over an arbitrary byte slice.
pub fn sha256_bytes(bytes: &[u8]) -> ContentDigest {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    ContentDigest(hex::encode(hasher.finalize()))
}

/// Computes SHA-256 over a file by streaming in 64 KiB chunks.
pub fn sha256_file(path: &Path) -> LedgerResult<(ContentDigest, u64)> {
    let file = File::open(path).map_err(|e| LedgerError::StorageIoError {
        path: path.display().to_string(),
        reason: e.to_string(),
    })?;
    let mut reader = BufReader::new(file);
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 65536];
    let mut total: u64 = 0;
    loop {
        let n = reader.read(&mut buf).map_err(|e| LedgerError::StorageIoError {
            path: path.display().to_string(),
            reason: e.to_string(),
        })?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        total += n as u64;
    }
    Ok((ContentDigest(hex::encode(hasher.finalize())), total))
}

/// Canonicalizes a JSON value by recursively sorting object keys before hashing.
pub fn canonicalize_json(value: &serde_json::Value) -> serde_json::Value {
    match value {
        serde_json::Value::Object(map) => {
            let mut sorted = BTreeMap::new();
            for (k, v) in map {
                sorted.insert(k.clone(), canonicalize_json(v));
            }
            let mut out = serde_json::Map::new();
            for (k, v) in sorted {
                out.insert(k, v);
            }
            serde_json::Value::Object(out)
        }
        serde_json::Value::Array(items) => {
            serde_json::Value::Array(items.iter().map(canonicalize_json).collect())
        }
        other => other.clone(),
    }
}

/// Computes deterministic SHA-256 over any serializable payload via canonical JSON ordering.
pub fn sha256_canonical_json<T: Serialize>(value: &T) -> LedgerResult<ContentDigest> {
    // Round-trip through JSON bytes so serde_json::Number representation matches disk reload identically.
    let raw = serde_json::to_vec(value)?;
    let val: serde_json::Value = serde_json::from_slice(&raw)?;
    let canon = canonicalize_json(&val);
    let encoded = serde_json::to_vec(&canon)?;
    Ok(sha256_bytes(&encoded))
}

/// Single tracked file entry in an auditable ledger or evidence manifest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManifestEntry {
    pub relative_path: String,
    pub sha256: ContentDigest,
    pub bytes: u64,
    pub role: String,
}

/// Manifest linking artifacts, datasets, source revision, and overall bundle digest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LedgerManifest {
    pub schema_version: String,
    pub created_utc: String,
    pub source_revision: String,
    pub entries: Vec<ManifestEntry>,
    pub aggregate_sha256: ContentDigest,
}

impl LedgerManifest {
    /// Builds a manifest and computes its aggregate digest from sorted entries.
    pub fn build(created_utc: String, source_revision: String, mut entries: Vec<ManifestEntry>) -> LedgerResult<Self> {
        entries.sort_by(|a, b| a.relative_path.cmp(&b.relative_path));
        let aggregate_sha256 = sha256_canonical_json(&entries)?;
        Ok(Self {
            schema_version: "trophic-ledger-manifest/v1".to_string(),
            created_utc,
            source_revision,
            entries,
            aggregate_sha256,
        })
    }

    /// Verifies that the aggregate digest matches the sorted entry list.
    pub fn verify_aggregate(&self) -> LedgerResult<()> {
        let mut sorted = self.entries.clone();
        sorted.sort_by(|a, b| a.relative_path.cmp(&b.relative_path));
        let recomputed = sha256_canonical_json(&sorted)?;
        if recomputed != self.aggregate_sha256 {
            return Err(LedgerError::VerificationMismatch {
                check: "manifest.aggregate_sha256".into(),
                reason: format!(
                    "expected {}, recomputed {}",
                    self.aggregate_sha256.as_str(),
                    recomputed.as_str()
                ),
            });
        }
        Ok(())
    }
}
