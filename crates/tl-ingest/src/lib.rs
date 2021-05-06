//! Streaming ecological data ingestion, license verification, spatial sensitivity
//! obfuscation, functional trait loading, and sharded atomic ledger storage.

pub mod gbif;
pub mod globi;
pub mod ledger;
pub mod license;
pub mod synthetic;
pub mod traits_store;

pub use gbif::{fetch_gbif_occurrences, parse_gbif_search_json};
pub use globi::{
    fetch_globi_api_interactions, ingest_globi_tsv_reader, stream_globi_snapshot_prefix,
    GlobiIngestStats,
};
pub use ledger::{CorpusSummary, LedgerPaths, ShardedLedger, StagingGuard};
pub use license::{infer_globi_source_license, validate_source_license, LicenseAudit};
pub use synthetic::{build_multi_biome_synthetic_corpus, SyntheticCorpusSpec};
pub use traits_store::{build_default_trait_catalog, TraitCatalog};
