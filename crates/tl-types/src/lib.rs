//! Foundational domain types, configuration contracts, provenance channels,
//! unit/timestamp normalization, spatial generalization, and canonical hashing
//! for Trophic Ledger.

pub mod config;
pub mod error;
pub mod geo;
pub mod hash;
pub mod interaction;
pub mod provenance;
pub mod taxonomy;
pub mod traits;
pub mod units;

pub use config::{ConfigV1, IngestionConfig, ModelConfig, ResourceBounds, CONFIG_SCHEMA_V1};
pub use error::{ErrorCode, LedgerError, LedgerResult};
pub use geo::{Biome, GeneralizedLocation, SensitivityTier, SpatialCoordinate};
pub use hash::{sha256_bytes, sha256_canonical_json, sha256_file, ContentDigest, LedgerManifest, ManifestEntry};
pub use interaction::{InteractionKind, InteractionRecord, SurveyContext, SurveyMethod, SurveyObservation};
pub use provenance::{
    EvidenceChannel, EvidenceEdgeBundle, FeedingMethod, LicenseKind, ProvenanceStamp, SourceMetadata,
};
pub use taxonomy::{AmbiguityFlag, ResolutionOutcome, TaxonId, TaxonNameRecord, TaxonNode, TaxonRank, TaxonStatus};
pub use traits::{FunctionalTraits, MetabolicGroup, TrophicGuild};
pub use units::{
    BiomassDensity, MassGrams, MassUnit, TemperatureKelvin, TimeDuration, TimestampRange, TimestampUtc,
};
