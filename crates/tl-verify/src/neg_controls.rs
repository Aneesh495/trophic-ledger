use crate::acceptance::{write_bundle_manifest_and_sums, AcceptanceBundle};
use crate::verifier::verify_acceptance_bundle;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use tl_types::hash::{sha256_canonical_json, sha256_file, LedgerManifest};
use tl_types::{
    ErrorCode, EvidenceEdgeBundle, LedgerError, LedgerResult, LicenseKind, SourceMetadata,
    SurveyObservation,
};

/// Result of running one semantic negative control (mutates evidence AND recomputes ordinary hashes).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NegativeControlCase {
    pub control_id: String,
    pub description: String,
    pub expected_error_code: ErrorCode,
    pub observed_error_code: Option<ErrorCode>,
    pub rejected_as_expected: bool,
    pub detail: String,
}

/// Summary report across all semantic negative controls (Gate G05).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NegativeControlSuiteReport {
    pub total_controls: usize,
    pub rejected_controls: usize,
    pub all_rejected: bool,
    pub cases: Vec<NegativeControlCase>,
}

/// Runs 5 semantic negative controls against isolated copies of a valid acceptance bundle,
/// recomputing all ordinary file and manifest SHA-256 hashes after each semantic mutation
/// to prove the verifier rejects tampered evidence rather than relying only on checksums.
pub fn run_semantic_negative_controls(
    valid_bundle_dir: &Path,
) -> LedgerResult<NegativeControlSuiteReport> {
    let scratch_root = std::env::temp_dir().join("tl_neg_controls_scratch");
    if scratch_root.exists() {
        let _ = fs::remove_dir_all(&scratch_root);
    }
    fs::create_dir_all(&scratch_root).map_err(|e| LedgerError::StorageIoError {
        path: scratch_root.display().to_string(),
        reason: e.to_string(),
    })?;

    let mut cases = Vec::new();

    // NC01: Confidence laundering (inflate feeding_support_score from citation/co-occurrence without direct feeding)
    cases.push(exec_control(
        valid_bundle_dir,
        &scratch_root.join("nc01"),
        "NC01_ConfidenceLaundering",
        "Promote non-feeding co-occurrence/citation link into feeding_support_score and recompute hashes",
        ErrorCode::ConfidenceLaundering,
        |dir| {
            let p = dir.join("ledger/edge_bundles.jsonl");
            let text = fs::read_to_string(&p).unwrap();
            let mut out_lines = Vec::new();
            let mut mutated = false;
            for line in text.lines().filter(|l| !l.trim().is_empty()) {
                let mut eb: EvidenceEdgeBundle = serde_json::from_str(line)?;
                if !mutated && eb.feeding_evidence.is_empty() {
                    eb.feeding_support_score = 0.88;
                    mutated = true;
                } else if !mutated {
                    eb.feeding_support_score = 0.9999;
                    mutated = true;
                }
                out_lines.push(serde_json::to_string(&eb)?);
            }
            fs::write(&p, out_lines.join("\n") + "\n").unwrap();
            rehash_ledger_and_bundle(dir)
        },
    )?);

    // NC02: Duplicated survey fold across train and test ML splits
    cases.push(exec_control(
        valid_bundle_dir,
        &scratch_root.join("nc02"),
        "NC02_DuplicateSurveyFold",
        "Leak test survey fold into training folds inside acceptance_bundle.json and recompute hashes",
        ErrorCode::DuplicateFoldDetected,
        |dir| {
            let bp = dir.join("acceptance_bundle.json");
            let mut b: AcceptanceBundle = serde_json::from_str(&fs::read_to_string(&bp).unwrap())?;
            let test_fold = b
                .benchmark_folds
                .get("test")
                .and_then(|v| v.first().cloned())
                .unwrap_or_else(|| "synth:leak".to_string());
            b.benchmark_folds
                .entry("train".to_string())
                .or_default()
                .push(test_fold.clone());
            b.benchmark_folds
                .entry("test".to_string())
                .or_default()
                .push(test_fold);
            b.bundle_sha256 = None;
            b.bundle_sha256 = Some(sha256_canonical_json(&b)?);
            fs::write(&bp, serde_json::to_vec_pretty(&b)?).unwrap();
            rehash_ledger_and_bundle(dir)
        },
    )?);

    // NC03: Sensitive species point disclosure (inject raw coordinates on a sensitive taxon)
    cases.push(exec_control(
        valid_bundle_dir,
        &scratch_root.join("nc03"),
        "NC03_SensitivePointDisclosure",
        "Expose raw lat/lon coordinates for a sensitive taxon and recompute shard/manifest hashes",
        ErrorCode::SensitiveCoordinateDisclosure,
        |dir| {
            let p = dir.join("ledger/shards/observations_0000.jsonl");
            let text = fs::read_to_string(&p).unwrap();
            let mut lines = Vec::new();
            let mut leaked = false;
            for line in text.lines().filter(|l| !l.trim().is_empty()) {
                let mut obs: SurveyObservation = serde_json::from_str(line)?;
                if !leaked && obs.survey.location.is_some() {
                    obs.taxon_id = tl_types::TaxonId("TL:Canis_lupus".to_string());
                    if let Some(loc) = &mut obs.survey.location {
                        loc.raw_lat_redacted = Some(44.6123);
                        loc.raw_lon_redacted = Some(-110.5123);
                    }
                    leaked = true;
                }
                lines.push(serde_json::to_string(&obs)?);
            }
            fs::write(&p, lines.join("\n") + "\n").unwrap();
            rehash_ledger_and_bundle(dir)
        },
    )?);

    // NC04: Fabricated interaction injected into edge_bundles.jsonl with recomputed hashes
    cases.push(exec_control(
        valid_bundle_dir,
        &scratch_root.join("nc04"),
        "NC04_FabricatedInteraction",
        "Inject fabricated predator-prey bundle not present in raw shards and recompute hashes",
        ErrorCode::VerificationMismatch,
        |dir| {
            let p = dir.join("ledger/edge_bundles.jsonl");
            let mut text = fs::read_to_string(&p).unwrap();
            let fake = EvidenceEdgeBundle::new(
                "TL:Fabricated_predator->TL:Fabricated_prey".into(),
                "TL:Fabricated_predator".into(),
                "TL:Fabricated_prey".into(),
            );
            text.push_str(&serde_json::to_string(&fake)?);
            text.push('\n');
            fs::write(&p, text).unwrap();
            rehash_ledger_and_bundle(dir)
        },
    )?);

    // NC05: Restricted license bypass with recomputed hashes
    cases.push(exec_control(
        valid_bundle_dir,
        &scratch_root.join("nc05"),
        "NC05_RestrictedLicenseBypass",
        "Insert a Restricted license dataset into sources.json and recompute hashes",
        ErrorCode::LicenseRejected,
        |dir| {
            let p = dir.join("ledger/sources.json");
            let mut map: BTreeMap<String, SourceMetadata> =
                serde_json::from_str(&fs::read_to_string(&p).unwrap())?;
            map.insert(
                "restricted:proprietary-survey".to_string(),
                SourceMetadata {
                    source_id: "restricted:proprietary-survey".to_string(),
                    dataset_name: "Proprietary Survey".to_string(),
                    source_url: "https://example.com/private".to_string(),
                    doi: None,
                    license: LicenseKind::Restricted,
                    retrieved_utc: "2026-12-23T00:00:00Z".to_string(),
                    source_revision: "1".to_string(),
                    payload_sha256: None,
                },
            );
            fs::write(&p, serde_json::to_vec_pretty(&map)?).unwrap();
            rehash_ledger_and_bundle(dir)
        },
    )?);

    let _ = fs::remove_dir_all(&scratch_root);

    let rejected_controls = cases.iter().filter(|c| c.rejected_as_expected).count();
    let total_controls = cases.len();
    Ok(NegativeControlSuiteReport {
        total_controls,
        rejected_controls,
        all_rejected: rejected_controls == total_controls,
        cases,
    })
}

