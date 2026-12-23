use crate::error::{LedgerError, LedgerResult};
use crate::hash::ContentDigest;
use serde::{Deserialize, Serialize};

/// Posted dataset license classification enforced at ingestion and export boundaries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LicenseKind {
    Cc0,
    CcBy,
    CcBySa,
    CcByNc,
    OpenGovernment,
    CustomPermissive,
    Restricted,
    Unknown,
}

impl LicenseKind {
    /// Parses common SPDX / GBIF / Zenodo / GloBI license strings.
    pub fn parse(raw: &str) -> Self {
        let lower = raw.trim().to_ascii_lowercase();
        if lower.contains("cc0") || lower.contains("public domain") || lower == "pd" {
            Self::Cc0
        } else if lower.contains("cc-by-nc") || lower.contains("cc_by_nc") || lower.contains("by-nc") {
            Self::CcByNc
        } else if lower.contains("cc-by-sa") || lower.contains("cc_by_sa") || lower.contains("by-sa") {
            Self::CcBySa
        } else if lower.contains("cc-by") || lower.contains("cc_by") || lower.contains("creative commons attribution") {
            Self::CcBy
        } else if lower.contains("ogl") || lower.contains("government") || lower.contains("us-pd") {
            Self::OpenGovernment
        } else if lower.contains("mit") || lower.contains("odc-by") || lower.contains("permissive") {
            Self::CustomPermissive
        } else if lower.contains("restricted") || lower.contains("proprietary") || lower.contains("all rights reserved") {
            Self::Restricted
        } else {
            Self::Unknown
        }
    }

    /// True if data can be ingested into a local research ledger.
    pub fn is_ingestable(self) -> bool {
        !matches!(self, Self::Restricted)
    }

    /// True if records can be redistributed in open acceptance bundles.
    pub fn is_permissive_for_redistribution(self) -> bool {
        matches!(
            self,
            Self::Cc0 | Self::CcBy | Self::CcBySa | Self::OpenGovernment | Self::CustomPermissive
        )
    }
}

/// Strictly disjoint evidence channels in the Trophic Ledger network.
///
/// Co-occurrence and literature citations must never be promoted into
/// direct feeding support without an explicit feeding observation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceChannel {
    DirectFeeding,
    CoOccurrence,
    LiteratureCitation,
    ModelHypothesis,
}

/// Method used to establish a direct feeding interaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FeedingMethod {
    GutContent,
    DirectObservation,
    StableIsotope,
    DnaMetabarcoding,
    ControlledExperiment,
    ScatOrPellet,
    UnspecifiedField,
}

/// Source dataset provenance record attached to ingested records.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceMetadata {
    pub source_id: String,
    pub dataset_name: String,
    pub source_url: String,
    pub doi: Option<String>,
    pub license: LicenseKind,
    pub retrieved_utc: String,
    pub source_revision: String,
    pub payload_sha256: Option<ContentDigest>,
}

/// Provenance stamp on an individual observation or edge assertion.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProvenanceStamp {
    pub record_id: String,
    pub source_id: String,
    pub license: LicenseKind,
    pub channel: EvidenceChannel,
    pub feeding_method: Option<FeedingMethod>,
    pub citation: Option<String>,
    pub doi: Option<String>,
    pub recorded_year: Option<i32>,
    pub weight: f64,
    pub is_hypothesis: bool,
}

/// Per-edge container enforcing strict channel separation across feeding,
/// co-occurrence, literature citation, and model hypotheses.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EvidenceEdgeBundle {
    pub edge_id: String,
    pub source_taxon_id: String,
    pub target_taxon_id: String,
    pub feeding_evidence: Vec<ProvenanceStamp>,
    pub co_occurrence_evidence: Vec<ProvenanceStamp>,
    pub literature_citations: Vec<ProvenanceStamp>,
    pub model_hypotheses: Vec<ProvenanceStamp>,
    pub feeding_support_score: f64,
    pub co_occurrence_score: f64,
    pub citation_score: f64,
    pub hypothesis_probability: Option<f64>,
}

