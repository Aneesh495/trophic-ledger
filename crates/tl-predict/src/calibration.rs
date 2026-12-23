use crate::models::sigmoid;
use serde::{Deserialize, Serialize};
use tl_features::{CandidatePair, PairLabel};

/// Platt logistic temperature/shift calibration fitted on held-out validation logits.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlattCalibrator {
    pub a: f64,
    pub b: f64,
}

impl PlattCalibrator {
    pub fn fit(logits: &[f64], labels: &[f64]) -> Self {
        if logits.len() < 4 {
            return Self { a: 1.0, b: 0.0 };
        }
        let mut a = 1.0_f64;
        let mut b = 0.0_f64;
        let lr = 0.05;
        let n = logits.len() as f64;
        for _ in 0..120 {
            let mut ga = 0.0;
            let mut gb = 0.0;
            for (&z, &y) in logits.iter().zip(labels.iter()) {
                let p = sigmoid(a * z + b);
                let err = p - y;
                ga += err * z;
                gb += err;
            }
            a -= lr * (ga / n + 0.01 * (a - 1.0));
            b -= lr * (gb / n + 0.01 * b);
            a = a.clamp(0.1, 5.0);
            b = b.clamp(-5.0, 5.0);
        }
        Self { a, b }
    }

    pub fn calibrate(&self, logit: f64) -> f64 {
        sigmoid(self.a * logit + self.b)
    }
}

/// Non-parametric Isotonic regression calibrator via Pool Adjacent Violators (PAVA).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IsotonicCalibrator {
    pub thresholds: Vec<f64>,
    pub values: Vec<f64>,
}

impl IsotonicCalibrator {
    pub fn fit(probs: &[f64], labels: &[f64]) -> Self {
        if probs.is_empty() {
            return Self {
                thresholds: vec![0.0, 1.0],
                values: vec![0.5, 0.5],
            };
        }
        let mut pairs: Vec<(f64, f64)> = probs.iter().copied().zip(labels.iter().copied()).collect();
        pairs.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));

        // Each block stores (sum_y, count, max_x)
        let mut blocks: Vec<(f64, usize, f64)> = pairs.into_iter().map(|(x, y)| (y, 1, x)).collect();
        loop {
            let mut merged = false;
            let mut i = 0;
            while i + 1 < blocks.len() {
                let m1 = blocks[i].0 / (blocks[i].1 as f64);
                let m2 = blocks[i + 1].0 / (blocks[i + 1].1 as f64);
                if m1 > m2 {
                    blocks[i].0 += blocks[i + 1].0;
                    blocks[i].1 += blocks[i + 1].1;
                    blocks[i].2 = blocks[i + 1].2;
                    blocks.remove(i + 1);
                    merged = true;
                } else {
                    i += 1;
                }
            }
            if !merged {
                break;
            }
        }
        let thresholds = blocks.iter().map(|b| b.2).collect();
        let values = blocks.iter().map(|b| b.0 / (b.1 as f64)).collect();
        Self { thresholds, values }
    }

    pub fn calibrate(&self, p: f64) -> f64 {
        for (i, &t) in self.thresholds.iter().enumerate() {
            if p <= t {
                return self.values[i];
            }
        }
        *self.values.last().unwrap_or(&p)
    }
}

/// Single bin in a reliability calibration diagram.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CalibrationBin {
    pub bin_index: usize,
    pub count: usize,
    pub mean_predicted: f64,
    pub empirical_positive_rate: f64,
}

/// Stratified error breakdown by consumer species observation coverage.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CoverageBucketMetrics {
    pub bucket_name: String,
    pub count: usize,
    pub positive_count: usize,
    pub brier_score: f64,
    pub recall_at_05: f64,
}

/// Complete held-out prediction and calibration evaluation report for Gate G03.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EvaluationMetrics {
    pub test_count: usize,
    pub positive_count: usize,
    pub measured_neg_count: usize,
    pub unlabeled_count: usize,
    pub auroc: f64,
    pub auprc: f64,
    pub brier_score: f64,
    pub ece: f64,
    pub log_loss: f64,
    pub precision_at_budget_10pct: f64,
    pub recall_at_budget_10pct: f64,
    pub precision_at_budget_25pct: f64,
    pub recall_at_budget_25pct: f64,
    pub measured_neg_fpr_at_05: f64,
    pub unlabeled_mean_prob: f64,
    pub reliability_bins: Vec<CalibrationBin>,
    pub by_species_coverage: Vec<CoverageBucketMetrics>,
}

