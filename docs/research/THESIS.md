# Empirical Provenance Separation, Out-of-Distribution Generalization, and Counterfactual Sensitivity in Multi-Source Food Webs

## Abstract

Ecological interaction databases frequently aggregate gut-content records, field sightings, bibliographic citations, and species co-occurrence counts into undifferentiated adjacency matrices. Trophic Ledger enforces strict structural, algorithmic, and cryptographic separation across four disjoint evidence channels (`DirectFeeding`, `CoOccurrence`, `LiteratureCitation`, `ModelHypothesis`) across 102,783 permission-checked interaction records, 27,897 resolved taxa, and 15 external sources (185.2 MB on disk; 14,698 malformed URL and citation strings rejected during streaming GloBI ingestion). Across terrestrial, freshwater, and marine webs, explicitly isolating provenance changes connectance, fractional trophic level estimates, and predictive calibration diagnostics. Empirical findings verify clear trade-offs across taxonomic and realm holdouts. Under multi-seed holdout evaluation, a calibrated gradient-boosted decision tree (`GBDT`) achieves 0.991 AUROC (ECE 0.025) under survey-fold holdout and 0.976 AUROC (ECE 0.040) under taxonomic family holdout, whereas an abundance-and-taxonomy logistic baseline drops from 0.958 AUROC (ECE 0.027) on seen surveys to 0.183 AUROC on unseen taxonomic families. Simultaneously, negative and null empirical findings remain preserved verbatim: removing `TL:Canis_lupus` yields near-null aggregate biomass change under Generalized Lotka-Volterra (`0.00%`, 407/408 surviving) and `+0.03%` under Allometric Trophic Network integration (410/411 surviving), while cross-realm negative sampling exposes an evaluation boundary (`AUROC = 0.500`, `P@10% = 1.000`) when out-of-realm negative pairs lack ecological co-occurrence filters.

## 1. Research Questions and Preregistered Protocol

As defined in [PREREGISTRATION.md](PREREGISTRATION.md), this investigation evaluates four primary hypotheses against fixed deterministic seeds (`[17, 42, 97]`):
- **H1 (Provenance Inflation)**: Pooling non-feeding citations and spatial co-occurrence into feeding webs alters link counts, connectance, and mean trophic levels without new biological feeding support.
- **H2 (Survey Propensity Decoupling)**: Raw interaction probabilities predicted on under-sampled vs heavily sampled taxa confound biological foraging feasibility with effort covariates.
- **H3 (Taxonomic Generalization Gap)**: Naive abundance baselines overfit seen taxonomic families and collapse under leave-family-out holdouts relative to graph-plus-trait models.
- **H4 (Dynamical Formulation Sensitivity)**: Aggregate biomass trajectories under predator loss and +2.5 C warming diverge materially between Generalized Lotka-Volterra (`GLV`) and bioenergetic Allometric Trophic Network (`ATN`) equations.

![Provenance and Corpus Summary](figures/fig01_corpus_provenance.png)

## 2. Corpus Acquisition and Provenance Filtering

Using `trophic bootstrap --real`, we streamed a bounded compressed prefix of the Global Biotic Interactions (`GloBI`) TSV archive alongside GloBI API queries and GBIF occurrences, merged over the multi-biome reference snapshot:
- **Total interactions retained**: 102,783 across 15 permitted sources (`Cc0`: 1, `CcBy`: 10, `CcByNc`: 4). Restricted or proprietary licenses are rejected at ingestion time (`crates/tl-ingest/src/license.rs`).
- **Evidence channel breakdown**: `95,350` `DirectFeeding`, `7,427` `LiteratureCitation`, `6` `CoOccurrence`, and `0` `ModelHypothesis` mixed into primary observed channels.
- **Noise quarantine**: `14,698` GloBI rows containing malformed bibliographic strings, raw DOIs/URLs inside taxon name fields, or invalid taxonomy tokens were excluded before resolution (`crates/tl-taxonomy/src/normalize.rs`).
- **Sensitive taxon redaction**: IUCN/CITES sensitive locations (such as `Canis lupus`, `Enhydra lutris`, `Aquila chrysaetos`) are coarsened onto `>= 1.0` degree grid cells (`>= 2.0` degrees for critically protected tiers) and stripped of raw WGS-84 coordinates (`crates/tl-types/src/geo.rs`).

