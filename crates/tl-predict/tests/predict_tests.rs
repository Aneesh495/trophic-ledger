use tl_ingest::{
    build_default_trait_catalog, build_multi_biome_synthetic_corpus, ShardedLedger,
    SyntheticCorpusSpec,
};
use tl_predict::{run_full_benchmark_suite, IsotonicCalibrator, PredictorKind};
use tl_types::{IngestionConfig, ModelConfig};

#[test]
fn multi_seed_multi_holdout_benchmark_trains_and_calibrates() {
    let (resolver, interactions, observations, sources) =
        build_multi_biome_synthetic_corpus(&SyntheticCorpusSpec::default());
    let mut ledger = ShardedLedger::new(resolver.snapshot().clone(), build_default_trait_catalog());
    let icfg = IngestionConfig::default();
    for s in sources.into_values() {
        ledger.register_source(s, &icfg).unwrap();
    }
    ledger.append_interactions(interactions, &icfg).unwrap();
    ledger.append_observations(observations, &icfg).unwrap();

    let mcfg = ModelConfig {
        max_epochs: 45,
        ..Default::default()
    };
    let report = run_full_benchmark_suite(&ledger, &mcfg).unwrap();
    assert_eq!(report.seeds.len(), 3);
    assert!(report.entries.len() >= 12); // >= 4 models x 3 seeds

    for entry in &report.entries {
        assert!(entry.receipt.optimizer_steps > 0);
        assert!(entry.receipt.final_train_loss.is_finite());
        assert!(entry.metrics.brier_score.is_finite());
        assert!(entry.metrics.ece.is_finite());
        assert!(!entry.metrics.by_species_coverage.is_empty());
    }

    let mlp_fold_agg = report
        .aggregates
        .iter()
        .find(|a| {
            a.model_kind == PredictorKind::GraphTraitMlp
                && a.holdout_kind == tl_features::HoldoutKind::SurveyFoldSplit
        })
        .unwrap();
    assert!(mlp_fold_agg.auroc_mean > 0.60);
    assert!(report.best_model_for_inference.is_some());
}

#[test]
fn isotonic_calibrator_enforces_monotonicity() {
    let probs = vec![0.1, 0.2, 0.4, 0.6, 0.8, 0.9];
    let labels = vec![0.0, 1.0, 0.0, 1.0, 0.0, 1.0];
    let iso = IsotonicCalibrator::fit(&probs, &labels);
    let mut prev = 0.0;
    for &p in &probs {
        let c = iso.calibrate(p);
        assert!(c >= prev - 1e-12);
        prev = c;
    }
}
