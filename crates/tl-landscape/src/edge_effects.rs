use serde::{Deserialize, Serialize};
use tl_types::{LedgerError, LedgerResult};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HabitatPatchGeometry {
    pub patch_id: String,
    pub area_ha: f64,
    pub perimeter_m: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PatchEdgeReport {
    pub patch_id: String,
    pub patton_shape_index: f64,
    pub core_area_ha: f64,
    pub core_fraction: f64,
    pub edge_depth_m: f64,
}

/// Computes Patton diversity/shape complexity index (`SI = P / (2 sqrt(pi A))`)
/// and residual microclimate core area excluding outer edge penetration belt `edge_depth_m`.
pub fn compute_core_interior_fraction(
    geom: &HabitatPatchGeometry,
    edge_depth_m: f64,
) -> LedgerResult<PatchEdgeReport> {
    if geom.area_ha <= 0.0 || geom.perimeter_m <= 0.0 || edge_depth_m < 0.0 {
        return Err(LedgerError::InvalidConfigValue {
            field: "patch_geometry".into(),
            reason: "positive area/perimeter and non-negative edge depth required".into(),
        });
    }
    let area_m2 = geom.area_ha * 10_000.0;
    let si = geom.perimeter_m / (2.0 * (std::f64::consts::PI * area_m2).sqrt());
    // Core approximation subtracting inward strip area bounded by exact disk/rectangle loss
    let edge_area_m2 = (geom.perimeter_m * edge_depth_m - std::f64::consts::PI * edge_depth_m.powi(2)).max(0.0);
    let core_m2 = (area_m2 - edge_area_m2).max(0.0);
    let core_ha = core_m2 / 10_000.0;

    Ok(PatchEdgeReport {
        patch_id: geom.patch_id.clone(),
        patton_shape_index: si,
        core_area_ha: core_ha,
        core_fraction: (core_m2 / area_m2).clamp(0.0, 1.0),
        edge_depth_m,
    })
}
