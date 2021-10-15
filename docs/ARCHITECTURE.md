# Trophic Ledger Architecture

Trophic Ledger connects ecological occurrence and interaction ingestion, versioned taxonomic resolution, channel-separated food webs, dynamical ODE stability analysis, calibrated relation prediction, and counterfactual scenarios inside one shared Rust domain core wired to both `trophic` CLI and the React/TypeScript Web Atlas UI.

## 1. High-Level Evidence Flow

```mermaid
flowchart LR
  n0["Occurrence and interaction inputs"]
  n1["Taxonomy and separated evidence graph"]
  n2["Food web inference and dynamics"]
  n3["Atlas UI and counterfactual lab"]
  n0 --> n1
  n1 --> n2
  n2 --> n3
  V["Independent evidence verifier"]
  n0 -.-> V
  n3 -.-> V
```

![System context diagram](diagrams/01_system_context.svg)

## 2. Crate Dependency Architecture

```mermaid
flowchart TB
  types["tl-types"]
  tax["tl-taxonomy"] --> types
  ing["tl-ingest"] --> types & tax
  gr["tl-graph"] --> types & ing
  dyn["tl-dynamics"] --> types & gr
  feat["tl-features"] --> types & tax & ing & gr
  pred["tl-predict"] --> types & feat & ing
  scen["tl-scenarios"] --> types & tax & ing & gr & dyn & feat & pred
  ver["tl-verify"] --> types & tax & ing & gr & dyn & feat & pred & scen
  srv["tl-server"] --> ver
  cli["tl-cli"] --> srv
```

![Crate dependency diagram](diagrams/02_crate_dependencies.svg)

## 3. Architecture Diagrams Catalog

All 12 editable Graphviz sources live in `docs/diagrams/` alongside rendered `.svg` and `.png` outputs:

1. [System Context](diagrams/01_system_context.svg)
2. [Crate Dependencies](diagrams/02_crate_dependencies.svg)
3. [Evidence Channel Separation](diagrams/03_evidence_channels.svg)
4. [Taxon Resolution Pipeline](diagrams/04_taxon_resolution.svg)
5. [Streaming Ingestion and Sharding](diagrams/05_ingestion_and_sharding.svg)
6. [Sensitive Species Grid Aggregation](diagrams/06_sensitivity_aggregation.svg)
7. [Trophic Level Solver and Oracle](diagrams/07_trophic_level_oracle.svg)
8. [ATN/GLV Dynamics and Stability Oracle](diagrams/08_dynamics_and_stability.svg)
9. [ML Feature Pipeline and Holdouts](diagrams/09_ml_feature_pipeline.svg)
10. [Counterfactual Scenarios and Bootstraps](diagrams/10_counterfactual_scenarios.svg)
11. [Semantic Negative Controls](diagrams/11_negative_controls_verification.svg)
12. [CLI and Web Atlas Wiring](diagrams/12_web_atlas_and_cli_wiring.svg)

## 4. Performance, Failure Recovery, and Degraded Semantics

- **Memory and transfer bounds**: `ResourceBounds` caps HTTP streaming transfer (`max_transfer_bytes`), shard size (`max_shard_records = 25,000`), and local disk footprint (`<= 5 GB`).
- **Crash recovery**: `StagingGuard` writes new ledger shards into a temporary staging folder and cleans up automatically if an error occurs before `commit_into`. `IngestCheckpoint` stores SHA-256 verified continuation offsets.
- **Degraded modes**: If live GloBI/GBIF endpoints are offline or rate-limited, `trophic bootstrap` falls back cleanly to the deterministic multi-biome synthetic corpus without mixing external claims. If a pure closed cycle lacks a basal anchor, `tl-graph` applies `0.98` cycle damping and flags non-trivial SCCs explicitly.
