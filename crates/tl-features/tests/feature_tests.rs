use std::collections::BTreeSet;
use tl_features::{
    build_geographic_holdout, build_labeled_pairs, build_survey_fold_split, build_taxon_holdout,
    extract_pair_features, standardize_splits, verify_no_duplicate_folds, PairLabel,
};
use tl_ingest::{
    build_default_trait_catalog, build_multi_biome_synthetic_corpus, ShardedLedger,
    SyntheticCorpusSpec,
};
use tl_types::{ErrorCode, IngestionConfig};

#[test]
fn labeled_pairs_and_holdouts_enforce_disjoint_survey_folds() {
    let (resolver, interactions, observations, sources) =
        build_multi_biome_synthetic_corpus(&SyntheticCorpusSpec::default());
    let mut ledger = ShardedLedger::new(resolver.snapshot().clone(), build_default_trait_catalog());
    let cfg = IngestionConfig::default();
    for s in sources.into_values() {
        ledger.register_source(s, &cfg).unwrap();
    }
    ledger.append_interactions(interactions, &cfg).unwrap();
    ledger.append_observations(observations, &cfg).unwrap();

    let (pairs, summary) = build_labeled_pairs(&ledger, 3.0, 17).unwrap();
    assert!(summary.observed_positives >= 15);
    assert!(summary.measured_negative_controls >= 10);
    assert!(summary.unlabeled_background >= 10);

    // Ensure Vulpes vulpes -> Odocoileus hemionus has direct feeding? Wait: it has 1 low-support feeding record,
    // whereas citation-only links are never promoted without feeding.
    let geo_split = build_geographic_holdout(&pairs, "marine").unwrap();
    assert!(!geo_split.train_indices.is_empty());
    assert!(!geo_split.test_indices.is_empty());
    verify_no_duplicate_folds(&pairs, &geo_split).unwrap();

    let tax_split = build_taxon_holdout(&pairs, &["Canidae"]).unwrap();
    assert!(!tax_split.test_indices.is_empty());
    verify_no_duplicate_folds(&pairs, &tax_split).unwrap();

    let mut fold_split = build_survey_fold_split(&pairs, 42).unwrap();
    verify_no_duplicate_folds(&pairs, &fold_split).unwrap();

    // Inject duplicate fold across train & test -> must fail with DuplicateFoldDetected
    if let Some(&t_idx) = fold_split.test_indices.first() {
        fold_split.train_indices.push(t_idx);
        let err = verify_no_duplicate_folds(&pairs, &fold_split).unwrap_err();
        assert_eq!(err.code(), ErrorCode::DuplicateFoldDetected);
    }

    let train_pos: BTreeSet<_> = geo_split
        .train_indices
        .iter()
        .filter(|&&i| pairs[i].label == PairLabel::ObservedPositive)
        .map(|&i| (pairs[i].consumer_id.clone(), pairs[i].resource_id.clone()))
        .collect();
    let mut matrix = extract_pair_features(&ledger, &pairs, &train_pos).unwrap();
    standardize_splits(&mut matrix, &geo_split.train_indices);
    assert_eq!(matrix.rows.len(), pairs.len());
}
