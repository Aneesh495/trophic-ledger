use crate::simplex_sampler::IsotopeMixingPosterior;
use serde::{Deserialize, Serialize};
use tl_types::geo::Biome;
use tl_types::provenance::{EvidenceChannel, FeedingMethod, ProvenanceStamp};
use tl_types::taxonomy::TaxonId;
use tl_types::units::TimestampUtc;
use tl_types::{
    sha256_bytes, InteractionKind, InteractionRecord, LicenseKind, SurveyContext, SurveyMethod,
};

/// Hypothesis proposal derived from Bayesian stable-isotope diet mixing posteriors.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IsotopeHypothesisEdge {
    pub hypothesis_id: String,
    pub source_taxon_id: TaxonId,
    pub target_taxon_id: TaxonId,
    pub interaction_kind: InteractionKind,
    pub calibrated_probability: f64,
    pub channel: EvidenceChannel,
    pub rationale: String,
    pub stamp: ProvenanceStamp,
}

/// Provenance-safe output bridging Bayesian stable-isotope diet posteriors into Trophic Ledger
/// without laundering model inferences into empirical `DirectObservation`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IsotopeEvidenceBridgeReport {
    pub hypothesis_edges: Vec<IsotopeHypothesisEdge>,
    pub interaction_records: Vec<InteractionRecord>,
    pub minimum_fraction_threshold: f64,
    pub provenance_note: String,
}

/// Converts posterior prey contributions above `min_fraction` into `IsotopeHypothesisEdge` entries
/// and `ModelHypothesis` interaction records (`is_hypothesis = true`).
pub fn build_isotope_hypothesis_bundle(
    posterior: &IsotopeMixingPosterior,
    biome: Biome,
    source_id: &str,
    min_fraction: f64,
) -> IsotopeEvidenceBridgeReport {
    let mut hypothesis_edges = Vec::new();
    let mut interaction_records = Vec::new();
    let ts = TimestampUtc::parse_flexible("2025-01-01").ok();

    for frac in &posterior.fractions {
        if frac.mean < min_fraction {
            continue;
        }
        let note = format!(
            "Bayesian bulk-isotope mixing (d13C={:.2}, d15N={:.2}) posterior mean={:.3} (95% CrI [{:.3}, {:.3}], Rhat={:.3}); chemically inferred diet fraction, never DirectFeeding observation",
            posterior.observed_d13c,
            posterior.observed_d15n,
            frac.mean,
            frac.q025,
            frac.q975,
            frac.gelman_rubin_rhat
        );
        let rec_seed = format!(
            "ISO|{}|{}|{}|{:.4}",
            source_id,
            posterior.consumer_taxon_id.as_str(),
            frac.prey_taxon_id.as_str(),
            frac.mean
        );
        let record_id = format!("ISO-{}", &sha256_bytes(rec_seed.as_bytes()).as_str()[..16]);

        hypothesis_edges.push(IsotopeHypothesisEdge {
            hypothesis_id: format!(
                "ISO-{}-{}",
                posterior.consumer_taxon_id.as_str().replace(':', "_"),
                frac.prey_taxon_id.as_str().replace(':', "_")
            ),
            source_taxon_id: posterior.consumer_taxon_id.clone(),
            target_taxon_id: frac.prey_taxon_id.clone(),
            interaction_kind: InteractionKind::HypothesizedLink,
            calibrated_probability: frac.mean.clamp(0.01, 0.99),
            channel: EvidenceChannel::ModelHypothesis,
            rationale: note.clone(),
            stamp: ProvenanceStamp {
                record_id: record_id.clone(),
                source_id: source_id.to_string(),
                license: LicenseKind::CcBy,
                channel: EvidenceChannel::ModelHypothesis,
                feeding_method: Some(FeedingMethod::StableIsotope),
                citation: Some(note.clone()),
                doi: None,
                recorded_year: Some(2025),
                weight: frac.mean.clamp(0.01, 0.99),
                is_hypothesis: true,
            },
        });

        interaction_records.push(InteractionRecord {
            record_id,
            source_id: source_id.to_string(),
            license: LicenseKind::CcBy,
            source_taxon_raw: posterior.consumer_taxon_id.as_str().replace("TL:", ""),
            target_taxon_raw: frac.prey_taxon_id.as_str().replace("TL:", ""),
            source_taxon_id: posterior.consumer_taxon_id.clone(),
            target_taxon_id: frac.prey_taxon_id.clone(),
            interaction_kind: InteractionKind::HypothesizedLink,
            channel: EvidenceChannel::ModelHypothesis,
            feeding_method: Some(FeedingMethod::StableIsotope),
            observed_count: 1,
            timestamp: ts.clone(),
            survey: SurveyContext {
                survey_id: format!("iso-mix-{}", source_id),
                survey_fold: format!("{}:{}:2020", source_id, biome.realm()),
                method: SurveyMethod::StableIsotopeSurvey,
                effort_hours: 1.0,
                season: "annual".to_string(),
                biome,
                location: None,
            },
            citation: Some(note),
            doi: None,
            is_hypothesis: true,
        });
    }

    IsotopeEvidenceBridgeReport {
        hypothesis_edges,
        interaction_records,
        minimum_fraction_threshold: min_fraction,
        provenance_note:
            "Stable-isotope posterior edges carry ModelHypothesis provenance only unless paired with physical DirectFeeding evidence."
                .to_string(),
    }
}

/// Filters isotope bridge records to guarantee strict channel isolation before ledger append.
pub fn curate_isotope_ledger_records(records: &[InteractionRecord]) -> Vec<InteractionRecord> {
    records
        .iter()
        .filter(|r| {
            r.is_hypothesis
                && r.channel == EvidenceChannel::ModelHypothesis
                && r.survey.method == SurveyMethod::StableIsotopeSurvey
        })
        .cloned()
        .collect()
}
