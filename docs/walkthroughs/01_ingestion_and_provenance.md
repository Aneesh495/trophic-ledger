# Walkthrough 01: Streaming Ingestion and Provenance Separation

This walkthrough traces how raw GloBI, GBIF, and survey observations enter Trophic Ledger without confidence laundering or citation-token contamination.

## Source Links

- License audit and allowlist: [license.rs](../../crates/tl-ingest/src/license.rs)
- GloBI TSV/API parser: [globi.rs](../../crates/tl-ingest/src/globi.rs)
- GBIF occurrence parser: [gbif.rs](../../crates/tl-ingest/src/gbif.rs)
- Sharded atomic ledger and staging guard: [ledger.rs](../../crates/tl-ingest/src/ledger.rs)
- Separated evidence bundle contract: [provenance.rs](../../crates/tl-types/src/provenance.rs)

## Execution Flow

1. `ConfigV1::validate` and `ResourceBounds::validate` verify schema version (`trophic-ledger/v1`) and storage/transfer limits before opening network streams or disk directories.
2. `stream_globi_snapshot_prefix` wraps `interactions.tsv.gz` inside `BoundedReader` and `GzDecoder`, splitting strictly on `\t` with a 16 KB line guard.
3. `is_citation_or_url_noise` drops malformed GloBI rows where URLs, DOIs, or bibliography strings occupy taxon columns.
4. `validate_source_license` rejects `LicenseKind::Restricted` sources before appending records.
5. `InteractionKind::default_channel` maps `DirectFeeding`, `CoOccurrence`, and `LiteratureCitation` into separate buckets inside `EvidenceEdgeBundle`, ensuring `feeding_support_score` never incorporates citations or co-presence.
6. `ShardedLedger::save_sharded` writes shards inside `StagingGuard`, computes per-shard SHA-256 digests, and swaps atomically into `data/ledger/`.
