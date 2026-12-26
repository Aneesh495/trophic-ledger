use crate::sampling::CandidatePair;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use tl_types::{LedgerError, LedgerResult};

/// Holdout evaluation regime required by Gate G03.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HoldoutKind {
    GeographicRealmHoldout,
    TaxonFamilyHoldout,
    SurveyFoldSplit,
}

/// Partitioned train/validation/test indices with zero survey-fold overlap.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatasetSplit {
    pub kind: HoldoutKind,
    pub description: String,
    pub train_indices: Vec<usize>,
    pub val_indices: Vec<usize>,
    pub test_indices: Vec<usize>,
}

// Validate each partition before indexing any observation. Repeated rows
// within a partition would silently bias later sample statistics.
fn partition_folds<'a>(
    pairs: &'a [CandidatePair],
    indices: &[usize],
    partition: &str,
) -> LedgerResult<BTreeSet<&'a str>> {
    let mut rows = BTreeSet::new();
    let mut folds = BTreeSet::new();
    for &index in indices {
        let pair = pairs.get(index).ok_or_else(|| LedgerError::VerificationMismatch {
            check: "dataset split indices".into(),
            reason: format!("{partition} row {index} is outside the dataset"),
        })?;
        if !rows.insert(index) {
            return Err(LedgerError::VerificationMismatch {
                check: "dataset split indices".into(),
                reason: format!("{partition} repeats row {index}"),
            });
        }
        folds.insert(pair.survey_fold.as_str());
    }
    Ok(folds)
}

/// Ensures valid distinct row indices and zero shared survey-fold labels.
pub fn verify_no_duplicate_folds(pairs: &[CandidatePair], split: &DatasetSplit) -> LedgerResult<()> {
    let train_folds = partition_folds(pairs, &split.train_indices, "train")?;
    let val_folds = partition_folds(pairs, &split.val_indices, "validation")?;
    let test_folds = partition_folds(pairs, &split.test_indices, "test")?;

    if let Some(dup) = train_folds.intersection(&val_folds).next() {
        return Err(LedgerError::DuplicateFoldDetected {
            fold_a: (*dup).to_string(),
            fold_b: (*dup).to_string(),
            reason: "survey fold appears in both train and val splits".into(),
        });
    }
    if let Some(dup) = train_folds.intersection(&test_folds).next() {
        return Err(LedgerError::DuplicateFoldDetected {
            fold_a: (*dup).to_string(),
            fold_b: (*dup).to_string(),
            reason: "survey fold appears in both train and test splits".into(),
        });
    }
    if let Some(dup) = val_folds.intersection(&test_folds).next() {
        return Err(LedgerError::DuplicateFoldDetected {
            fold_a: (*dup).to_string(),
            fold_b: (*dup).to_string(),
            reason: "survey fold appears in both val and test splits".into(),
        });
    }
    Ok(())
}

// Assign complete eligible folds once, in canonical order. Index 0 goes
// to train even for tiny cohorts; one in every five is validation.
fn validation_folds<'a>(pairs: &'a [CandidatePair], test_folds: &BTreeSet<&str>) -> BTreeSet<&'a str> {
    pairs.iter()
        .map(|p| p.survey_fold.as_str())
        .filter(|fold| !test_folds.contains(fold))
        .collect::<BTreeSet<_>>()
        .into_iter().enumerate()
        .filter_map(|(i, fold)| if i % 5 == 1 { Some(fold) } else { None })
        .collect()
}

