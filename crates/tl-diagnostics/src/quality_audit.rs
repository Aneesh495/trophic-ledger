use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use tl_types::geo::SensitivityTier;
use tl_types::provenance::EvidenceChannel;
use tl_types::InteractionRecord;

/// Multi-axis completeness and governance compliance scorecard for a Trophic Ledger snapshot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LedgerCompletenessAudit {
    pub total_records: usize,
    pub distinct_taxa: usize,
    pub distinct_sources: usize,
    pub direct_feeding_share: f64,
    pub timestamp_completeness: f64,
    pub coordinate_completeness: f64,
    pub classified_biome_share: f64,
    pub sensitive_records_properly_generalized: bool,
    pub channel_counts: BTreeMap<String, usize>,
    pub missing_biome_realms: Vec<String>,
}

/// Evaluates metadata coverage, temporal timestamps, spatial classification completeness,
/// and sensitive-species coordinate redaction compliance across a record slice.
pub fn audit_ledger_completeness(records: &[InteractionRecord]) -> LedgerCompletenessAudit {
    let n = records.len();
    let mut taxa = BTreeSet::new();
    let mut sources = BTreeSet::new();
    let mut channels = BTreeMap::new();
    let mut with_ts = 0usize;
    let mut with_loc = 0usize;
    let mut classified_biome = 0usize;
    let mut direct = 0usize;
    let mut sensitive_ok = true;
    let mut realms_present = BTreeSet::new();

    for r in records {
        taxa.insert(r.source_taxon_id.as_str().to_string());
        taxa.insert(r.target_taxon_id.as_str().to_string());
        sources.insert(r.source_id.clone());
        *channels.entry(format!("{:?}", r.channel)).or_insert(0) += 1;
        if r.channel == EvidenceChannel::DirectFeeding {
            direct += 1;
        }
        if r.timestamp.is_some() {
            with_ts += 1;
        }
        if let Some(loc) = &r.survey.location {
            with_loc += 1;
            if matches!(
                loc.sensitivity_tier,
                SensitivityTier::Sensitive | SensitivityTier::CriticallyProtected
            ) && (loc.resolution_deg + 1e-9 < loc.sensitivity_tier.min_grid_deg()
                || loc.raw_lat_redacted.is_some()
                || loc.raw_lon_redacted.is_some())
            {
                sensitive_ok = false;
            }
        }
        if r.survey.biome.realm() != "unknown" {
            classified_biome += 1;
            realms_present.insert(r.survey.biome.realm().to_string());
        }
    }

    let missing_realms = ["terrestrial", "freshwater", "marine"]
        .iter()
        .filter(|&&r| !realms_present.contains(r))
        .map(|s| s.to_string())
        .collect();

    let denom = n.max(1) as f64;
    LedgerCompletenessAudit {
        total_records: n,
        distinct_taxa: taxa.len(),
        distinct_sources: sources.len(),
        direct_feeding_share: direct as f64 / denom,
        timestamp_completeness: with_ts as f64 / denom,
        coordinate_completeness: with_loc as f64 / denom,
        classified_biome_share: classified_biome as f64 / denom,
        sensitive_records_properly_generalized: sensitive_ok,
        channel_counts: channels,
        missing_biome_realms: missing_realms,
    }
}
