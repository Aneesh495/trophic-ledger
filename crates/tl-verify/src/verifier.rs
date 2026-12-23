use crate::acceptance::AcceptanceBundle;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use tl_dynamics::{build_system_from_web, verify_stability_against_oracle, DynamicsParameters};
use tl_graph::{verify_graph_against_oracle, EdgeLayerFilter, FoodWeb};
use tl_ingest::ShardedLedger;
use tl_types::geo::Biome;
use tl_types::hash::{sha256_canonical_json, sha256_file, LedgerManifest};
use tl_types::{IngestionConfig, LedgerError, LedgerResult};

/// Individual verification check outcome emitted in `VerificationReport`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VerificationCheck {
    pub name: String,
    pub passed: bool,
    pub detail: String,
}

/// Complete verification verdict for an acceptance bundle directory.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VerificationReport {
    pub bundle_dir: String,
    pub all_passed: bool,
    pub checks: Vec<VerificationCheck>,
}

/// Independently verifies an acceptance bundle directory:
/// 1. Recomputes SHA-256 hashes of `manifest.json`, `acceptance_bundle.json`, and `ledger/`.
/// 2. Reloads the sharded ledger and checks every shard digest, license, and sensitivity rule.
/// 3. Verifies zero confidence laundering on `edge_bundles.jsonl` and `acceptance_bundle.json`.
/// 4. Cross-checks `corpus_summary.total_interactions` against actual shard interaction records
///    to catch fabricated interactions or tampered summaries even with recomputed hashes.
/// 5. Checks disjoint survey folds across `benchmark_folds["train"]` and `benchmark_folds["test"]`.
/// 6. Independently re-runs graph & stability oracles and checks demonstration receipt digest.
pub fn verify_acceptance_bundle(bundle_dir: &Path) -> LedgerResult<VerificationReport> {
    let mut checks = Vec::new();

    // 1. Verify top-level manifest.json
    let manifest_path = bundle_dir.join("manifest.json");
    let manifest_str = fs::read_to_string(&manifest_path).map_err(|e| LedgerError::StorageIoError {
        path: manifest_path.display().to_string(),
        reason: e.to_string(),
    })?;
    let manifest: LedgerManifest = serde_json::from_str(&manifest_str)?;
    manifest.verify_aggregate()?;
    for entry in &manifest.entries {
        let (actual, bytes) = sha256_file(&bundle_dir.join(&entry.relative_path))?;
        if actual != entry.sha256 || bytes != entry.bytes {
            return Err(LedgerError::VerificationMismatch {
                check: format!("bundle_file:{}", entry.relative_path),
                reason: format!("expected {}, got {}", entry.sha256.as_str(), actual.as_str()),
            });
        }
    }
    checks.push(VerificationCheck {
        name: "bundle_manifest_hashes".to_string(),
        passed: true,
        detail: format!("Verified {} manifest entries", manifest.entries.len()),
    });

    // 2. Parse acceptance_bundle.json and verify canonical digest
    let bundle_path = bundle_dir.join("acceptance_bundle.json");
    let bundle_str = fs::read_to_string(&bundle_path).map_err(|e| LedgerError::StorageIoError {
        path: bundle_path.display().to_string(),
        reason: e.to_string(),
    })?;
    let bundle: AcceptanceBundle = serde_json::from_str(&bundle_str)?;
    let expected_bundle_sha = bundle
        .bundle_sha256
        .as_ref()
        .ok_or_else(|| LedgerError::VerificationMismatch {
            check: "acceptance_bundle.bundle_sha256".into(),
            reason: "missing bundle_sha256".into(),
        })?;
    let mut copy = bundle.clone();
    copy.bundle_sha256 = None;
    let actual_bundle_sha = sha256_canonical_json(&copy)?;
    if &actual_bundle_sha != expected_bundle_sha {
        return Err(LedgerError::VerificationMismatch {
            check: "acceptance_bundle.bundle_sha256".into(),
            reason: format!(
                "canonical bundle digest mismatch: expected {}, actual {}",
                expected_bundle_sha.as_str(),
                actual_bundle_sha.as_str()
            ),
        });
    }

    // 3. Verify embedded ledger (loads shards, enforces licenses, sensitivity, and separation)
    let cfg = IngestionConfig::default();
    let ledger = ShardedLedger::load_verified(&bundle_dir.join("ledger"), &cfg)?;

    // Also verify persisted edge_bundles.jsonl matches raw shard records (rejects fabricated edges or laundering)
    let bundles_path = bundle_dir.join("ledger/edge_bundles.jsonl");
    let bundles_text = fs::read_to_string(&bundles_path).map_err(|e| LedgerError::StorageIoError {
        path: bundles_path.display().to_string(),
        reason: e.to_string(),
    })?;
    let mut disk_bundles = Vec::new();
    for line in bundles_text.lines().filter(|l| !l.trim().is_empty()) {
        let eb: tl_types::EvidenceEdgeBundle = serde_json::from_str(line)?;
        eb.verify_separation()?;
        disk_bundles.push(eb);
    }
    if disk_bundles.len() != ledger.edge_bundles.len() {
        return Err(LedgerError::VerificationMismatch {
            check: "edge_bundles_consistency".into(),
            reason: format!(
                "persisted edge_bundles.jsonl has {} edges, recomputed from shards has {}",
                disk_bundles.len(),
                ledger.edge_bundles.len()
            ),
        });
    }
    for eb in &disk_bundles {
        let recomputed = ledger.edge_bundles.get(&eb.edge_id).ok_or_else(|| {
            LedgerError::VerificationMismatch {
                check: "fabricated_edge_bundle".into(),
                reason: format!("edge '{}' not supported by raw shards", eb.edge_id),
            }
        })?;
        if (eb.feeding_support_score - recomputed.feeding_support_score).abs() > 1e-6
            || eb.feeding_evidence.len() != recomputed.feeding_evidence.len()
        {
            return Err(LedgerError::VerificationMismatch {
                check: "edge_bundle_recomputation".into(),
                reason: format!("edge '{}' disagrees with raw shard evidence", eb.edge_id),
            });
        }
    }

    // Cross-check corpus_summary.json against actual loaded shard counts
    let sum_path = bundle_dir.join("ledger/corpus_summary.json");
    let sum_text = fs::read_to_string(&sum_path).map_err(|e| LedgerError::StorageIoError {
        path: sum_path.display().to_string(),
        reason: e.to_string(),
    })?;
    let disk_summary: tl_ingest::CorpusSummary = serde_json::from_str(&sum_text)?;
    if disk_summary.total_interactions != ledger.interactions.len()
        || bundle.corpus_summary.total_interactions != ledger.interactions.len()
    {
        return Err(LedgerError::VerificationMismatch {
            check: "corpus_summary_count".into(),
            reason: format!(
                "summary claims {} interactions, shards contain {}",
                disk_summary.total_interactions,
                ledger.interactions.len()
            ),
        });
    }

    checks.push(VerificationCheck {
        name: "ledger_provenance_and_sensitivity".to_string(),
        passed: true,
        detail: format!(
            "Verified {} interactions, {} edge bundles, zero restricted licenses or sensitive point leaks",
            ledger.interactions.len(),
            ledger.edge_bundles.len()
        ),
    });

    // 4. Verify disjoint survey folds in benchmark_folds
    let train_folds: BTreeSet<&str> = bundle
        .benchmark_folds
        .get("train")
        .map(|v| v.iter().map(|s| s.as_str()).collect())
        .unwrap_or_default();
    let test_folds: BTreeSet<&str> = bundle
        .benchmark_folds
        .get("test")
        .map(|v| v.iter().map(|s| s.as_str()).collect())
        .unwrap_or_default();
    if let Some(dup) = train_folds.intersection(&test_folds).next() {
        return Err(LedgerError::DuplicateFoldDetected {
            fold_a: (*dup).to_string(),
            fold_b: (*dup).to_string(),
            reason: "duplicate survey fold across train and test".into(),
        });
    }
    if bundle.benchmark_report.seeds.len() < 3 {
        return Err(LedgerError::VerificationMismatch {
            check: "benchmark.seeds".into(),
            reason: "fewer than 3 decisive seeds recorded".into(),
        });
    }
    checks.push(VerificationCheck {
        name: "ml_folds_and_seeds".to_string(),
        passed: true,
        detail: format!(
            "Verified {} seeds and disjoint train/test survey folds",
            bundle.benchmark_report.seeds.len()
        ),
    });

    // 5. Recompute graph & stability oracles independently
    let web = FoodWeb::from_ledger(
        &ledger,
        "verify-web",
        Some(Biome::TerrestrialForest),
        None,
        EdgeLayerFilter::DirectFeedingOnly,
    )?;
    let active_web = if web.species_count() >= 3 && web.link_count() >= 2 {
        web
    } else {
        FoodWeb::from_ledger(&ledger, "verify-full", None, None, EdgeLayerFilter::DirectFeedingOnly)?
    };
    let go = verify_graph_against_oracle(&active_web, 1e-6)?;
    let sys = build_system_from_web(&active_web, DynamicsParameters::default())?;
    let so = verify_stability_against_oracle(&sys, 0.25)?;
    checks.push(VerificationCheck {
        name: "independent_graph_and_stability_oracles".to_string(),
        passed: go.passed && so.passed,
        detail: format!(
            "Graph TL diff {:.2e}, Stability trace err {:.2e}",
            go.max_tl_abs_diff, so.trace_identity_error
        ),
    });

    // 6. Verify demonstration receipt canonical digest
    let mut demo_copy = bundle.demonstration_receipt.clone();
    let expected_demo_sha =
        demo_copy
            .receipt_sha256
            .take()
            .ok_or_else(|| LedgerError::VerificationMismatch {
                check: "demonstration_receipt.sha256".into(),
                reason: "missing receipt digest".into(),
            })?;
    let actual_demo_sha = sha256_canonical_json(&demo_copy)?;
    if actual_demo_sha != expected_demo_sha {
        return Err(LedgerError::VerificationMismatch {
            check: "demonstration_receipt.sha256".into(),
            reason: "demonstration receipt digest mismatch".into(),
        });
    }
    checks.push(VerificationCheck {
        name: "demonstration_receipt_integrity".to_string(),
        passed: true,
        detail: format!("Verified receipt for {}", bundle.demonstration_receipt.edge_id),
    });

    let all_passed = checks.iter().all(|c| c.passed);
    Ok(VerificationReport {
        bundle_dir: bundle_dir.display().to_string(),
        all_passed,
        checks,
    })
}
