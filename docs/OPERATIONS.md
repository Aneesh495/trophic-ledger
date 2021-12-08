# Trophic Ledger Operational Guide and Failure Recovery

This document covers operational bounds, artifact verification, monitoring, and failure recovery procedures for deployed Trophic Ledger CLI and Atlas HTTP server workflows.

## 1. Resource Bounds and Storage Ceilings

`ConfigV1` (`crates/tl-types/src/config.rs`) enforces hard execution limits:
- Maximum local storage footprint: `max_storage_bytes <= 5,000,000,000` (5 GB).
- Maximum streaming network transfer per ingestion call: `max_transfer_bytes` (default bounded at 18-50 MB compressed TSV prefix for reproducible runs).
- Maximum records per shard: `max_shard_records <= 25,000`, keeping shard JSONL files memory-mappable during cold startup.
- HTTP request body cap: `65,536` bytes per POST payload in `tl-server/src/routes.rs`.

## 2. Release Artifact Verification Checklist

Every release tag triggers `.github/workflows/release.yml` across `ubuntu-latest` and `macos-latest` runners:
1. Build release `trophic` binary (`cargo build --locked --workspace --release`) and production `web/dist` bundle.
2. Execute `trophic acceptance`, `trophic verify`, and `trophic neg-controls`.
3. Archive binary + `web/dist` + acceptance receipts + `SHA256SUMS-<os>.txt` + `RELEASE_EVIDENCE.md`.
4. Downstream operators verify downloaded archives with `shasum -a 256 -c SHA256SUMS-<os>.txt`.

## 3. Incident Response Procedures

- **Corrupted or truncated shard manifest**: Run `trophic audit --ledger <path>`. If SHA-256 verification fails, inspect `shards/*.jsonl` timestamps and revert from the previous verified snapshot commit without running `StagingGuard::commit_into`.
- **Upstream GloBI/GBIF HTTP 429 or timeout**: Retry `trophic ingest` using bounded `--max-bytes` and `--max-records`. Uncommitted staging directories are automatically dropped on non-zero exit so existing `data/ledger/` manifests remain untouched.
- **Unredacted sensitive taxon coordinate detected**: `trophic verify` exits with status code `1` and `SensitiveCoordinateDisclosure`. Quarantine the offending dataset license/source ID and verify IUCN sensitivity tier mappings inside `tl-taxonomy`.
