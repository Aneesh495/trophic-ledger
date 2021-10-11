# Walkthrough 03: Leakage-Free ML Benchmarks and Calibration

This walkthrough follows the vectorized feature pipeline, disjoint holdout splitters, multi-seed model training, and probability calibration.

## Source Links

- Candidate sampling and propensity weights: [sampling.rs](../../crates/tl-features/src/sampling.rs)
- Geographic, taxon, and survey-fold splitters: [splits.rs](../../crates/tl-features/src/splits.rs)
- 18-dim leakage-free feature extractor: [vectorize.rs](../../crates/tl-features/src/vectorize.rs)
- Logistic, Bilinear, MLP, and GBDT models: [models.rs](../../crates/tl-predict/src/models.rs)
- Platt, Isotonic, and coverage-stratified evaluator: [calibration.rs](../../crates/tl-predict/src/calibration.rs)
- Multi-seed benchmark suite: [benchmark.rs](../../crates/tl-predict/src/benchmark.rs)

## Execution Flow

1. `build_labeled_pairs` draws `ObservedPositive` pairs strictly from `DirectFeeding` links, alongside `MeasuredNegativeControl` (guild/realm/size-incompatible) and `UnlabeledBackground` pairs from the active positive taxon pool.
2. `build_geographic_holdout`, `build_taxon_holdout`, and `build_survey_fold_split` partition indices and enforce `verify_no_duplicate_folds`.
3. `extract_pair_features` builds topological features (`jaccard`, `adamic_adar`, degrees) strictly over `train_positive_edges`, and `standardize_splits` fits means and standard deviations strictly on `train_indices` with `[-8, 8]` winsorization.
4. `run_full_benchmark_suite` trains all 4 model families across 3 random seeds (`17, 42, 97`), fits Platt scaling on validation logits, and reports AUROC, AUPRC, ECE, Brier score, precision/recall at 10% and 25% review budgets, and error stratified by species coverage.
