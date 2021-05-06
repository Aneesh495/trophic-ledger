use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use tl_types::{IngestionConfig, LedgerError, LedgerResult, LicenseKind, SourceMetadata};

/// Outcome of auditing a source dataset against the configured license allowlist.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LicenseAudit {
    pub source_id: String,
    pub license: LicenseKind,
    pub accepted: bool,
    pub redistributable: bool,
    pub reason: String,
}

/// Maps well-known GloBI source namespaces and citation strings to posted licenses.
pub fn infer_globi_source_license(source_namespace: &str, citation: Option<&str>) -> LicenseKind {
    if let Some(cit) = citation {
        let parsed = LicenseKind::parse(cit);
        if parsed != LicenseKind::Unknown {
            return parsed;
        }
    }
    let ns = source_namespace.to_ascii_lowercase();
    if ns.contains("inaturalist")
        || ns.contains("millerse")
        || ns.contains("globalbioticinteractions")
        || ns.contains("gomexsi")
        || ns.contains("bipartite")
        || ns.contains("mangal")
        || ns.contains("web-of-life")
        || ns.contains("smithsonian")
        || ns.contains("usgs")
    {
        LicenseKind::CcBy
    } else if ns.contains("gbif") || ns.contains("eol") || ns.contains("obis") {
        LicenseKind::Cc0
    } else if ns.contains("proprietary") || ns.contains("restricted") {
        LicenseKind::Restricted
    } else {
        // GloBI open index sources without explicit restriction default to CC-BY attribution metadata
        LicenseKind::CcBy
    }
}

/// Enforces the configured license policy on an ingested source before persisting records.
pub fn validate_source_license(
    source: &SourceMetadata,
    cfg: &IngestionConfig,
) -> LedgerResult<LicenseAudit> {
    if !source.license.is_ingestable() || !cfg.allowed_licenses.contains(&source.license) {
        return Err(LedgerError::LicenseRejected {
            source_id: source.source_id.clone(),
            license: format!("{:?}", source.license),
            reason: "source license is not permitted by IngestionConfig.allowed_licenses".into(),
        });
    }
    Ok(LicenseAudit {
        source_id: source.source_id.clone(),
        license: source.license,
        accepted: true,
        redistributable: source.license.is_permissive_for_redistribution(),
        reason: "accepted".into(),
    })
}

/// Summarizes counts across licenses for G01 provenance reporting.
pub fn summarize_licenses(
    sources: &BTreeMap<String, SourceMetadata>,
) -> BTreeMap<String, usize> {
    let mut counts = BTreeMap::new();
    for s in sources.values() {
        let key = format!("{:?}", s.license);
        *counts.entry(key).or_insert(0) += 1;
    }
    counts
}
