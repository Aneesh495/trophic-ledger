//! Spatial atlas grid indexing, biogeographic biome classification, sampling-effort
//! kernel density estimation, Moran's I spatial autocorrelation, and k-anonymity
//! sensitivity vault auditing.

pub mod biogeography;
pub mod effort_surface;
pub mod grid;
pub mod hotspot;
pub mod sensitivity_vault;

pub use biogeography::{classify_coordinate_biome, BiomePolygonBounds, BiogeographicRealmStats};
pub use effort_surface::{compute_effort_kde_surface, EffortSurfaceCell, EffortSurfaceSummary};
pub use grid::{
    compute_morans_i, haversine_km, DiscreteGridIndex, GridCellSummary,
};
pub use hotspot::{compute_getis_ord_hotspots, HotspotAnalysisReport, LocalHotspotCell};
pub use sensitivity_vault::{
    audit_spatial_k_anonymity, mask_sensitive_grid_batch, SensitivityAuditReport,
};
