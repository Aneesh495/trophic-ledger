use serde::{Deserialize, Serialize};

/// Canonical taxonomic identifier (e.g., `GBIF:5219243`, `COL:5KQ9`, `TL:0001`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct TaxonId(pub String);

impl TaxonId {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Linnaean taxonomic rank ordered from coarsest to finest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaxonRank {
    Kingdom,
    Phylum,
    Class,
    Order,
    Family,
    Genus,
    Species,
    Subspecies,
    Unranked,
}

impl TaxonRank {
    /// Parses standard Darwin Core / GloBI / GBIF rank strings.
    pub fn parse(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "kingdom" => Self::Kingdom,
            "phylum" => Self::Phylum,
            "class" => Self::Class,
            "order" => Self::Order,
            "family" => Self::Family,
            "genus" => Self::Genus,
            "species" => Self::Species,
            "subspecies" | "variety" | "form" => Self::Subspecies,
            _ => Self::Unranked,
        }
    }

    /// Numeric depth (0 = Kingdom, 7 = Subspecies) for distance calculations.
    pub fn depth(self) -> usize {
        match self {
            Self::Kingdom => 0,
            Self::Phylum => 1,
            Self::Class => 2,
            Self::Order => 3,
            Self::Family => 4,
            Self::Genus => 5,
            Self::Species => 6,
            Self::Subspecies => 7,
            Self::Unranked => 8,
        }
    }
}

/// Nomenclatural status of a taxonomic name record.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaxonStatus {
    Accepted,
    Synonym,
    Homonym,
    Doubtful,
    Historical,
}

/// Explicit ambiguity flags preserved across taxon resolution.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AmbiguityFlag {
    ExactAccepted,
    SynonymMapped,
    HomonymConflict,
    HistoricalUsage,
    RankMismatch,
    FuzzyCandidate,
    UnresolvedToken,
}

/// Full taxonomic lineage and historical metadata for an entity in the versioned resolver.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TaxonNode {
    pub taxon_id: TaxonId,
    pub accepted_name: String,
    pub rank: TaxonRank,
    pub status: TaxonStatus,
    pub authority: String,
    pub authority_year: Option<i32>,
    pub kingdom: Option<String>,
    pub phylum: Option<String>,
    pub class: Option<String>,
    pub order: Option<String>,
    pub family: Option<String>,
    pub genus: Option<String>,
    pub species: Option<String>,
    pub vernacular_name: Option<String>,
    pub valid_from_year: Option<i32>,
    pub valid_to_year: Option<i32>,
    pub authority_source: String,
    pub resolver_version: String,
}

/// Name assertion connecting a raw/historical binomial or synonym to a canonical TaxonId.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TaxonNameRecord {
    pub raw_name: String,
    pub normalized_name: String,
    pub target_taxon_id: TaxonId,
    pub status: TaxonStatus,
    pub rank: TaxonRank,
    pub valid_from_year: Option<i32>,
    pub valid_to_year: Option<i32>,
    pub authority: String,
    pub confidence: f64,
}

/// Auditable output of resolving an input scientific name at an optional observation year.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ResolutionOutcome {
    pub query_name: String,
    pub query_year: Option<i32>,
    pub resolved_taxon_id: Option<TaxonId>,
    pub accepted_name: Option<String>,
    pub resolved_rank: TaxonRank,
    pub confidence: f64,
    pub flags: Vec<AmbiguityFlag>,
    pub candidate_ids: Vec<TaxonId>,
    pub resolver_version: String,
}
