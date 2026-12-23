use crate::error::{LedgerError, LedgerResult};
use serde::{Deserialize, Serialize};

/// Major ecological biome classification for survey stratification and holdouts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Biome {
    TerrestrialForest,
    TerrestrialGrassland,
    TerrestrialTundra,
    TerrestrialDesert,
    FreshwaterLake,
    FreshwaterRiver,
    MarinePelagic,
    MarineBenthic,
    CoastalEstuary,
    Unknown,
}

impl Biome {
    /// Classifies a biome from free-text locality/habitat metadata.
    pub fn classify_text(text: &str) -> Self {
        let lower = text.to_ascii_lowercase();
        if lower.contains("estuar") || lower.contains("mangrove") || lower.contains("intertidal") || lower.contains("salt marsh") {
            Self::CoastalEstuary
        } else if lower.contains("benthic") || lower.contains("coral") || lower.contains("reef") || lower.contains("seagrass") || lower.contains("kelp") {
            Self::MarineBenthic
        } else if lower.contains("marine") || lower.contains("ocean") || lower.contains("pelagic") || lower.contains("sea") || lower.contains("atlantic") || lower.contains("pacific") {
            Self::MarinePelagic
        } else if lower.contains("lake") || lower.contains("pond") || lower.contains("reservoir") || lower.contains("wetland") || lower.contains("marsh") {
            Self::FreshwaterLake
        } else if lower.contains("river") || lower.contains("stream") || lower.contains("creek") || lower.contains("freshwater") || lower.contains("watershed") {
            Self::FreshwaterRiver
        } else if lower.contains("tundra") || lower.contains("arctic") || lower.contains("alpine") || lower.contains("boreal") {
            Self::TerrestrialTundra
        } else if lower.contains("desert") || lower.contains("arid") || lower.contains("xeric") || lower.contains("shrubland") {
            Self::TerrestrialDesert
        } else if lower.contains("grassland") || lower.contains("savanna") || lower.contains("prairie") || lower.contains("steppe") || lower.contains("meadow") {
            Self::TerrestrialGrassland
        } else if lower.contains("forest") || lower.contains("woodland") || lower.contains("rainforest") || lower.contains("taiga") {
            Self::TerrestrialForest
        } else {
            Self::Unknown
        }
    }

    /// Coarse realm grouping used for geographic and ecological cross-realm holdouts.
    pub fn realm(self) -> &'static str {
        match self {
            Self::TerrestrialForest
            | Self::TerrestrialGrassland
            | Self::TerrestrialTundra
            | Self::TerrestrialDesert => "terrestrial",
            Self::FreshwaterLake | Self::FreshwaterRiver => "freshwater",
            Self::MarinePelagic | Self::MarineBenthic | Self::CoastalEstuary => "marine",
            Self::Unknown => "unknown",
        }
    }
}

/// GBIF-inspired species sensitivity tier governing spatial aggregation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SensitivityTier {
    Public,
    Elevated,
    Sensitive,
    CriticallyProtected,
}

impl SensitivityTier {
    /// Minimum grid cell size in degrees mandated when reporting maps or bundles.
    pub fn min_grid_deg(self) -> f64 {
        match self {
            Self::Public => 0.1,
            Self::Elevated => 0.5,
            Self::Sensitive => 1.0,
            Self::CriticallyProtected => 2.0,
        }
    }
}

/// Validated WGS-84 spatial coordinate prior to sensitivity generalization.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SpatialCoordinate {
    pub lat: f64,
    pub lon: f64,
    pub uncertainty_m: Option<f64>,
}

impl SpatialCoordinate {
    pub fn new(lat: f64, lon: f64, uncertainty_m: Option<f64>) -> LedgerResult<Self> {
        if !lat.is_finite() || !(-90.0..=90.0).contains(&lat) {
            return Err(LedgerError::InvalidConfigValue {
                field: "latitude".into(),
                reason: format!("latitude {} out of [-90, 90]", lat),
            });
        }
        if !lon.is_finite() || !(-180.0..=180.0).contains(&lon) {
            return Err(LedgerError::InvalidConfigValue {
                field: "longitude".into(),
                reason: format!("longitude {} out of [-180, 180]", lon),
            });
        }
        Ok(Self {
            lat,
            lon,
            uncertainty_m,
        })
    }
}

/// Spatial grid cell suitable for public atlas reporting without leaking exact coordinates.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GeneralizedLocation {
    pub grid_id: String,
    pub resolution_deg: f64,
    pub cell_center_lat: f64,
    pub cell_center_lon: f64,
    pub cell_area_km2: f64,
    pub generalized: bool,
    pub sensitivity_tier: SensitivityTier,
    pub raw_lat_redacted: Option<f64>,
    pub raw_lon_redacted: Option<f64>,
    pub locality_label: Option<String>,
}

impl GeneralizedLocation {
    /// Quantizes a raw coordinate into a deterministic latitude/longitude grid cell
    /// and strips raw point coordinates whenever `tier != SensitivityTier::Public`.
    pub fn from_coordinate(
        coord: SpatialCoordinate,
        tier: SensitivityTier,
        requested_grid_deg: f64,
        locality_label: Option<String>,
    ) -> LedgerResult<Self> {
        let res = requested_grid_deg.max(tier.min_grid_deg());
        if !res.is_finite() || res <= 0.0 {
            return Err(LedgerError::InvalidConfigValue {
                field: "grid_resolution_deg".into(),
                reason: "must be positive".into(),
            });
        }
        let lat_bin = (coord.lat / res).floor();
        let lon_bin = (coord.lon / res).floor();
        let center_lat = ((lat_bin + 0.5) * res).clamp(-89.9, 89.9);
        let center_lon = ((lon_bin + 0.5) * res).clamp(-179.9, 179.9);
        let km_per_deg_lat = 111.32;
        let km_per_deg_lon = 111.32 * (center_lat.to_radians().cos().abs().max(0.05));
        let area_km2 = (res * km_per_deg_lat) * (res * km_per_deg_lon);
        let generalized = tier != SensitivityTier::Public;
        let grid_id = format!("G{:.2}_{:.2}_{:.2}", res, center_lat, center_lon);
        let (raw_lat_redacted, raw_lon_redacted) = if generalized {
            (None, None)
        } else {
            (Some(coord.lat), Some(coord.lon))
        };
        Ok(Self {
            grid_id,
            resolution_deg: res,
            cell_center_lat: center_lat,
            cell_center_lon: center_lon,
            cell_area_km2: area_km2,
            generalized,
            sensitivity_tier: tier,
            raw_lat_redacted,
            raw_lon_redacted,
            locality_label,
        })
    }

    /// Rejects any record that exposes raw coordinates for a sensitive taxon or violates minimum grid size.
    pub fn verify_sensitivity_policy(&self, taxon_name: &str) -> LedgerResult<()> {
        if self.sensitivity_tier != SensitivityTier::Public {
            if self.raw_lat_redacted.is_some() || self.raw_lon_redacted.is_some() {
                return Err(LedgerError::SensitiveCoordinateDisclosure {
                    taxon: taxon_name.to_string(),
                    tier: format!("{:?}", self.sensitivity_tier),
                });
            }
            if !self.generalized || self.resolution_deg < self.sensitivity_tier.min_grid_deg() - 1e-9 {
                return Err(LedgerError::SensitiveCoordinateDisclosure {
                    taxon: taxon_name.to_string(),
                    tier: format!("{:?}", self.sensitivity_tier),
                });
            }
        }
        Ok(())
    }
}
