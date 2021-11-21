use serde::{Deserialize, Serialize};
use tl_types::taxonomy::TaxonId;
use tl_types::{LedgerError, LedgerResult};

/// Paired fractional trophic level and measured/modeled tissue contaminant concentration.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TrophicResiduePoint {
    pub taxon_id: TaxonId,
    pub trophic_level: f64,
    pub concentration_ug_g: f64,
}

/// Fitted log-linear Trophic Magnification Factor (`log10 C = a + b * TL`, `TMF = 10^b`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TmfRegressionResult {
    pub compound_name: String,
    pub sample_size: usize,
    pub slope_b: f64,
    pub intercept_a: f64,
    pub tmf: f64,
    pub r_squared: f64,
    pub biomagnifying: bool,
}

/// Fits ordinary least squares regression of `log10(concentration)` on fractional trophic level
/// to quantify ecosystem-wide Trophic Magnification Factor (`TMF = 10^slope`).
pub fn fit_trophic_magnification_factor(
    compound_name: &str,
    points: &[TrophicResiduePoint],
) -> LedgerResult<TmfRegressionResult> {
    if points.len() < 3 {
        return Err(LedgerError::InvalidConfigValue {
            field: "points".into(),
            reason: "TMF regression requires at least 3 species points".into(),
        });
    }
    let xs: Vec<f64> = points.iter().map(|p| p.trophic_level).collect();
    let ys: Vec<f64> = points
        .iter()
        .map(|p| p.concentration_ug_g.max(1e-9).log10())
        .collect();
    let n = xs.len() as f64;
    let mx = xs.iter().sum::<f64>() / n;
    let my = ys.iter().sum::<f64>() / n;
    let sxx: f64 = xs.iter().map(|&x| (x - mx).powi(2)).sum();
    let syy: f64 = ys.iter().map(|&y| (y - my).powi(2)).sum();
    let sxy: f64 = xs.iter().zip(&ys).map(|(&x, &y)| (x - mx) * (y - my)).sum();

    let slope = if sxx > 1e-12 { sxy / sxx } else { 0.0 };
    let intercept = my - slope * mx;
    let tmf = 10.0_f64.powf(slope.clamp(-2.0, 2.0));
    let r2 = if sxx > 1e-12 && syy > 1e-12 {
        (sxy.powi(2) / (sxx * syy)).clamp(0.0, 1.0)
    } else {
        1.0
    };

    Ok(TmfRegressionResult {
        compound_name: compound_name.into(),
        sample_size: points.len(),
        slope_b: slope,
        intercept_a: intercept,
        tmf,
        r_squared: r2,
        biomagnifying: tmf > 1.0,
    })
}