/// Evaluates calibrated probabilities against true positives, measured negative controls,
/// and unlabeled background pairs, including coverage-stratified failure diagnostics.
pub fn evaluate_predictions(
    probs: &[f64],
    pairs: &[CandidatePair],
    test_indices: &[usize],
    n_bins: usize,
) -> EvaluationMetrics {
    let n = test_indices.len();
    if n == 0 {
        return EvaluationMetrics {
            test_count: 0,
            positive_count: 0,
            measured_neg_count: 0,
            unlabeled_count: 0,
            auroc: 0.5,
            auprc: 0.0,
            brier_score: 0.0,
            ece: 0.0,
            log_loss: 0.0,
            precision_at_budget_10pct: 0.0,
            recall_at_budget_10pct: 0.0,
            precision_at_budget_25pct: 0.0,
            recall_at_budget_25pct: 0.0,
            measured_neg_fpr_at_05: 0.0,
            unlabeled_mean_prob: 0.0,
            reliability_bins: Vec::new(),
            by_species_coverage: Vec::new(),
        };
    }

    let mut items: Vec<(f64, f64, &CandidatePair)> = test_indices
        .iter()
        .enumerate()
        .map(|(pos, &idx)| {
            let p = probs[pos].clamp(1e-7, 1.0 - 1e-7);
            let y = pairs[idx].label.binary_target();
            (p, y, &pairs[idx])
        })
        .collect();

    let pos_cnt = items.iter().filter(|(_, y, _)| *y > 0.5).count();
    let meas_cnt = items
        .iter()
        .filter(|(_, _, cp)| cp.label == PairLabel::MeasuredNegativeControl)
        .count();
    let unlab_cnt = items
        .iter()
        .filter(|(_, _, cp)| cp.label == PairLabel::UnlabeledBackground)
        .count();

    let brier = items
        .iter()
        .map(|(p, y, _)| (p - y).powi(2))
        .sum::<f64>()
        / (n as f64);
    let log_loss = items
        .iter()
        .map(|(p, y, _)| -y * p.ln() - (1.0 - y) * (1.0 - p).ln())
        .sum::<f64>()
        / (n as f64);

    let meas_fp = items
        .iter()
        .filter(|(p, _, cp)| cp.label == PairLabel::MeasuredNegativeControl && *p >= 0.5)
        .count();
    let measured_neg_fpr = if meas_cnt > 0 {
        (meas_fp as f64) / (meas_cnt as f64)
    } else {
        0.0
    };
    let unlabeled_mean_prob = if unlab_cnt > 0 {
        items
            .iter()
            .filter(|(_, _, cp)| cp.label == PairLabel::UnlabeledBackground)
            .map(|(p, _, _)| *p)
            .sum::<f64>()
            / (unlab_cnt as f64)
    } else {
        0.0
    };

    // Sort descending for AUROC, AUPRC, and budget P@K/R@K
    items.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    let neg_cnt = n - pos_cnt;
    let auroc = compute_auroc(&items, pos_cnt, neg_cnt);
    let auprc = compute_auprc(&items, pos_cnt);
    let (p10, r10) = precision_recall_at_fraction(&items, 0.10, pos_cnt);
    let (p25, r25) = precision_recall_at_fraction(&items, 0.25, pos_cnt);

    // Reliability bins & ECE
    let bins_k = n_bins.max(5);
    let mut bin_sum_p = vec![0.0; bins_k];
    let mut bin_sum_y = vec![0.0; bins_k];
    let mut bin_cnt = vec![0usize; bins_k];
    for &(p, y, _) in &items {
        let b = ((p * (bins_k as f64)).floor() as usize).min(bins_k - 1);
        bin_sum_p[b] += p;
        bin_sum_y[b] += y;
        bin_cnt[b] += 1;
    }
    let mut ece = 0.0;
    let mut reliability_bins = Vec::new();
    for b in 0..bins_k {
        if bin_cnt[b] > 0 {
            let mp = bin_sum_p[b] / (bin_cnt[b] as f64);
            let emp = bin_sum_y[b] / (bin_cnt[b] as f64);
            ece += ((bin_cnt[b] as f64) / (n as f64)) * (mp - emp).abs();
            reliability_bins.push(CalibrationBin {
                bin_index: b,
                count: bin_cnt[b],
                mean_predicted: mp,
                empirical_positive_rate: emp,
            });
        }
    }

    // Coverage stratification (low <= 5 obs, medium 6..25 obs, high > 25 obs)
    let buckets = [
        ("low_coverage_<=5", 0u64, 5u64),
        ("medium_coverage_6_25", 6u64, 25u64),
        ("high_coverage_>25", 26u64, u64::MAX),
    ];
    let mut by_species_coverage = Vec::new();
    for (name, lo, hi) in buckets {
        let sub: Vec<&(f64, f64, &CandidatePair)> = items
            .iter()
            .filter(|(_, _, cp)| cp.consumer_coverage_obs >= lo && cp.consumer_coverage_obs <= hi)
            .collect();
        if sub.is_empty() {
            continue;
        }
        let sub_pos = sub.iter().filter(|(_, y, _)| *y > 0.5).count();
        let sub_tp = sub
            .iter()
            .filter(|(p, y, _)| *y > 0.5 && *p >= 0.5)
            .count();
        let sub_brier = sub
            .iter()
            .map(|(p, y, _)| (p - y).powi(2))
            .sum::<f64>()
            / (sub.len() as f64);
        let sub_rec = if sub_pos > 0 {
            (sub_tp as f64) / (sub_pos as f64)
        } else {
            1.0
        };
        by_species_coverage.push(CoverageBucketMetrics {
            bucket_name: name.to_string(),
            count: sub.len(),
            positive_count: sub_pos,
            brier_score: sub_brier,
            recall_at_05: sub_rec,
        });
    }

    EvaluationMetrics {
        test_count: n,
        positive_count: pos_cnt,
        measured_neg_count: meas_cnt,
        unlabeled_count: unlab_cnt,
        auroc,
        auprc,
        brier_score: brier,
        ece,
        log_loss,
        precision_at_budget_10pct: p10,
        recall_at_budget_10pct: r10,
        precision_at_budget_25pct: p25,
        recall_at_budget_25pct: r25,
        measured_neg_fpr_at_05: measured_neg_fpr,
        unlabeled_mean_prob,
        reliability_bins,
        by_species_coverage,
    }
}

