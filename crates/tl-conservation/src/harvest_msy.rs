use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use tl_types::taxonomy::TaxonId;
use tl_types::{LedgerError, LedgerResult};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HarvestCatchRecord {
    pub year: i32,
    pub taxon_id: TaxonId,
    pub trophic_level: f64,
    pub biomass_tonnes: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AnnualMtlPoint {
    pub year: i32,
    pub total_tonnes: f64,
    pub mean_trophic_level: f64,
    pub fib_index: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MultispeciesMtlReport {
    pub years_evaluated: usize,
    pub mtl_slope_per_decade: f64,
    pub net_mtl_shift: f64,
    pub fishing_down_detected: bool,
    pub annual_series: Vec<AnnualMtlPoint>,
}

/// Computes Pauly et al. (1998) biomass-weighted Mean Trophic Level (`MTL_y`) and Fishing-in-Balance
/// (`FiB`) index across annual harvest records to detect "fishing down the food web".
pub fn compute_pauly_mean_trophic_level(
    catches: &[HarvestCatchRecord],
    transfer_efficiency: f64,
) -> LedgerResult<MultispeciesMtlReport> {
    if catches.is_empty() {
        return Err(LedgerError::InvalidConfigValue {
            field: "catches".into(),
            reason: "cannot compute MTL on empty harvest log".into(),
        });
    }
    let te = transfer_efficiency.clamp(0.05, 0.25);
    let mut by_year: BTreeMap<i32, Vec<&HarvestCatchRecord>> = BTreeMap::new();
    for c in catches {
        by_year.entry(c.year).or_default().push(c);
    }

    let mut series = Vec::with_capacity(by_year.len());
    let mut base_y_te: Option<(f64, f64)> = None;

    for (yr, rows) in by_year {
        let tot: f64 = rows.iter().map(|r| r.biomass_tonnes.max(0.0)).sum();
        if tot <= 1e-9 {
            continue;
        }
        let mtl: f64 = rows
            .iter()
            .map(|r| r.trophic_level * r.biomass_tonnes.max(0.0))
            .sum::<f64>()
            / tot;
        let (y0, tl0) = *base_y_te.get_or_insert((tot, mtl));
        let fib = ((tot * (1.0 / te).powf(mtl)) / (y0 * (1.0 / te).powf(tl0)).max(1e-12)).log10();
        series.push(AnnualMtlPoint {
            year: yr,
            total_tonnes: tot,
            mean_trophic_level: mtl,
            fib_index: fib,
        });
    }

    if series.is_empty() {
        return Err(LedgerError::InvalidConfigValue {
            field: "catches".into(),
            reason: "all harvest rows had zero biomass".into(),
        });
    }

    let xs: Vec<f64> = series.iter().map(|p| p.year as f64).collect();
    let ys: Vec<f64> = series.iter().map(|p| p.mean_trophic_level).collect();
    let n = xs.len() as f64;
    let mx = xs.iter().sum::<f64>() / n;
    let my = ys.iter().sum::<f64>() / n;
    let sxx: f64 = xs.iter().map(|x| (x - mx).powi(2)).sum();
    let sxy: f64 = xs.iter().zip(&ys).map(|(x, y)| (x - mx) * (y - my)).sum();
    let slope_yr = if sxx > 1e-12 { sxy / sxx } else { 0.0 };
    let net_shift = series.last().unwrap().mean_trophic_level - series[0].mean_trophic_level;

    Ok(MultispeciesMtlReport {
        years_evaluated: series.len(),
        mtl_slope_per_decade: slope_yr * 10.0,
        net_mtl_shift: net_shift,
        fishing_down_detected: slope_yr * 10.0 < -0.05 && net_shift < -0.05,
        annual_series: series,
    })
}