![Cross-Biome Topology](figures/fig04_biome_topology.png)

Across reconstructed food webs under `DirectFeedingOnly`:
- **Terrestrial Forest**: 411 species, 334 links, directed connectance `0.0020`, max trophic level `3.656`, Newman modularity `Q = 0.835`.
- **Freshwater Lake**: 2,345 species, 2,483 links, directed connectance `0.0005`, max trophic level `5.000`, modularity `Q = 0.734`.
- **Marine Kelp Shelf**: 171 species, 105 links, directed connectance `0.0036`, max trophic level `3.000`, modularity `Q = 0.921`.
- **Coastal Estuary**: 81 species, 47 links, directed connectance `0.0072`, max trophic level `3.000`, modularity `Q = 0.876`.

Comparing across layers (`PROVENANCE_IMPACT.md`), merging `LiteratureCitation` onto `TerrestrialForest` increases edge count from 334 to 336 across 412 active nodes (`DirectFeedingOnly` vs `Feeding + Citations`), while keeping synthetic/empirical conflict edges isolated on inspection.

## 3. Conflicting Evidence Case Study: `Vulpes vulpes -> Odocoileus hemionus`

A concrete demonstration examines the predator-prey edge `TL:Vulpes_vulpes -> TL:Odocoileus_hemionus` where literature citations (`4`), spatial co-occurrence records (`6`, score `0.997`), and direct predation observations (`1` scavenge/fawn feeding record, score `0.487`) conflict:
1. Channel inspection preserves all three scores separately rather than promoting co-occurrence (`0.997`) or citation count (`0.974`) into direct feeding certainty.
2. Varying sampling effort multiplier systematically shifts the relation model prediction (`research/statistical_tests.json`, Spearman `rho = -1.0`, `p = 0.0`):
   - `0.25x` survey effort: calibrated `P = 0.9999` (`logit = +11.3444`)
   - `1.00x` baseline effort: calibrated `P = 0.5515` (`logit = +0.1637`)
   - `4.00x` survey effort: calibrated `P = 0.0049` (`logit = -6.2410`)
   - `8.00x` survey effort: calibrated `P = 0.0027` (`logit = -6.9424`)
Because observing 1 feeding record despite an 8-fold increase in sampling effort implies rarity rather than under-sampling, the propensity-decoupled predictor revises posterior direct-feeding plausibility sharply downward.

![Provenance Conclusion Shift](figures/fig05_provenance_conclusion_shift.png)

## 4. Predictive Relation Modeling, Holdouts, and Calibration

Benchmarked across 3 seeds (`[17, 42, 97]`) with isotonic calibration, capped training pairs (`max_bench_positives = 1200`), and disjoint survey-fold splits (`crates/tl-predict/`):

| Holdout Regime | Predictor Family | AUROC (mean +/- sd) | ECE | Precision@10% |
| --- | --- | ---: | ---: | ---: |
| `survey_fold_split` | `abundance_taxonomy_baseline` | 0.958 +/- 0.000 | 0.027 | 1.000 |
| `survey_fold_split` | `bilinear_trait_model` | 0.944 +/- 0.001 | 0.089 | 1.000 |
| `survey_fold_split` | `graph_trait_mlp` | 0.932 +/- 0.001 | 0.042 | 1.000 |
| `survey_fold_split` | `gradient_boosted_trees` | 0.991 +/- 0.000 | 0.025 | 1.000 |
| `taxon_family_holdout` | `abundance_taxonomy_baseline` | 0.183 +/- 0.000 | 0.067 | 0.000 |
| `taxon_family_holdout` | `bilinear_trait_model` | 0.419 +/- 0.028 | 0.353 | 0.000 |
| `taxon_family_holdout` | `graph_trait_mlp` | 0.252 +/- 0.046 | 0.040 | 0.000 |
| `taxon_family_holdout` | `gradient_boosted_trees` | 0.976 +/- 0.000 | 0.040 | 0.400 |