impl EvidenceEdgeBundle {
    /// Creates an empty, channel-separated bundle for a directed taxon pair.
    pub fn new(edge_id: String, source_taxon_id: String, target_taxon_id: String) -> Self {
        Self {
            edge_id,
            source_taxon_id,
            target_taxon_id,
            feeding_evidence: Vec::new(),
            co_occurrence_evidence: Vec::new(),
            literature_citations: Vec::new(),
            model_hypotheses: Vec::new(),
            feeding_support_score: 0.0,
            co_occurrence_score: 0.0,
            citation_score: 0.0,
            hypothesis_probability: None,
        }
    }

    /// Appends a provenance stamp strictly to its matching channel bucket and updates only that channel's score.
    pub fn push_stamp(&mut self, stamp: ProvenanceStamp) -> LedgerResult<()> {
        if !stamp.weight.is_finite() || stamp.weight < 0.0 {
            return Err(LedgerError::InvalidConfigValue {
                field: "stamp.weight".into(),
                reason: "evidence weight must be finite and non-negative".into(),
            });
        }
        match stamp.channel {
            EvidenceChannel::DirectFeeding => {
                if stamp.is_hypothesis {
                    return Err(LedgerError::ConfidenceLaundering {
                        edge_id: self.edge_id.clone(),
                        reason: "hypothesis record cannot enter direct_feeding channel".into(),
                    });
                }
                self.feeding_evidence.push(stamp);
                self.feeding_support_score = bounded_saturation(
                    self.feeding_evidence.iter().map(|s| s.weight).sum(),
                );
            }
            EvidenceChannel::CoOccurrence => {
                self.co_occurrence_evidence.push(stamp);
                self.co_occurrence_score = bounded_saturation(
                    self.co_occurrence_evidence.iter().map(|s| s.weight).sum(),
                );
            }
            EvidenceChannel::LiteratureCitation => {
                self.literature_citations.push(stamp);
                self.citation_score = bounded_saturation(
                    self.literature_citations.iter().map(|s| s.weight).sum(),
                );
            }
            EvidenceChannel::ModelHypothesis => {
                self.model_hypotheses.push(stamp);
            }
        }
        Ok(())
    }

    /// Verifies that no channel contains misclassified stamps and that
    /// `feeding_support_score` is zero whenever `feeding_evidence` is empty.
    pub fn verify_separation(&self) -> LedgerResult<()> {
        for s in &self.feeding_evidence {
            if s.channel != EvidenceChannel::DirectFeeding || s.is_hypothesis {
                return Err(LedgerError::ConfidenceLaundering {
                    edge_id: self.edge_id.clone(),
                    reason: "non-feeding or hypothesis stamp found in feeding_evidence".into(),
                });
            }
        }
        for s in &self.co_occurrence_evidence {
            if s.channel != EvidenceChannel::CoOccurrence {
                return Err(LedgerError::ConfidenceLaundering {
                    edge_id: self.edge_id.clone(),
                    reason: "mismatched channel in co_occurrence_evidence".into(),
                });
            }
        }
        for s in &self.literature_citations {
            if s.channel != EvidenceChannel::LiteratureCitation {
                return Err(LedgerError::ConfidenceLaundering {
                    edge_id: self.edge_id.clone(),
                    reason: "mismatched channel in literature_citations".into(),
                });
            }
        }
        for s in &self.model_hypotheses {
            if s.channel != EvidenceChannel::ModelHypothesis {
                return Err(LedgerError::ConfidenceLaundering {
                    edge_id: self.edge_id.clone(),
                    reason: "mismatched channel in model_hypotheses".into(),
                });
            }
        }
        if self.feeding_evidence.is_empty() && self.feeding_support_score > 0.0 {
            return Err(LedgerError::ConfidenceLaundering {
                edge_id: self.edge_id.clone(),
                reason: "feeding_support_score > 0 despite zero direct feeding evidence".into(),
            });
        }
        let expected_feeding = bounded_saturation(
            self.feeding_evidence.iter().map(|s| s.weight).sum(),
        );
        if (self.feeding_support_score - expected_feeding).abs() > 1e-6 {
            return Err(LedgerError::ConfidenceLaundering {
                edge_id: self.edge_id.clone(),
                reason: format!(
                    "feeding_support_score ({}) diverges from direct feeding evidence ({})",
                    self.feeding_support_score, expected_feeding
                ),
            });
        }
        Ok(())
    }
}

fn bounded_saturation(total_weight: f64) -> f64 {
    if total_weight <= 0.0 {
        0.0
    } else {
        1.0 - (-total_weight / 3.0).exp()
    }
}
