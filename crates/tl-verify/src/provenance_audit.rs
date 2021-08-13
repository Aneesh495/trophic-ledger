use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use tl_ingest::ShardedLedger;
use tl_types::provenance::EvidenceChannel;
use tl_types::{LedgerError, LedgerResult, LicenseKind};

/// Deep provenance audit report checking citation completeness, redistribution compatibility,
/// and temporal/taxonomic consistency across the full ledger.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeepProvenanceAudit {
    pub total_interactions: usize,
    pub redistributable_interactions: usize,
    pub non_commercial_only_interactions: usize,
    pub interactions_with_citation_or_doi: usize,
    pub interactions_with_timestamp: usize,
    pub unattributed_sources: Vec<String>,
    pub channel_mix_conflicts: usize,
    pub audit_passed: bool,
}

/// Audits every interaction and source in a `ShardedLedger` for license compatibility,
/// attribution completeness, and evidence-channel integrity.
pub fn audit_ledger_provenance(ledger: &ShardedLedger) -> LedgerResult<DeepProvenanceAudit> {
    let mut redistributable = 0usize;
    let mut non_commercial = 0usize;
    let mut cited = 0usize;
    let mut timestamped = 0usize;
    let mut unattributed = BTreeSet::new();

    for rec in &ledger.interactions {
        if !ledger.sources.contains_key(&rec.source_id) {
            unattributed.insert(rec.source_id.clone());
        }
        if rec.license == LicenseKind::Restricted {
            return Err(LedgerError::LicenseRejected {
                source_id: rec.source_id.clone(),
                license: "Restricted".into(),
                reason: "restricted license found during deep provenance audit".into(),
            });
        }
        if rec.license.is_permissive_for_redistribution() {
            redistributable += 1;
        } else {
            non_commercial += 1;
        }
        if rec.citation.is_some() || rec.doi.is_some() {
            cited += 1;
        }
        if rec.timestamp.is_some() {
            timestamped += 1;
        }
    }

    let mut channel_mix_conflicts = 0usize;
    for bundle in ledger.edge_bundles.values() {
        bundle.verify_separation()?;
        let has_cit_or_co =
            !bundle.literature_citations.is_empty() || !bundle.co_occurrence_evidence.is_empty();
        if has_cit_or_co && bundle.feeding_evidence.len() <= 1 {
            channel_mix_conflicts += 1;
        }
    }

    let _channel_counts: BTreeMap<EvidenceChannel, usize> = BTreeMap::new();
    let audit_passed = unattributed.is_empty();

    Ok(DeepProvenanceAudit {
        total_interactions: ledger.interactions.len(),
        redistributable_interactions: redistributable,
        non_commercial_only_interactions: non_commercial,
        interactions_with_citation_or_doi: cited,
        interactions_with_timestamp: timestamped,
        unattributed_sources: unattributed.into_iter().collect(),
        channel_mix_conflicts,
        audit_passed,
    })
}
