use crate::geo::{Biome, GeneralizedLocation};
use crate::provenance::{EvidenceChannel, FeedingMethod, LicenseKind};
use crate::taxonomy::TaxonId;
use crate::units::TimestampUtc;
use serde::{Deserialize, Serialize};

/// Standardized biotic interaction categories aligned with OBO/GloBI relations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InteractionKind {
    PreysOn,
    Eats,
    ParasiteOf,
    Pollinates,
    Decomposes,
    CompetesWith,
    CoOccursWith,
    CitesAssociation,
    HypothesizedLink,
}

impl InteractionKind {
    /// Parses GloBI / OBO interaction relation names into canonical enum variants.
    pub fn parse_globi(raw: &str) -> Self {
        let lower = raw.trim().to_ascii_lowercase();
        match lower.as_str() {
            "preyson" | "preyedonby" | "kills" | "hunts" => Self::PreysOn,
            "eats" | "feedsOn" | "feedson" | "hasHost" | "grazes" | "consumes" => Self::Eats,
            "parasiteof" | "endoparasiteof" | "ectoparasiteof" | "pathogenof" | "infects" => {
                Self::ParasiteOf
            }
            "pollinates" | "visitsflowersof" => Self::Pollinates,
            "decomposes" | "saprobeof" => Self::Decomposes,
            "competeswith" => Self::CompetesWith,
            "cooccurswith" | "co_occurs_with" => Self::CoOccursWith,
            "interactswith" | "ecologicallyrelatedto" | "cites" => Self::CitesAssociation,
            _ => Self::CitesAssociation,
        }
    }

    /// Maps an interaction kind + basis of record strictly to its evidence channel.
    pub fn default_channel(self, basis_of_record: Option<&str>) -> EvidenceChannel {
        if let Some(basis) = basis_of_record {
            let b = basis.to_ascii_lowercase();
            if b.contains("literature") || b.contains("citation") || b.contains("review") {
                return EvidenceChannel::LiteratureCitation;
            }
        }
        match self {
            Self::PreysOn | Self::Eats | Self::ParasiteOf | Self::Pollinates | Self::Decomposes => {
                EvidenceChannel::DirectFeeding
            }
            Self::CoOccursWith | Self::CompetesWith => EvidenceChannel::CoOccurrence,
            Self::CitesAssociation => EvidenceChannel::LiteratureCitation,
            Self::HypothesizedLink => EvidenceChannel::ModelHypothesis,
        }
    }

    /// True if this relation represents an energy-transfer feeding link in a food web.
    pub fn is_trophic_transfer(self) -> bool {
        matches!(
            self,
            Self::PreysOn | Self::Eats | Self::ParasiteOf | Self::Decomposes
        )
    }
}

/// Field or laboratory sampling methodology for an observation or survey.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SurveyMethod {
    PitfallTrap,
    MistNet,
    TrawlNet,
    Electrofishing,
    VisualTransect,
    CameraTrap,
    GutDissection,
    EdnaMetabarcoding,
    StableIsotopeSurvey,
    LiteratureAudit,
    CitizenScience,
    Unknown,
}

impl SurveyMethod {
    pub fn parse(raw: &str) -> Self {
        let lower = raw.trim().to_ascii_lowercase();
        if lower.contains("gut") || lower.contains("stomach") {
            Self::GutDissection
        } else if lower.contains("isotope") {
            Self::StableIsotopeSurvey
        } else if lower.contains("dna") || lower.contains("metabarcod") || lower.contains("edna") {
            Self::EdnaMetabarcoding
        } else if lower.contains("trawl") || lower.contains("seine") || lower.contains("benthic") {
            Self::TrawlNet
        } else if lower.contains("electro") {
            Self::Electrofishing
        } else if lower.contains("pitfall") || lower.contains("malaise") {
            Self::PitfallTrap
        } else if lower.contains("mist") {
            Self::MistNet
        } else if lower.contains("camera") {
            Self::CameraTrap
        } else if lower.contains("transect") || lower.contains("visual") || lower.contains("human_observation") {
            Self::VisualTransect
        } else if lower.contains("citizen") || lower.contains("inaturalist") {
            Self::CitizenScience
        } else if lower.contains("literature") || lower.contains("material_citation") {
            Self::LiteratureAudit
        } else {
            Self::Unknown
        }
    }
}

/// Sampling context attached to surveys and interaction records.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SurveyContext {
    pub survey_id: String,
    pub survey_fold: String,
    pub method: SurveyMethod,
    pub effort_hours: f64,
    pub season: String,
    pub biome: Biome,
    pub location: Option<GeneralizedLocation>,
}

/// Auditable interaction record stored in the Trophic Ledger shards.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InteractionRecord {
    pub record_id: String,
    pub source_id: String,
    pub license: LicenseKind,
    pub source_taxon_raw: String,
    pub target_taxon_raw: String,
    pub source_taxon_id: TaxonId,
    pub target_taxon_id: TaxonId,
    pub interaction_kind: InteractionKind,
    pub channel: EvidenceChannel,
    pub feeding_method: Option<FeedingMethod>,
    pub observed_count: u64,
    pub timestamp: Option<TimestampUtc>,
    pub survey: SurveyContext,
    pub citation: Option<String>,
    pub doi: Option<String>,
    pub is_hypothesis: bool,
}

/// Population-level occurrence/abundance observation from GBIF or domain survey time series.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SurveyObservation {
    pub observation_id: String,
    pub source_id: String,
    pub license: LicenseKind,
    pub taxon_id: TaxonId,
    pub taxon_raw: String,
    pub individual_count: u64,
    pub biomass_g_m2: Option<f64>,
    pub timestamp: TimestampUtc,
    pub survey: SurveyContext,
}