fn compute_auroc(sorted_desc: &[(f64, f64, &CandidatePair)], pos: usize, neg: usize) -> f64 {
    if pos == 0 || neg == 0 {
        return 0.5;
    }
    let mut tp = 0.0;
    let mut fp = 0.0;
    let mut prev_tpr = 0.0;
    let mut prev_fpr = 0.0;
    let mut area = 0.0;
    for &(_, y, _) in sorted_desc {
        if y > 0.5 {
            tp += 1.0;
        } else {
            fp += 1.0;
        }
        let tpr = tp / (pos as f64);
        let fpr = fp / (neg as f64);
        area += 0.5 * (fpr - prev_fpr) * (tpr + prev_tpr);
        prev_tpr = tpr;
        prev_fpr = fpr;
    }
    area
}

fn compute_auprc(sorted_desc: &[(f64, f64, &CandidatePair)], pos: usize) -> f64 {
    if pos == 0 {
        return 0.0;
    }
    let mut tp = 0.0;
    let mut ap = 0.0;
    for (idx, &(_, y, _)) in sorted_desc.iter().enumerate() {
        if y > 0.5 {
            tp += 1.0;
            ap += tp / ((idx + 1) as f64);
        }
    }
    ap / (pos as f64)
}

fn precision_recall_at_fraction(
    sorted_desc: &[(f64, f64, &CandidatePair)],
    frac: f64,
    pos: usize,
) -> (f64, f64) {
    let k = ((sorted_desc.len() as f64) * frac).ceil() as usize;
    let k = k.clamp(1, sorted_desc.len());
    let tp = sorted_desc
        .iter()
        .take(k)
        .filter(|(_, y, _)| *y > 0.5)
        .count();
    let p = (tp as f64) / (k as f64);
    let r = if pos > 0 {
        (tp as f64) / (pos as f64)
    } else {
        0.0
    };
    (p, r)
}
