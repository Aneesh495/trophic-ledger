use serde::{Deserialize, Serialize};
use tl_types::{LedgerError, LedgerResult};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SizeSpectrumResult {
    pub bins_count: usize,
    pub log10_slope_b: f64,
    pub intercept: f64,
    pub r_squared: f64,
    pub exploitation_status: String,
}

/// Fits normalized abundance/biomass Sheldon size-spectrum slope `log10(N_i) = a + b * log10(M_i)`
/// across logarithmically spaced body-mass bins (`b ~ -1.0` equilibrium, steeper negative under heavy harvest).
pub fn fit_sheldon_size_spectrum(mass_biomass_pairs: &[(f64, f64)]) -> LedgerResult<SizeSpectrumResult> {
    let valid: Vec<(f64, f64)> = mass_biomass_pairs
        .iter()
        .filter(|&&(m, b)| m > 0.0 && b > 0.0)
        .map(|&(m, b)| (m.log10(), (b / m).log10()))
        .collect();
    if valid.len() < 3 {
        return Err(LedgerError::InvalidConfigValue {
            field: "size_spectrum".into(),
            reason: "at least 3 positive (mass, biomass) pairs required".into(),
        });
    }
    let n = valid.len() as f64;
    let mx = valid.iter().map(|p| p.0).sum::<f64>() / n;
    let my = valid.iter().map(|p| p.1).sum::<f64>() / n;
    let sxx: f64 = valid.iter().map(|p| (p.0 - mx).powi(2)).sum();
    let syy: f64 = valid.iter().map(|p| (p.1 - my).powi(2)).sum();
    let sxy: f64 = valid.iter().map(|p| (p.0 - mx) * (p.1 - my)).sum();

    let slope = if sxx > 1e-12 { sxy / sxx } else { -1.0 };
    let intercept = my - slope * mx;
    let r2 = if sxx > 1e-12 && syy > 1e-12 {
        (sxy.powi(2) / (sxx * syy)).clamp(0.0, 1.0)
    } else {
        1.0
    };
    let status = if slope < -1.15 {
        "steepened_size_selective_depletion"
    } else if slope <= -0.85 {
        "balanced_sheldon_equilibrium"
    } else {
        "top_heavy_subsidized_pyramid"
    }
    .into();

    Ok(SizeSpectrumResult {
        bins_count: valid.len(),
        log10_slope_b: slope,
        intercept,
        r_squared: r2,
        exploitation_status: status,
    })
}
