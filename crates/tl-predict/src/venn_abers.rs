use crate::calibration::IsotonicCalibrator;
use serde::{Deserialize, Serialize};
use tl_types::{LedgerError, LedgerResult};

/// Inductive Venn-Abers multiprobability prediction interval (`[p0, p1]`) with valid finite-sample calibration.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VennAbersInterval {
    pub raw_score: f64,
    pub lower_probability_p0: f64,
    pub upper_probability_p1: f64,
    pub minimax_probability: f64,
    pub epistemic_width: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VennAbersCalibrationReport {
    pub calibration_size: usize,
    pub test_size: usize,
    pub mean_interval_width: f64,
    pub empirical_accuracy_minimax: f64,
    pub mean_brier_minimax: f64,
    pub sample_intervals: Vec<VennAbersInterval>,
}

/// Evaluates inductive Venn-Abers probability intervals by fitting two counterfactual isotonic
/// regressions per test score (appending `(s, 0)` vs `(s, 1)` to calibration pairs).
pub fn compute_venn_abers_intervals(
    calib_scores: &[f64],
    calib_labels: &[u8],
    test_scores: &[f64],
    test_labels: &[u8],
) -> LedgerResult<VennAbersCalibrationReport> {
    if calib_scores.len() != calib_labels.len() || calib_scores.len() < 10 {
        return Err(LedgerError::InvalidConfigValue {
            field: "calibration_set".into(),
            reason: "Venn-Abers requires paired calibration scores/labels with n >= 10".into(),
        });
    }
    if test_scores.len() != test_labels.len() || test_scores.is_empty() {
        return Err(LedgerError::InvalidConfigValue {
            field: "test_set".into(),
            reason: "Venn-Abers requires non-empty paired test scores/labels".into(),
        });
    }

    let mut intervals = Vec::with_capacity(test_scores.len());
    let mut brier_sum = 0.0;
    let mut width_sum = 0.0;
    let mut correct = 0usize;

    let base_y: Vec<f64> = calib_labels.iter().map(|&v| v as f64).collect();
    let cap = test_scores.len().min(300);
    for idx in 0..cap {
        let s = test_scores[idx];
        let y = test_labels[idx] as f64;

        let mut s0 = calib_scores.to_vec();
        let mut y0 = base_y.clone();
        s0.push(s);
        y0.push(0.0);
        let cal0 = IsotonicCalibrator::fit(&s0, &y0);
        let p0 = cal0.calibrate(s);

        let mut s1 = calib_scores.to_vec();
        let mut y1 = base_y.clone();
        s1.push(s);
        y1.push(1.0);
        let cal1 = IsotonicCalibrator::fit(&s1, &y1);
        let p1 = cal1.calibrate(s);

        let lo: f64 = p0.min(p1).clamp(0.0, 1.0);
        let hi: f64 = p0.max(p1).clamp(0.0, 1.0);
        // Log-loss minimax probability p = p1 / (1 - p0 + p1) (Vovk & Petej 2014)
        let denom: f64 = (1.0 - lo + hi).max(1e-12);
        let minimax: f64 = (hi / denom).clamp(0.0, 1.0);
        let width: f64 = (hi - lo).max(0.0);

        width_sum += width;
        brier_sum += (minimax - y).powi(2);
        if (minimax >= 0.5) == (test_labels[idx] == 1) {
            correct += 1;
        }

        if idx < 25 {
            intervals.push(VennAbersInterval {
                raw_score: s,
                lower_probability_p0: lo,
                upper_probability_p1: hi,
                minimax_probability: minimax,
                epistemic_width: width,
            });
        }
    }

    Ok(VennAbersCalibrationReport {
        calibration_size: calib_scores.len(),
        test_size: cap,
        mean_interval_width: width_sum / cap as f64,
        empirical_accuracy_minimax: correct as f64 / cap as f64,
        mean_brier_minimax: brier_sum / cap as f64,
        sample_intervals: intervals,
    })
}