fn exec_control<F>(
    src: &Path,
    dst: &Path,
    id: &str,
    desc: &str,
    expected: ErrorCode,
    mutate: F,
) -> LedgerResult<NegativeControlCase>
where
    F: FnOnce(&Path) -> LedgerResult<()>,
{
    copy_dir_recursive(src, dst)?;
    mutate(dst)?;
    match verify_acceptance_bundle(dst) {
        Ok(_) => Ok(NegativeControlCase {
            control_id: id.to_string(),
            description: desc.to_string(),
            expected_error_code: expected,
            observed_error_code: None,
            rejected_as_expected: false,
            detail: "ERROR: verifier unexpectedly accepted tampered bundle!".to_string(),
        }),
        Err(err) => {
            let code = err.code();
            let ok = code == expected;
            Ok(NegativeControlCase {
                control_id: id.to_string(),
                description: desc.to_string(),
                expected_error_code: expected,
                observed_error_code: Some(code),
                rejected_as_expected: ok,
                detail: err.to_string(),
            })
        }
    }
}

fn rehash_ledger_and_bundle(bundle_dir: &Path) -> LedgerResult<()> {
    let ledger_dir = bundle_dir.join("ledger");
    let lm_path = ledger_dir.join("manifest.json");
    let mut lm: LedgerManifest = serde_json::from_str(&fs::read_to_string(&lm_path).unwrap())?;
    for entry in &mut lm.entries {
        let (d, b) = sha256_file(&ledger_dir.join(&entry.relative_path))?;
        entry.sha256 = d;
        entry.bytes = b;
    }
    let rebuilt = LedgerManifest::build(lm.created_utc, lm.source_revision, lm.entries)?;
    fs::write(&lm_path, serde_json::to_vec_pretty(&rebuilt)?).unwrap();
    write_bundle_manifest_and_sums(bundle_dir, &rebuilt.source_revision)?;
    Ok(())
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> LedgerResult<()> {
    fs::create_dir_all(dst).map_err(|e| LedgerError::StorageIoError {
        path: dst.display().to_string(),
        reason: e.to_string(),
    })?;
    for entry in fs::read_dir(src).map_err(|e| LedgerError::StorageIoError {
        path: src.display().to_string(),
        reason: e.to_string(),
    })? {
        let e = entry.map_err(|err| LedgerError::StorageIoError {
            path: src.display().to_string(),
            reason: err.to_string(),
        })?;
        let target = PathBuf::from(dst).join(e.file_name());
        if e.path().is_dir() {
            copy_dir_recursive(&e.path(), &target)?;
        } else {
            fs::copy(e.path(), &target).map_err(|err| LedgerError::StorageIoError {
                path: target.display().to_string(),
                reason: err.to_string(),
            })?;
        }
    }
    Ok(())
}
