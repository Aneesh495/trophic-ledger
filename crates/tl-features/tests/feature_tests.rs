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

fn fold_pair(fold: &str, realm: &str, family: &str) -> tl_features::CandidatePair {
    tl_features::CandidatePair {
        consumer_id: tl_types::TaxonId("consumer".into()),
        resource_id: tl_types::TaxonId("resource".into()),
        label: PairLabel::ObservedPositive,
        survey_fold: fold.into(),
        realm: realm.into(),
        consumer_family: family.into(),
        consumer_coverage_obs: 1,
        resource_coverage_obs: 1,
        propensity_weight: 1.0,
        effort_hours_joint: 1.0,
    }
}

#[test]
fn rejects_shared_fold_between_training_and_validation() {
    use tl_features::{DatasetSplit, HoldoutKind};
    let pairs = vec![fold_pair("f", "land", "A"), fold_pair("f", "land", "B")];
    let split = DatasetSplit {
        kind: HoldoutKind::SurveyFoldSplit,
        description: "invalid shared fold".into(),
        train_indices: vec![0],
        val_indices: vec![1],
        test_indices: vec![],
    };
    assert_eq!(verify_no_duplicate_folds(&pairs, &split).unwrap_err().code(),
               ErrorCode::DuplicateFoldDetected);
}

#[test]
fn geographic_and_taxonomic_splits_keep_repeated_folds_in_one_partition() {
    let pairs = vec![
        fold_pair("a", "land", "A"),
        fold_pair("a", "land", "A"),
        fold_pair("b", "land", "A"),
        fold_pair("c", "marine", "B"),
    ];
    for split in [
        build_geographic_holdout(&pairs, "marine").unwrap(),
        build_taxon_holdout(&pairs, &["B"]).unwrap(),
    ] {
        assert_eq!(split.train_indices.contains(&0), split.train_indices.contains(&1));
        assert_eq!(split.val_indices.contains(&0), split.val_indices.contains(&1));
        assert_eq!(split.test_indices, vec![3]);
        assert!(!split.train_indices.is_empty());
        assert!(!split.val_indices.is_empty());
    }
    let mut reordered = pairs.clone();
    reordered.reverse();
    for (forward, reverse) in [
        (build_geographic_holdout(&pairs, "marine").unwrap(),
         build_geographic_holdout(&reordered, "marine").unwrap()),
        (build_taxon_holdout(&pairs, &["B"]).unwrap(),
         build_taxon_holdout(&reordered, &["B"]).unwrap()),
    ] {
        let folds = |values: &[tl_features::CandidatePair], indices: &[usize]| {
            indices.iter().map(|&i| values[i].survey_fold.clone()).collect::<BTreeSet<_>>()
        };
        assert_eq!(folds(&pairs, &forward.train_indices), folds(&reordered, &reverse.train_indices));
        assert_eq!(folds(&pairs, &forward.val_indices), folds(&reordered, &reverse.val_indices));
    }
}

#[test]
fn geographic_holdout_excludes_nonheld_rows_in_test_folds() {
    let pairs = vec![
        fold_pair("mixed", "land", "A"),
        fold_pair("mixed", "marine", "B"),
        fold_pair("train", "land", "A"),
    ];
    let split = build_geographic_holdout(&pairs, "marine").unwrap();
    assert_eq!(split.test_indices, vec![1]);
    assert_eq!(split.train_indices, vec![2]);
    assert!(split.val_indices.is_empty());
}

#[test]
fn verifier_rejects_invalid_or_repeated_rows_with_typed_diagnostics() {
    use tl_features::{DatasetSplit, HoldoutKind};
    let pairs = vec![fold_pair("train", "land", "A"), fold_pair("test", "marine", "B")];
    let mut split = DatasetSplit {
        kind: HoldoutKind::SurveyFoldSplit,
        description: "synthetic index boundary".into(),
        train_indices: vec![0],
        val_indices: vec![],
        test_indices: vec![1],
    };
    verify_no_duplicate_folds(&pairs, &split).unwrap();
    split.train_indices.push(0);
    assert_eq!(verify_no_duplicate_folds(&pairs, &split).unwrap_err().code(),
              ErrorCode::VerificationMismatch);
    split.train_indices = vec![0];
    split.val_indices = vec![pairs.len()];
    assert_eq!(verify_no_duplicate_folds(&pairs, &split).unwrap_err().code(),
              ErrorCode::VerificationMismatch);
    split.val_indices.clear();
    split.train_indices.push(1);
    assert_eq!(verify_no_duplicate_folds(&pairs, &split).unwrap_err().code(),
              ErrorCode::DuplicateFoldDetected);
}

#[test]
fn sampling_rejects_nonfinite_or_negative_ratio() {
    let (resolver, _, _, _) =
        build_multi_biome_synthetic_corpus(&SyntheticCorpusSpec::default());
    let ledger = ShardedLedger::new(resolver.snapshot().clone(), build_default_trait_catalog());
    for invalid in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -0.01] {
        let err = build_labeled_pairs(&ledger, invalid, 17).unwrap_err();
        assert_eq!(err.code(), ErrorCode::InvalidConfigValue);
    }
    let (pairs, summary) = build_labeled_pairs(&ledger, 0.0, 17).unwrap();
    assert!(pairs.is_empty());
    assert_eq!(summary.total_pairs, 0);
}