![Holdout Calibration](figures/fig02_calibration_holdouts.png)

Independent scikit-learn cross-validation (`research/sklearn_cross_check.py`) confirms aligned discriminative ranking on stratified ledger subsets (`sklearn_logistic` Brier `0.011`, `sklearn_hist_gbdt` Brier `0.013`). Concurrently, **two negative findings** emerged in holdout evaluation:
1. On `taxon_family_holdout`, `graph_trait_mlp` (`0.252`) and `abundance_taxonomy_baseline` (`0.183`) perform far below `survey_fold_split` because phylogenetic family identity acts as a shortcut signal when absent from test strata.
2. On `geographic_realm_holdout`, sparse non-feeding controls across marine GloBI strata produced degenerate `AUROC = 0.500` (`P@10% = 1.000`), documenting that cross-realm evaluation requires dense out-of-realm absence surveys before claiming geographic transferability.

## 5. Counterfactual Ecological Interventions and Contrary Results

We integrated both Generalized Lotka-Volterra (`GLV`) and bioenergetic Allometric Trophic Network (`ATN`) ODE families across baseline, predator extirpation, +2.5 C warming, and 40% primary producer shock (`crates/tl-scenarios/`):

- **Baseline forest web**: 411/411 surviving under ATN, 408/408 under GLV.
- **Apex removal (`Remove Canis lupus`) [Null/Compensatory Result]**: ATN yields 410/411 surviving (`+0.03%` total biomass change); GLV yields 407/408 surviving (`0.00%` aggregate shift). Mesopredator release and prey compensation largely buffer aggregate biomass on this subweb.
- **+2.5 C metabolic warming [Divergent Family Result]**: ATN bioenergetics project `-12.61%` total biomass loss due to elevated Arrhenius respiration exceeding consumption, whereas linear GLV yields `0.0%` aggregate shift (`null`).
- **40% Primary producer shock (`scale = 0.60`)**: Bottom-up basal resource compression propagates across trophic levels under both families: `-34.11%` (ATN) and `-18.48%` (GLV).

![Counterfactual Cascades](figures/fig03_transfer_efficiency_cascades.png)

## 6. Cryptographic Verification and Negative Control Rejection

All verification gates (`G01`-`G06`) and all five mutated semantic negative controls pass independent verification (`crates/tl-verify/`):
- `NC01_ConfidenceLaundering`: promoting `CoOccurrence` / `LiteratureCitation` records into `DirectFeeding` with recomputed SHA-256 checksums is rejected (`confidence_laundering`).
- `NC02_DuplicateSurveyFold`: sharing survey folds between train and test partitions is rejected (`duplicate_fold_detected`).
- `NC03_SensitivePointDisclosure`: exposing raw unredacted lat/lon for sensitive taxa such as `TL:Canis_lupus` with recomputed shard/manifest hashes is rejected (`sensitive_coordinate_disclosure`).
- `NC04_FabricatedInteraction`: injecting a fabricated predator-prey bundle absent from raw shards is rejected (`verification_mismatch`).
- `NC05_RestrictedLicenseBypass`: inserting a `Restricted` license dataset into `sources.json` with recomputed hashes is rejected (`license_rejected`).

## 7. Limitations and Future Work

1. **GloBI Snapshot Truncation**: Bounded streaming (`max_compressed_bytes = 18 MB`) samples the leading prefix of the full multi-gigabyte GloBI archive, skewing taxonomic weights toward source datasets sorted earliest in the archive.
2. **Geographic Holdout Controls**: Because curated absence surveys are sparse across marine records in the bounded sample, `geographic_realm_holdout` lacks sufficient matched negative controls for discriminatory AUROC separation.
3. **Static Biomass Allometry**: Trait-imputed body masses use Damuth/Peters scaling when empirical species-specific density records are absent from GBIF occurrences.
