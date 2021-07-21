use crate::license::validate_source_license;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use tl_taxonomy::TaxonResolver;
use tl_types::geo::{Biome, GeneralizedLocation, SensitivityTier, SpatialCoordinate};
use tl_types::provenance::{EvidenceChannel, FeedingMethod};
use tl_types::units::{BiomassDensity, BiomassDensityUnit, TimestampUtc};
use tl_types::{
    sha256_bytes, IngestionConfig, InteractionKind, InteractionRecord, LedgerError, LedgerResult,
    LicenseKind, SourceMetadata, SurveyContext, SurveyMethod, SurveyObservation,
};

/// Metadata describing an external food-web interaction matrix or ecological survey time series.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SurveyDatasetDescriptor {
    pub source_id: String,
    pub dataset_name: String,
    pub doi: Option<String>,
    pub license: LicenseKind,
    pub biome: Biome,
    pub method: SurveyMethod,
    pub lat: f64,
    pub lon: f64,
}

/// Parses a long-form ecological food-web CSV (`consumer,resource,weight,year,feeding_method,effort_hours`)
/// such as Mangal / Web-of-Life exports while validating licenses and spatial sensitivity.
pub fn ingest_foodweb_edge_csv(
    csv_text: &str,
    desc: &SurveyDatasetDescriptor,
    cfg: &IngestionConfig,
    resolver: &mut TaxonResolver,
) -> LedgerResult<(Vec<InteractionRecord>, SourceMetadata)> {
    cfg.validate()?;
    let meta = SourceMetadata {
        source_id: desc.source_id.clone(),
        dataset_name: desc.dataset_name.clone(),
        source_url: desc
            .doi
            .as_ref()
            .map(|d| format!("https://doi.org/{}", d))
            .unwrap_or_else(|| "https://mangal.io".to_string()),
        doi: desc.doi.clone(),
        license: desc.license,
        retrieved_utc: "2026-12-23T00:00:00Z".to_string(),
        source_revision: "survey-csv-v1".to_string(),
        payload_sha256: Some(sha256_bytes(csv_text.as_bytes())),
    };
    validate_source_license(&meta, cfg)?;

    let mut lines = csv_text.lines().filter(|l| !l.trim().is_empty());
    let Some(header) = lines.next() else {
        return Ok((Vec::new(), meta));
    };
    let cols_map: BTreeMap<String, usize> = header
        .split(',')
        .enumerate()
        .map(|(i, c)| (c.trim().to_ascii_lowercase(), i))
        .collect();

    let mut records = Vec::new();
    for (idx, line) in lines.enumerate() {
        let fields: Vec<&str> = line.split(',').map(|s| s.trim()).collect();
        let cons = get_field(&fields, &cols_map, "consumer").unwrap_or("");
        let res = get_field(&fields, &cols_map, "resource").unwrap_or("");
        if cons.is_empty() || res.is_empty() {
            continue;
        }
        let cons_tid = resolver.ensure_taxon_from_path(cons, None, None, Some("species"))?;
        let res_tid = resolver.ensure_taxon_from_path(res, None, None, Some("species"))?;
        let weight: u64 = get_field(&fields, &cols_map, "weight")
            .and_then(|s| s.parse::<f64>().ok())
            .map(|w| w.round().max(1.0) as u64)
            .unwrap_or(1);
        let year_str = get_field(&fields, &cols_map, "year").unwrap_or("2015");
        let ts = TimestampUtc::parse_flexible(year_str)?;
        let effort_hours: f64 = get_field(&fields, &cols_map, "effort_hours")
            .and_then(|s| s.parse::<f64>().ok())
            .unwrap_or(10.0)
            .max(0.5);
        let method_raw = get_field(&fields, &cols_map, "feeding_method").unwrap_or("observation");
        let kind = InteractionKind::parse_globi(
            get_field(&fields, &cols_map, "interaction_type").unwrap_or("preysOn"),
        );
        let channel = kind.default_channel(Some(method_raw));
        let feeding_method = if channel == EvidenceChannel::DirectFeeding {
            Some(parse_feeding_method(method_raw))
        } else {
            None
        };

        let sensitive = resolver.snapshot().is_sensitive(&cons_tid)
            || resolver.snapshot().is_sensitive(&res_tid);
        let tier = if sensitive {
            SensitivityTier::Sensitive
        } else {
            SensitivityTier::Public
        };
        let coord = SpatialCoordinate::new(desc.lat, desc.lon, Some(100.0))?;
        let loc = GeneralizedLocation::from_coordinate(
            coord,
            tier,
            cfg.public_display_grid_deg,
            Some(desc.dataset_name.clone()),
        )?;

        let rec_seed = format!("{}|{}|{}|{}|{}", desc.source_id, cons_tid.as_str(), res_tid.as_str(), ts.year, idx);
        records.push(InteractionRecord {
            record_id: format!("MGL-{}", &sha256_bytes(rec_seed.as_bytes()).as_str()[..16]),
            source_id: desc.source_id.clone(),
            license: desc.license,
            source_taxon_raw: cons.to_string(),
            target_taxon_raw: res.to_string(),
            source_taxon_id: cons_tid,
            target_taxon_id: res_tid,
            interaction_kind: kind,
            channel,
            feeding_method,
            observed_count: weight,
            timestamp: Some(ts.clone()),
            survey: SurveyContext {
                survey_id: desc.source_id.clone(),
                survey_fold: format!("{}:{}:{}", desc.source_id, desc.biome.realm(), ts.decade()),
                method: desc.method,
                effort_hours,
                season: season_for_month(ts.month),
                biome: desc.biome,
                location: Some(loc),
            },
            citation: Some(desc.dataset_name.clone()),
            doi: desc.doi.clone(),
            is_hypothesis: false,
        });
    }
    Ok((records, meta))
}

