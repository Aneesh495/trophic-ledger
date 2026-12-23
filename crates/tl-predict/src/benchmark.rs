use crate::calibration::{evaluate_predictions, EvaluationMetrics, PlattCalibrator};
use crate::models::{train_relation_model, PredictorKind, TrainedRelationModel, TrainingReceipt};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use tl_features::{
    build_geographic_holdout, build_labeled_pairs, build_survey_fold_split, build_taxon_holdout,
    extract_pair_features, standardize_splits, DatasetSplit, HoldoutKind, PairLabel,
    SamplingSummary,
};
use tl_ingest::ShardedLedger;
use tl_types::{LedgerResult, ModelConfig, TaxonId};

/// Single `(holdout, model, seed)` benchmark run entry.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BenchmarkEntry {
    pub holdout_kind: HoldoutKind,
    pub holdout_description: String,
    pub model_kind: PredictorKind,
    pub seed: u64,
    pub receipt: TrainingReceipt,
    pub platt_calibrator: PlattCalibrator,
    pub metrics: EvaluationMetrics,
}

/// Mean +/- SD summary across seeds for a `(holdout, model)` pair.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelHoldoutAggregate {
    pub holdout_kind: HoldoutKind,
    pub model_kind: PredictorKind,
    pub seeds_count: usize,
    pub auroc_mean: f64,
    pub auroc_sd: f64,
    pub auprc_mean: f64,
    pub ece_mean: f64,
    pub brier_mean: f64,
    pub precision_10pct_mean: f64,
}

/// Complete Gate G03 multi-seed, multi-holdout benchmark suite report.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BenchmarkSuiteReport {
    pub sampling: SamplingSummary,
    pub seeds: Vec<u64>,
    pub entries: Vec<BenchmarkEntry>,
    pub aggregates: Vec<ModelHoldoutAggregate>,
    pub best_model_for_inference: Option<TrainedRelationModel>,
}

/// Runs the full multi-seed (`>=3` seeds) benchmark across Geographic Realm Holdout,
/// Taxonomic Family Holdout, and Survey-Fold Split, comparing all 4 predictor families.
pub fn run_full_benchmark_suite(
    ledger: &ShardedLedger,
    cfg: &ModelConfig,
) -> LedgerResult<BenchmarkSuiteReport> {
    cfg.validate()?;
    let (pairs, sampling) = build_labeled_pairs(ledger, cfg.negative_sampling_ratio, cfg.seeds[0])?;

    let geo_split = build_geographic_holdout(&pairs, "marine")?;
    let tax_split = build_taxon_holdout(&pairs, &["Canidae", "Salmonidae"])?;
    let fold_split = build_survey_fold_split(&pairs, cfg.seeds[0])?;

    let splits: Vec<DatasetSplit> = vec![geo_split, tax_split, fold_split]
        .into_iter()
        .filter(|s| !s.train_indices.is_empty() && !s.test_indices.is_empty())
        .collect();

    let kinds = [
        PredictorKind::AbundanceTaxonomyBaseline,
        PredictorKind::BilinearTraitModel,
        PredictorKind::GraphTraitMlp,
        PredictorKind::GradientBoostedTrees,
    ];

    let mut entries = Vec::new();
    let mut best_model: Option<(f64, TrainedRelationModel)> = None;

    for split in &splits {
        let train_pos: BTreeSet<(TaxonId, TaxonId)> = split
            .train_indices
            .iter()
            .filter(|&&i| pairs[i].label == PairLabel::ObservedPositive)
            .map(|&i| (pairs[i].consumer_id.clone(), pairs[i].resource_id.clone()))
            .collect();

        let mut matrix = extract_pair_features(ledger, &pairs, &train_pos)?;
        standardize_splits(&mut matrix, &split.train_indices);

        for &kind in &kinds {
            for &seed in &cfg.seeds {
                let mut model = train_relation_model(kind, &matrix, &split.train_indices, cfg, seed)?;

                // Fit Platt calibrator strictly on held-out validation logits when available
                let cal = if split.val_indices.len() >= 4 {
                    let val_logits: Vec<f64> = split
                        .val_indices
                        .iter()
                        .map(|&i| model.predict_logit(&matrix.rows[i]))
                        .collect();
                    let val_labels: Vec<f64> =
                        split.val_indices.iter().map(|&i| matrix.labels[i]).collect();
                    PlattCalibrator::fit(&val_logits, &val_labels)
                } else {
                    PlattCalibrator { a: 1.0, b: 0.0 }
                };
                model.platt_a = cal.a;
                model.platt_b = cal.b;

                let test_probs: Vec<f64> = split
                    .test_indices
                    .iter()
                    .map(|&i| model.predict_proba(&matrix.rows[i]))
                    .collect();
                let metrics =
                    evaluate_predictions(&test_probs, &pairs, &split.test_indices, cfg.calibration_bins);

                if split.kind == HoldoutKind::SurveyFoldSplit
                    && kind == PredictorKind::GraphTraitMlp
                    && best_model
                        .as_ref()
                        .map(|(best_auc, _)| metrics.auroc > *best_auc)
                        .unwrap_or(true)
                {
                    best_model = Some((metrics.auroc, model.clone()));
                }

                entries.push(BenchmarkEntry {
                    holdout_kind: split.kind,
                    holdout_description: split.description.clone(),
                    model_kind: kind,
                    seed,
                    receipt: model.receipt,
                    platt_calibrator: cal,
                    metrics,
                });
            }
        }
    }

    let mut grouped: BTreeMap<(u8, PredictorKind), Vec<&BenchmarkEntry>> = BTreeMap::new();
    for e in &entries {
        let hk_ord = match e.holdout_kind {
            HoldoutKind::GeographicRealmHoldout => 0,
            HoldoutKind::TaxonFamilyHoldout => 1,
            HoldoutKind::SurveyFoldSplit => 2,
        };
        grouped.entry((hk_ord, e.model_kind)).or_default().push(e);
    }

    let mut aggregates = Vec::new();
    for ((_, kind), group) in grouped {
        let k = group.len() as f64;
        let auroc_mean = group.iter().map(|e| e.metrics.auroc).sum::<f64>() / k;
        let auroc_var = group
            .iter()
            .map(|e| (e.metrics.auroc - auroc_mean).powi(2))
            .sum::<f64>()
            / ((group.len().saturating_sub(1)).max(1) as f64);
        let auprc_mean = group.iter().map(|e| e.metrics.auprc).sum::<f64>() / k;
        let ece_mean = group.iter().map(|e| e.metrics.ece).sum::<f64>() / k;
        let brier_mean = group.iter().map(|e| e.metrics.brier_score).sum::<f64>() / k;
        let p10_mean = group
            .iter()
            .map(|e| e.metrics.precision_at_budget_10pct)
            .sum::<f64>()
            / k;
        aggregates.push(ModelHoldoutAggregate {
            holdout_kind: group[0].holdout_kind,
            model_kind: kind,
            seeds_count: group.len(),
            auroc_mean,
            auroc_sd: auroc_var.sqrt(),
            auprc_mean,
            ece_mean,
            brier_mean,
            precision_10pct_mean: p10_mean,
        });
    }

    Ok(BenchmarkSuiteReport {
        sampling,
        seeds: cfg.seeds.clone(),
        entries,
        aggregates,
        best_model_for_inference: best_model.map(|(_, m)| m),
    })
}
