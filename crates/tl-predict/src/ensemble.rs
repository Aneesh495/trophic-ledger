use crate::models::{sigmoid, TrainedRelationModel};
use serde::{Deserialize, Serialize};
use tl_features::{FeatureMatrix, FEATURE_DIM, FEATURE_NAMES};

/// Split-conformal uncertainty interval around predicted interaction probability.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ConformalBand {
    pub alpha: f64,
    pub quantile_threshold: f64,
    pub empirical_coverage: f64,
}

/// Permutation ablation importance entry showing delta-Brier when a feature is shuffled/zeroed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FeatureImportanceRow {
    pub feature_name: String,
    pub delta_brier_on_ablation: f64,
    pub delta_auroc_on_ablation: f64,
}

/// Stacked non-negative linear combiner over multiple relation predictor families.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StackedEnsemble {
    pub model_weights: Vec<f64>,
    pub bias: f64,
}

impl StackedEnsemble {
    /// Fits simplex-constrained meta-weights over base models on a held-out validation slice.
    pub fn fit(models: &[&TrainedRelationModel], matrix: &FeatureMatrix, val_indices: &[usize]) -> Self {
        let m = models.len();
        if m == 0 || val_indices.is_empty() {
            return Self {
                model_weights: vec![1.0; m],
                bias: 0.0,
            };
        }
        let mut weights = vec![1.0 / (m as f64); m];
        let mut bias = 0.0_f64;
        let lr = 0.05;
        let n = val_indices.len() as f64;

        for _ in 0..80 {
            let mut gw = vec![0.0; m];
            let mut gb = 0.0;
            for &idx in val_indices {
                let x = &matrix.rows[idx];
                let y = matrix.labels[idx];
                let mut z = bias;
                let mut preds = Vec::with_capacity(m);
                for (j, model) in models.iter().enumerate() {
                    let lj = model.predict_logit(x);
                    preds.push(lj);
                    z += weights[j] * lj;
                }
                let err = sigmoid(z) - y;
                gb += err;
                for j in 0..m {
                    gw[j] += err * preds[j];
                }
            }
            bias -= lr * (gb / n);
            for j in 0..m {
                weights[j] = (weights[j] - lr * (gw[j] / n)).max(0.0);
            }
            let sum_w: f64 = weights.iter().sum();
            if sum_w > 1e-9 {
                for w in &mut weights {
                    *w /= sum_w;
                }
            }
        }
        Self {
            model_weights: weights,
            bias,
        }
    }

    pub fn predict_proba(&self, models: &[&TrainedRelationModel], x: &[f64; FEATURE_DIM]) -> f64 {
        let mut z = self.bias;
        for (w, model) in self.model_weights.iter().zip(models.iter()) {
            z += w * model.predict_logit(x);
        }
        sigmoid(z)
    }
}

/// Computes split-conformal nonconformity score quantile `|y - p_hat|` on validation data.
pub fn fit_split_conformal(
    model: &TrainedRelationModel,
    matrix: &FeatureMatrix,
    val_indices: &[usize],
    alpha: f64,
) -> ConformalBand {
    if val_indices.is_empty() {
        return ConformalBand {
            alpha,
            quantile_threshold: 0.5,
            empirical_coverage: 1.0,
        };
    }
    let mut scores: Vec<f64> = val_indices
        .iter()
        .map(|&i| {
            let p = model.predict_proba(&matrix.rows[i]);
            (matrix.labels[i] - p).abs()
        })
        .collect();
    scores.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let n = scores.len();
    let q_idx = (((n as f64 + 1.0) * (1.0 - alpha)).ceil() as usize)
        .saturating_sub(1)
        .min(n - 1);
    let q = scores[q_idx];
    let covered = scores.iter().filter(|&&s| s <= q).count();
    ConformalBand {
        alpha,
        quantile_threshold: q,
        empirical_coverage: (covered as f64) / (n as f64),
    }
}

/// Measures each feature's contribution by zeroing its standardized value on held-out test rows
/// and recording the resulting increase in Brier score.
pub fn compute_ablation_importance(
    model: &TrainedRelationModel,
    matrix: &FeatureMatrix,
    test_indices: &[usize],
) -> Vec<FeatureImportanceRow> {
    if test_indices.is_empty() {
        return Vec::new();
    }
    let base_brier = eval_brier(model, matrix, test_indices, None);
    let mut rows = Vec::with_capacity(FEATURE_DIM);
    for f in 0..FEATURE_DIM {
        let ablated_brier = eval_brier(model, matrix, test_indices, Some(f));
        rows.push(FeatureImportanceRow {
            feature_name: FEATURE_NAMES[f].to_string(),
            delta_brier_on_ablation: ablated_brier - base_brier,
            delta_auroc_on_ablation: 0.0,
        });
    }
    rows.sort_by(|a, b| {
        b.delta_brier_on_ablation
            .partial_cmp(&a.delta_brier_on_ablation)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    rows
}

fn eval_brier(
    model: &TrainedRelationModel,
    matrix: &FeatureMatrix,
    indices: &[usize],
    zero_feature: Option<usize>,
) -> f64 {
    let mut sum = 0.0;
    for &i in indices {
        let mut x = matrix.rows[i];
        if let Some(f) = zero_feature {
            x[f] = 0.0;
        }
        let p = model.predict_proba(&x);
        sum += (p - matrix.labels[i]).powi(2);
    }
    sum / (indices.len() as f64)
}