/// Parses domain survey abundance/biomass time series CSV (`taxon,date,count,biomass,biomass_unit,effort_hours,season`)
/// normalizing units into canonical `g/m^2` and UTC timestamps.
pub fn ingest_survey_timeseries_csv(
    csv_text: &str,
    desc: &SurveyDatasetDescriptor,
    cfg: &IngestionConfig,
    resolver: &mut TaxonResolver,
) -> LedgerResult<Vec<SurveyObservation>> {
    cfg.validate()?;
    let meta = SourceMetadata {
        source_id: desc.source_id.clone(),
        dataset_name: desc.dataset_name.clone(),
        source_url: "https://trophic-ledger.local/survey".to_string(),
        doi: desc.doi.clone(),
        license: desc.license,
        retrieved_utc: "2026-12-23T00:00:00Z".to_string(),
        source_revision: "timeseries-v1".to_string(),
        payload_sha256: None,
    };
    validate_source_license(&meta, cfg)?;

    let mut lines = csv_text.lines().filter(|l| !l.trim().is_empty());
    let Some(header) = lines.next() else {
        return Ok(Vec::new());
    };
    let cols_map: BTreeMap<String, usize> = header
        .split(',')
        .enumerate()
        .map(|(i, c)| (c.trim().to_ascii_lowercase(), i))
        .collect();

    let mut out = Vec::new();
    for (idx, line) in lines.enumerate() {
        let fields: Vec<&str> = line.split(',').map(|s| s.trim()).collect();
        let taxon = get_field(&fields, &cols_map, "taxon").unwrap_or("");
        if taxon.is_empty() {
            continue;
        }
        let tid = resolver.ensure_taxon_from_path(taxon, None, None, Some("species"))?;
        let date_str = get_field(&fields, &cols_map, "date").unwrap_or("2015-06-01");
        let ts = TimestampUtc::parse_flexible(date_str)?;
        let count: u64 = get_field(&fields, &cols_map, "count")
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(1)
            .max(1);
        let biomass_g_m2 = match (
            get_field(&fields, &cols_map, "biomass").and_then(|s| s.parse::<f64>().ok()),
            get_field(&fields, &cols_map, "biomass_unit"),
        ) {
            (Some(val), Some(unit_raw)) => {
                let unit = match unit_raw.to_ascii_lowercase().as_str() {
                    "kg/ha" | "kg_ha" => BiomassDensityUnit::KilogramsPerHectare,
                    "mg/m2" | "mg_m2" => BiomassDensityUnit::MilligramsPerSqMeter,
                    "g/m2" | "g_m2" => BiomassDensityUnit::GramsPerSqMeter,
                    other => {
                        return Err(LedgerError::UnitConversionError {
                            unit: other.to_string(),
                            reason: "unsupported areal biomass unit".into(),
                        });
                    }
                };
                Some(BiomassDensity::from_unit(val, unit)?.as_g_m2())
            }
            (Some(val), None) => Some(BiomassDensity::from_unit(val, BiomassDensityUnit::GramsPerSqMeter)?.as_g_m2()),
            _ => None,
        };
        let effort_hours: f64 = get_field(&fields, &cols_map, "effort_hours")
            .and_then(|s| s.parse::<f64>().ok())
            .unwrap_or(8.0)
            .max(0.25);
        let season = get_field(&fields, &cols_map, "season")
            .map(|s| s.to_string())
            .unwrap_or_else(|| season_for_month(ts.month));

        let tier = if resolver.snapshot().is_sensitive(&tid) {
            SensitivityTier::Sensitive
        } else {
            SensitivityTier::Public
        };
        let coord = SpatialCoordinate::new(desc.lat, desc.lon, Some(100.0))?;
        let loc = GeneralizedLocation::from_coordinate(
            coord,
            tier,
            cfg.public_display_grid_deg,
            Some(desc.dataset_name.clone()),
        )?;

        let seed = format!("TS|{}|{}|{}|{}", desc.source_id, tid.as_str(), ts.iso_utc, idx);
        out.push(SurveyObservation {
            observation_id: format!("TS-{}", &sha256_bytes(seed.as_bytes()).as_str()[..14]),
            source_id: desc.source_id.clone(),
            license: desc.license,
            taxon_id: tid,
            taxon_raw: taxon.to_string(),
            individual_count: count,
            biomass_g_m2,
            timestamp: ts.clone(),
            survey: SurveyContext {
                survey_id: desc.source_id.clone(),
                survey_fold: format!("{}:{}:{}", desc.source_id, desc.biome.realm(), ts.decade()),
                method: desc.method,
                effort_hours,
                season,
                biome: desc.biome,
                location: Some(loc),
            },
        });
    }
    Ok(out)
}

fn get_field<'a>(fields: &[&'a str], map: &BTreeMap<String, usize>, key: &str) -> Option<&'a str> {
    map.get(key)
        .and_then(|&idx| fields.get(idx).copied())
        .filter(|s| !s.is_empty())
}

fn parse_feeding_method(raw: &str) -> FeedingMethod {
    let lower = raw.to_ascii_lowercase();
    if lower.contains("gut") {
        FeedingMethod::GutContent
    } else if lower.contains("isotope") {
        FeedingMethod::StableIsotope
    } else if lower.contains("dna") || lower.contains("meta") {
        FeedingMethod::DnaMetabarcoding
    } else if lower.contains("scat") || lower.contains("pellet") {
        FeedingMethod::ScatOrPellet
    } else if lower.contains("experiment") {
        FeedingMethod::ControlledExperiment
    } else {
        FeedingMethod::DirectObservation
    }
}

fn season_for_month(month: u32) -> String {
    match month {
        12 | 1 | 2 => "winter",
        3 | 4 | 5 => "spring",
        6 | 7 | 8 => "summer",
        _ => "autumn",
    }
    .to_string()
}
