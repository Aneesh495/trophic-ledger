use rand::Rng;
use rand_chacha::rand_core::SeedableRng;
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};
use tl_types::{LedgerError, LedgerResult};

/// Monte Carlo statistical power estimate for detecting a true feeding edge against
/// observational sampling effort and background false co-occurrence noise.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DetectionPowerResult {
    pub survey_replicates: usize,
    pub encounter_rate_per_survey: f64,
    pub background_noise_rate: f64,
    pub alpha: f64,
    pub simulated_power: f64,
    pub false_discovery_risk: f64,
    pub recommended_min_surveys_for_80pct_power: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EffortPowerPoint {
    pub surveys: usize,
    pub power: f64,
    pub expected_true_detections: f64,
}

fn poisson_draw<R: Rng>(rng: &mut R, lambda: f64) -> usize {
    if lambda <= 0.0 {
        return 0;
    }
    if lambda < 30.0 {
        let l = (-lambda).exp();
        let mut k = 0usize;
        let mut p = 1.0;
        loop {
            k += 1;
            p *= rng.gen::<f64>();
            if p <= l {
                return k - 1;
            }
        }
    } else {
        let u1 = rng.gen::<f64>().clamp(1e-12, 1.0 - 1e-12);
        let u2 = rng.gen::<f64>();
        let z = (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos();
        (lambda + lambda.sqrt() * z).round().max(0.0) as usize
    }
}

/// Estimates statistical detection power `(1 - beta)` via Poisson observation simulation
/// across `n_mc` trials comparing true feeding rate against background noise under `alpha`.
pub fn estimate_detection_power(
    survey_replicates: usize,
    encounter_rate_per_survey: f64,
    background_noise_rate: f64,
    alpha: f64,
    seed: u64,
    n_mc: usize,
) -> LedgerResult<DetectionPowerResult> {
    if survey_replicates == 0 || encounter_rate_per_survey < 0.0 || background_noise_rate < 0.0 {
        return Err(LedgerError::InvalidConfigValue {
            field: "power_analysis".into(),
            reason: "replicates >= 1 and rates >= 0 required".into(),
        });
    }

    let trials = n_mc.max(250);
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let null_lambda = survey_replicates as f64 * background_noise_rate;
    let alt_lambda = survey_replicates as f64 * (background_noise_rate + encounter_rate_per_survey);

    let mut null_counts = Vec::with_capacity(trials);
    for _ in 0..trials {
        null_counts.push(poisson_draw(&mut rng, null_lambda));
    }
    null_counts.sort_unstable();
    let crit_idx = (((1.0 - alpha.clamp(0.001, 0.2)) * trials as f64).ceil() as usize).min(trials - 1);
    let threshold = null_counts[crit_idx].max(1);

    let mut detected = 0usize;
    let mut false_pos = 0usize;
    for _ in 0..trials {
        if poisson_draw(&mut rng, alt_lambda) > threshold {
            detected += 1;
        }
        if poisson_draw(&mut rng, null_lambda) > threshold {
            false_pos += 1;
        }
    }

    let power = detected as f64 / trials as f64;
    let fdr = false_pos as f64 / (detected + false_pos).max(1) as f64;

    // Closed-form normal approximation to suggest minimum surveys achieving 80% power
    let d = encounter_rate_per_survey.max(1e-4);
    let z_sum: f64 = 1.96 + 0.8416; // alpha=0.05 two-sided + 80% power
    let req = ((z_sum.powi(2) * (2.0 * background_noise_rate + d)) / d.powi(2)).ceil() as usize;

    Ok(DetectionPowerResult {
        survey_replicates,
        encounter_rate_per_survey,
        background_noise_rate,
        alpha,
        simulated_power: power,
        false_discovery_risk: fdr,
        recommended_min_surveys_for_80pct_power: req.max(1),
    })
}

/// Generates a monotone effort-vs-power curve across discrete survey sample sizes.
pub fn minimum_survey_effort_curve(
    encounter_rate_per_survey: f64,
    background_noise_rate: f64,
    survey_counts: &[usize],
    seed: u64,
) -> LedgerResult<Vec<EffortPowerPoint>> {
    let mut curve = Vec::with_capacity(survey_counts.len());
    for (idx, &n) in survey_counts.iter().enumerate() {
        let res = estimate_detection_power(
            n.max(1),
            encounter_rate_per_survey,
            background_noise_rate,
            0.05,
            seed.wrapping_add(idx as u64 * 37),
            400,
        )?;
        curve.push(EffortPowerPoint {
            surveys: n,
            power: res.simulated_power,
            expected_true_detections: n as f64 * encounter_rate_per_survey,
        });
    }
    Ok(curve)
}