/// Geographic/realm holdout: holds out all pairs in `heldout_realm` (e.g., `"marine"`)
/// into the test set, excluding non-held-out rows sharing test folds and
/// splitting remaining complete folds cleanly into train/val.
pub fn build_geographic_holdout(
    pairs: &[CandidatePair],
    heldout_realm: &str,
) -> LedgerResult<DatasetSplit> {
    let mut train = Vec::new();
    let mut val = Vec::new();
    let mut test = Vec::new();
    let test_folds: BTreeSet<&str> = pairs.iter()
        .filter(|p| p.realm.eq_ignore_ascii_case(heldout_realm))
        .map(|p| p.survey_fold.as_str()).collect();
    let val_folds = validation_folds(pairs, &test_folds);

    for (i, p) in pairs.iter().enumerate() {
        if p.realm.eq_ignore_ascii_case(heldout_realm) {
            test.push(i);
        } else if !test_folds.contains(p.survey_fold.as_str()) {
            if val_folds.contains(p.survey_fold.as_str()) {
                val.push(i);
            } else {
                train.push(i);
            }
        }
    }

    let split = DatasetSplit {
        kind: HoldoutKind::GeographicRealmHoldout,
        description: format!("Held-out realm '{}'", heldout_realm),
        train_indices: train,
        val_indices: val,
        test_indices: test,
    };
    verify_no_duplicate_folds(pairs, &split)?;
    Ok(split)
}

/// Taxonomic holdout: holds out pairs whose consumer belongs to `heldout_families`
/// (and guarantees disjoint survey folds by isolating any fold shared with test pairs).
pub fn build_taxon_holdout(
    pairs: &[CandidatePair],
    heldout_families: &[&str],
) -> LedgerResult<DatasetSplit> {
    let held_set: BTreeSet<String> = heldout_families
        .iter()
        .map(|s| s.to_ascii_lowercase())
        .collect();
    let test_folds: BTreeSet<&str> = pairs
        .iter()
        .filter(|p| held_set.contains(&p.consumer_family.to_ascii_lowercase()))
        .map(|p| p.survey_fold.as_str())
        .collect();

    let mut train = Vec::new();
    let mut val = Vec::new();
    let mut test = Vec::new();
    let val_folds = validation_folds(pairs, &test_folds);

    for (i, p) in pairs.iter().enumerate() {
        if held_set.contains(&p.consumer_family.to_ascii_lowercase()) {
            test.push(i);
        } else if !test_folds.contains(p.survey_fold.as_str()) {
            if val_folds.contains(p.survey_fold.as_str()) {
                val.push(i);
            } else {
                train.push(i);
            }
        }
    }

    let split = DatasetSplit {
        kind: HoldoutKind::TaxonFamilyHoldout,
        description: format!("Held-out families {:?}", heldout_families),
        train_indices: train,
        val_indices: val,
        test_indices: test,
    };
    verify_no_duplicate_folds(pairs, &split)?;
    Ok(split)
}

/// Stratified survey-fold split ensuring every survey fold belongs exclusively to train, val, or test.
pub fn build_survey_fold_split(pairs: &[CandidatePair], seed: u64) -> LedgerResult<DatasetSplit> {
    let mut folds: Vec<String> = pairs
        .iter()
        .map(|p| p.survey_fold.clone())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    // Deterministic permutation keyed on seed
    folds.sort_by_key(|f| {
        let mut h = seed;
        for b in f.as_bytes() {
            h = h.wrapping_mul(6364136223846793005).wrapping_add(*b as u64);
        }
        h
    });

    let n = folds.len();
    let test_cut = (n / 4).max(1);
    let val_cut = test_cut + (n / 6).max(1);
    let test_set: BTreeSet<String> = folds.iter().take(test_cut).cloned().collect();
    let val_set: BTreeSet<String> = folds
        .iter()
        .skip(test_cut)
        .take(val_cut.saturating_sub(test_cut))
        .cloned()
        .collect();

    let mut train = Vec::new();
    let mut val = Vec::new();
    let mut test = Vec::new();
    for (i, p) in pairs.iter().enumerate() {
        if test_set.contains(&p.survey_fold) {
            test.push(i);
        } else if val_set.contains(&p.survey_fold) {
            val.push(i);
        } else {
            train.push(i);
        }
    }

    let split = DatasetSplit {
        kind: HoldoutKind::SurveyFoldSplit,
        description: "Survey-fold blocked split (70/15/15 target)".to_string(),
        train_indices: train,
        val_indices: val,
        test_indices: test,
    };
    verify_no_duplicate_folds(pairs, &split)?;
    Ok(split)
}
