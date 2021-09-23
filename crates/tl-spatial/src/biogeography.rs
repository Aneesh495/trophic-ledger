use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use tl_types::geo::Biome;

/// Coarse biogeographic bounding box used to classify coordinates when locality strings are absent.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BiomePolygonBounds {
    pub name: String,
    pub biome: Biome,
    pub lat_min: f64,
    pub lat_max: f64,
    pub lon_min: f64,
    pub lon_max: f64,
    pub priority: u8,
}

/// Summary of biogeographic realm coverage across ingested records.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BiogeographicRealmStats {
    pub total_classified: usize,
    pub by_biome: BTreeMap<String, usize>,
    pub by_realm: BTreeMap<String, usize>,
    pub latitude_band_counts: BTreeMap<String, usize>,
}

/// Built-in biogeographic bounding-region catalog covering major terrestrial, freshwater,
/// and marine ecological survey zones.
pub fn default_biogeographic_zones() -> Vec<BiomePolygonBounds> {
    vec![
        BiomePolygonBounds { name: "Arctic Tundra".into(), biome: Biome::TerrestrialTundra, lat_min: 65.0, lat_max: 85.0, lon_min: -170.0, lon_max: 170.0, priority: 3 },
        BiomePolygonBounds { name: "Monterey Kelp Shelf".into(), biome: Biome::MarineBenthic, lat_min: 32.0, lat_max: 39.0, lon_min: -125.0, lon_max: -118.0, priority: 4 },
        BiomePolygonBounds { name: "Chesapeake Estuary".into(), biome: Biome::CoastalEstuary, lat_min: 36.5, lat_max: 40.0, lon_min: -77.5, lon_max: -75.0, priority: 4 },
        BiomePolygonBounds { name: "Laurentian Great Lakes".into(), biome: Biome::FreshwaterLake, lat_min: 41.0, lat_max: 49.0, lon_min: -92.5, lon_max: -76.0, priority: 3 },
        BiomePolygonBounds { name: "Rocky Mountain Forest".into(), biome: Biome::TerrestrialForest, lat_min: 40.0, lat_max: 62.0, lon_min: -140.0, lon_max: -104.0, priority: 2 },
        BiomePolygonBounds { name: "Sonoran & Mojave Arid".into(), biome: Biome::TerrestrialDesert, lat_min: 26.0, lat_max: 36.0, lon_min: -118.0, lon_max: -105.0, priority: 3 },
        BiomePolygonBounds { name: "Great Plains Grassland".into(), biome: Biome::TerrestrialGrassland, lat_min: 32.0, lat_max: 52.0, lon_min: -105.0, lon_max: -93.0, priority: 2 },
        BiomePolygonBounds { name: "European Temperate Forest".into(), biome: Biome::TerrestrialForest, lat_min: 43.0, lat_max: 62.0, lon_min: -10.0, lon_max: 32.0, priority: 2 },
        BiomePolygonBounds { name: "North Atlantic Pelagic".into(), biome: Biome::MarinePelagic, lat_min: 35.0, lat_max: 65.0, lon_min: -72.0, lon_max: -12.0, priority: 1 },
        BiomePolygonBounds { name: "Tropical Amazon & Congo".into(), biome: Biome::TerrestrialForest, lat_min: -18.0, lat_max: 10.0, lon_min: -78.0, lon_max: 30.0, priority: 1 },
    ]
}

/// Classifies `(lat, lon)` into a coarse biome using prioritized biogeographic bounds
/// and latitudinal climatic zones when free-text locality metadata is missing.
pub fn classify_coordinate_biome(lat: f64, lon: f64, kingdom_hint: Option<&str>) -> Biome {
    let zones = default_biogeographic_zones();
    let mut best: Option<&BiomePolygonBounds> = None;
    for z in &zones {
        if lat >= z.lat_min && lat <= z.lat_max && lon >= z.lon_min && lon <= z.lon_max {
            if best.map(|b| z.priority > b.priority).unwrap_or(true) {
                best = Some(z);
            }
        }
    }
    if let Some(b) = best {
        return b.biome;
    }

    if let Some(k) = kingdom_hint {
        if k.eq_ignore_ascii_case("Chromista") {
            return Biome::MarineBenthic;
        }
    }

    let abs_lat = lat.abs();
    if abs_lat >= 64.0 {
        Biome::TerrestrialTundra
    } else if abs_lat <= 23.5 {
        Biome::TerrestrialForest
    } else {
        Biome::TerrestrialGrassland
    }
}

/// Summarizes spatial coordinates across biomes, coarse realms, and tropical/temperate/polar bands.
pub fn summarize_biogeographic_distribution(coords: &[(f64, f64, Biome)]) -> BiogeographicRealmStats {
    let mut by_biome = BTreeMap::new();
    let mut by_realm = BTreeMap::new();
    let mut latitude_band_counts = BTreeMap::new();

    for &(lat, _lon, biome) in coords {
        *by_biome.entry(format!("{:?}", biome)).or_insert(0) += 1;
        *by_realm.entry(biome.realm().to_string()).or_insert(0) += 1;
        let band = if lat.abs() < 23.5 {
            "tropical"
        } else if lat.abs() < 55.0 {
            "temperate"
        } else {
            "boreal_polar"
        };
        *latitude_band_counts.entry(band.to_string()).or_insert(0) += 1;
    }

    BiogeographicRealmStats {
        total_classified: coords.len(),
        by_biome,
        by_realm,
        latitude_band_counts,
    }
}
