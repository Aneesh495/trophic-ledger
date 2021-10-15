# Operator Runbook

This runbook covers local bootstrap, real-data ingestion, verification, atlas serving, failure recovery, and bounded resource management.

## 1. Resource Caps and Disk Hygiene

Trophic Ledger enforces a `2.5 GB` default storage ceiling (`5.0 GB` maximum per project) and bounded HTTP stream caps (`max_transfer_bytes`).

- `trophic bootstrap` creates a deterministic multi-biome ledger at `data/ledger/`.
- `trophic bootstrap --real --globi-bytes 18000000 --globi-max-records 125000` streams a bounded 18 MB compressed prefix of GloBI's `interactions.tsv.gz` snapshot, enriches it via GloBI API and GBIF occurrence endpoints, and writes sharded JSONL files (~185 MB on disk).
- All disk mutations occur inside sibling `*.staging` directories via `StagingGuard`, which swaps atomically on completion and cleans up automatically if interrupted.

## 2. Common Operator Workflows

```sh
# 1. Build release binary and Web Atlas assets
cargo build --release -p tl-cli
(cd web && npm ci && npm run build)

# 2. Run seeded end-to-end demonstration
./target/release/trophic demo --run-id first-demo --out-dir evidence/first-demo
./target/release/trophic verify --bundle evidence/first-demo

# 3. Run full Gate G01-G06 acceptance and semantic negative controls
./target/release/trophic acceptance --ledger data/ledger --out-dir evidence/real-acceptance
./target/release/trophic verify --bundle evidence/real-acceptance --out evidence/real-acceptance/verification_report.json
./target/release/trophic neg-controls --bundle evidence/real-acceptance --out evidence/real-acceptance/negative_controls.json

# 4. Launch interactive Atlas UI + API
./target/release/trophic serve --ledger data/ledger --web-dist web/dist --port 8765
```

## 3. Failure and Recovery Semantics

- **Interrupted write**: `StagingGuard` drops any uncommitted `*.staging` directory while keeping the prior committed `data/ledger/` intact.
- **Interrupted multi-batch ingest**: `IngestCheckpoint` stores atomically verified byte offsets and SHA-256 checksums so interrupted jobs continue without duplicating `record_id` values.
- **Verification failure**: `trophic verify` exits with status code `1` and emits a structured JSON error (`code`, `message`) identifying the exact hash mismatch, confidence laundering violation, duplicate survey fold, or sensitive coordinate leak.
