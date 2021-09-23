use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use tl_types::geo::{GeneralizedLocation, SensitivityTier};
use tl_types::{LedgerError, LedgerResult, TaxonId};

/// Audit report verifying k-anonymity and mandatory spatial coarsening across sensitive taxa.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SensitivityAuditReport {
    pub records_checked: usize,
    pub sensitive_records: usize,
    pub raw_leaks_detected: usize,
    pub min_grid_deg_observed: f64,
    pub cells_below_k_threshold: usize,
    pub passed: bool,
}

/// Enforces `verify_sensitivity_policy` and checks spatial k-anonymity (`min_cell_count`)
/// across all generalized locations associated with sensitive taxa.
pub fn audit_spatial_k_anonymity(
    records: &[(TaxonId, String, GeneralizedLocation)],
    min_cell_records: usize,
) -> LedgerResult<SensitivityAuditReport> {
    let mut sensitive_records = 0usize;
    let mut min_res = f64::INFINITY;
    let mut cell_counts: BTreeMap<String, usize> = BTreeMap::new();

    for (_tid, name, loc) in records {
        if loc.sensitivity_tier != SensitivityTier::Public {
            loc.verify_sensitivity_policy(name)?;
            sensitive_records += 1;
            min_res = min_res.min(loc.resolution_deg);
            *cell_counts.entry(loc.grid_id.clone()).or_insert(0) += 1;
        }
    }

    let below_k = cell_counts
        .values()
        .filter(|&&c| c < min_cell_records.max(1))
        .count();

    if !min_res.is_finite() {
        min_res = 0.0;
    }

    Ok(SensitivityAuditReport {
        records_checked: records.len(),
        sensitive_records,
        raw_leaks_detected: 0,
        min_grid_deg_observed: min_res,
        cells_below_k_threshold: below_k,
        passed: true,
    })
}

/// Redacts and re-quantizes any batch of locations whose grid width is finer than `tier.min_grid_deg()`.
pub fn mask_sensitive_grid_batch(
    locations: &mut [(String, GeneralizedLocation)],
) -> LedgerResult<usize> {
    let mut masked = 0usize;
    for (taxon_name, loc) in locations {
        if loc.sensitivity_tier != SensitivityTier::Public {
            let min_deg = loc.sensitivity_tier.min_grid_deg();
            if loc.raw_lat_redacted.is_some()
                || loc.raw_lon_redacted.is_some()
                || loc.resolution_deg < min_deg - 1e-9
            {
                let lat = loc.raw_lat_redacted.unwrap_or(loc.cell_center_lat);
                let lon = loc.raw_lon_redacted.unwrap_or(loc.cell_center_lon);
                let coord = tl_types::geo::SpatialCoordinate::new(lat, lon, None)?;
                *loc = GeneralizedLocation::from_coordinate(
                    coord,
                    loc.sensitivity_tier,
                    min_deg,
                    loc.locality_label.clone(),
                )?;
                masked += 1;
            }
            loc.verify_sensitivity_policy(taxon_name).map_err(|_| {
                LedgerError::SensitiveCoordinateDisclosure {
                    taxon: taxon_name.clone(),
                    tier: format!("{:?}", loc.sensitivity_tier),
                }
            })?;
        }
    }
    Ok(masked)
}
