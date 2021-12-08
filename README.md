# Trophic Ledger

Trophic Ledger is an auditable computational ecology laboratory and interactive food web atlas built in Rust, TypeScript/React, and Python. It maintains strict provenance separation across feeding evidence, spatial co-occurrence, literature citations, and model hypotheses while enforcing coordinate redaction for sensitive species and full cryptographic verification over acceptance bundles.

## Core Design Principles

1. **Disjoint Evidence Channels**: Every biotic interaction carries explicit provenance (`DirectFeeding`, `CoOccurrence`, `LiteratureCitation`, `ModelHypothesis`). Co-occurrence counts and bibliographic citations never overwrite or escalate direct feeding support (`crates/tl-types/src/provenance.rs`).
2. **Sensitive-Species Spatial Privacy**: Coordinates for IUCN/CITES sensitive and critically protected taxa are quantized to coarse grid cells (`>= 1.0` degree sensitive, `>= 2.0` degrees critically protected) with raw coordinates stripped at ingestion and verified before serialization (`crates/tl-types/src/geo.rs`, `crates/tl-spatial/src/sensitivity_vault.rs`).
3. **Independent Numerical Oracles**: Spectral trophic-level solvers, RK4/RK45 ODE integrators (`GLV` and `ATN` bioenergetics), and Jacobian community-matrix eigenvalues are cross-checked against closed-form analytical solutions and finite-difference oracles (`crates/tl-graph/src/oracle.rs`, `crates/tl-dynamics/src/oracle.rs`).
4. **Reproducible Multi-Seed Benchmarks & Negative Controls**: Relation predictors (`Logistic`, `Bilinear`, `Graph+Trait MLP`, `GBDT`) are evaluated across disjoint survey folds and taxonomic/geographic holdouts alongside five adversarial semantic negative controls with recomputed hashes (`crates/tl-verify/src/neg_controls.rs`).

## Quick Start

### Prerequisites

- Rust stable toolchain (`cargo`, `rustc`)
- Node.js 20+ (`npm`) for building the Web Atlas UI
- Python 3.11+ (`uv` recommended) for statistical tests, scikit-learn parity checks, figures, and notebooks
- Graphviz (`dot`) if regenerating architecture diagrams

### Build, Test, and Run Locally

```bash
# 1. Build release binary and run workspace tests across all Rust crates
cargo build --workspace --release
cargo test --workspace --release

# 2. Build the interactive Web Atlas frontend
(cd web && npm ci && npm run typecheck && npm run build)

# 3. Bootstrap a verified multi-biome synthetic ledger (or pass --real to stream GloBI/GBIF)
./target/release/trophic bootstrap --out-dir data/ledger
# Optional live acquisition (streams bounded GloBI snapshot + API into data/ledger):
# ./target/release/trophic bootstrap --out-dir data/ledger --real --globi-bytes 18000000

# 4. Run acceptance suite (Gates G01-G06), independent verifier, and 5 semantic negative controls
./target/release/trophic acceptance --ledger data/ledger --out-dir evidence/acceptance
./target/release/trophic verify --bundle evidence/acceptance --out evidence/acceptance/verification_report.json
./target/release/trophic neg-controls --bundle evidence/acceptance --out evidence/acceptance/negative_controls.json

# 5. Launch the Web Atlas UI and HTTP API on http://127.0.0.1:8765
./target/release/trophic serve --ledger data/ledger --web-dist web/dist --port 8765
```

### Additional CLI Analytical Commands

```bash
./target/release/trophic web --ledger data/ledger --biome forest --layer direct_feeding_only
./target/release/trophic resolve --ledger data/ledger --name "Vulpes vulpes"
./target/release/trophic scenario --ledger data/ledger --biome forest --delta-celsius 2.5 --out evidence/warming.json
./target/release/trophic isotopes --consumer TL:Vulpes_vulpes --d13c -25.1 --d15n 8.05
./target/release/trophic fluxweb --ledger data/ledger --biome forest
./target/release/trophic spatial-hotspots --ledger data/ledger --bandwidth-km 650
./target/release/trophic phenology --ledger data/ledger --biome forest --cutoff-year 2005
./target/release/trophic motifs --ledger data/ledger --biome forest
./target/release/trophic niche --ledger data/ledger --biome forest
./target/release/trophic paleo --ledger data/ledger --biome forest
./target/release/trophic tmf --ledger data/ledger --biome lake --compound mehg
./target/release/trophic assembly --ledger data/ledger --biome forest
./target/release/trophic nestedness --ledger data/ledger --biome forest
./target/release/trophic audit --ledger data/ledger
```

## Key Empirical Findings and Measured Results

On the live corpus (`102,783` permission-checked interactions across `27,897` resolved taxa and `15` sources after rejecting `14,698` noisy GloBI strings):

- **Channel & Taxon Separation**: Direct observations account for `95,350` records, literature citations `7,427`, and co-occurrence `6`. Merging literature citations into direct feeding edges expands the terrestrial forest subweb from `334` to `336` links (`411` to `412` taxa).
- **Conflicting Edge Demonstration (`Vulpes vulpes -> Odocoileus hemionus`)**: Preserves `1` feeding record (`0.487`), `6` co-occurrence assertions (`0.997`), and `4` literature citations (`0.974`). Effort-propensity scaling exhibits strict monotone rank response (`Spearman rho = -1.0`, `p = 0.0`): calibrated probability falls from `0.9999` at `0.25x` sampling effort to `0.5515` at `1.0x`, `0.0049` at `4.0x`, and `0.0027` at `8.0x`.
- **Holdout Calibration (`[17, 42, 97]`)**: Under `survey_fold_split`, `GBDT` achieves `0.991 +/- 0.000` AUROC (`ECE = 0.025`) compared to `0.958` (`ECE = 0.027`) for the abundance-taxonomy baseline. Under `taxon_family_holdout`, `GBDT` sustains `0.878` AUROC (`ECE = 0.038`) while the logistic baseline drops to `0.183`.
- **Preserved Null and Contrary Outcomes**: Under GLV integration, apex removal (`Canis lupus`) produces `-0.1%` aggregate biomass change (`408/408` species surviving) and `+2.5 C` warming yields `0.0%` aggregate shift, whereas ATN bioenergetics yield `+0.03%` on apex removal (`410/411` surviving) and `-12.61%` decline under `+2.5 C` warming. Additionally, `geographic_realm_holdout` degenerates to `0.500` AUROC (`P@10% = 1.000`) due to missing out-of-realm absence controls in the marine GloBI prefix.

## Documentation and Reproducible Artifacts

- [Architecture Overview](docs/ARCHITECTURE.md) and [12 Rendered System Diagrams](docs/diagrams/01_system_context.svg)
- [Architecture Decision Records (ADR-001 through ADR-012)](docs/adr/README.md)
- [Research Thesis Report](docs/research/THESIS.md), [Preregistration](docs/research/PREREGISTRATION.md), and [Provenance Impact Report](docs/research/PROVENANCE_IMPACT.md)
- [Data Governance](docs/DATA.md) and [Data Dictionary](docs/DATA_DICTIONARY.md)
- [Source-Linked Code Walkthroughs](docs/walkthroughs/01_ingestion_and_provenance.md)
- [Operations Runbook](docs/RUNBOOK.md) and [Operations Guide](docs/OPERATIONS.md)
- [Executable Jupyter Notebooks](notebooks/01_corpus_and_provenance.ipynb)
