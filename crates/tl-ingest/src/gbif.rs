use crate::license::validate_source_license;
use serde::Deserialize;
use std::time::Duration;
use tl_taxonomy::TaxonResolver;
use tl_types::geo::{Biome, GeneralizedLocation, SensitivityTier, SpatialCoordinate};
use tl_types::units::TimestampUtc;
use tl_types::{
    sha256_bytes, IngestionConfig, LedgerError, LedgerResult, LicenseKind, SourceMetadata,
    SurveyContext, SurveyMethod, SurveyObservation,
};

pub const GBIF_OCCURRENCE_SEARCH_URL: &str = "https://api.gbif.org/v1/occurrence/search";

#[derive(Debug, Deserialize)]
struct GbifSearchResponse {
    results: Vec<GbifOccurrenceRaw>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct GbifOccurrenceRaw {
    key: Option<u64>,
    dataset_key: Option<String>,
    scientific_name: Option<String>,
    species: Option<String>,
    kingdom: Option<String>,
    basis_of_record: Option<String>,
    individual_count: Option<u64>,
    decimal_latitude: Option<f64>,
    decimal_longitude: Option<f64>,
    event_date: Option<String>,
    locality: Option<String>,
    license: Option<String>,
    iucn_red_list_category: Option<String>,
}

/// Fetches occurrence records for a taxon from the GBIF public API and enforces
/// license validation and sensitive-species coordinate aggregation.
pub fn fetch_gbif_occurrences(
    scientific_name: &str,
    limit: usize,
    cfg: &IngestionConfig,
    resolver: &mut TaxonResolver,
) -> LedgerResult<Vec<SurveyObservation>> {
    cfg.validate()?;
    let encoded = scientific_name.replace(' ', "%20");
    let url = format!(
        "{}?scientificName={}&hasCoordinate=true&limit={}",
        GBIF_OCCURRENCE_SEARCH_URL,
        encoded,
        limit.min(300)
    );
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(10))
        .timeout_read(Duration::from_secs(20))
        .build();
    let body = agent
        .get(&url)
        .call()
        .map_err(|e| LedgerError::StorageIoError {
            path: url.clone(),
            reason: e.to_string(),
        })?
        .into_string()
        .map_err(|e| LedgerError::StorageIoError {
            path: url.clone(),
            reason: e.to_string(),
        })?;
    parse_gbif_search_json(&body, cfg, resolver)
}

/// Parses a GBIF `/v1/occurrence/search` JSON response into verified `SurveyObservation` entries.
pub fn parse_gbif_search_json(
    raw_json: &str,
    cfg: &IngestionConfig,
    resolver: &mut TaxonResolver,
) -> LedgerResult<Vec<SurveyObservation>> {
    let parsed: GbifSearchResponse = serde_json::from_str(raw_json)?;
    let mut out = Vec::new();
    for row in parsed.results {
        let name = row
            .species
            .as_deref()
            .or(row.scientific_name.as_deref())
            .unwrap_or("")
            .trim();
        if name.is_empty() {
            continue;
        }
        let license = row
            .license
            .as_deref()
            .map(LicenseKind::parse)
            .unwrap_or(LicenseKind::CcBy);
        let dataset_key = row
            .dataset_key
            .clone()
            .unwrap_or_else(|| "gbif-unknown".to_string());
        let source_id = format!("gbif:{}", dataset_key);
        let meta = SourceMetadata {
            source_id: source_id.clone(),
            dataset_name: format!("GBIF Dataset {}", dataset_key),
            source_url: format!("https://www.gbif.org/dataset/{}", dataset_key),
            doi: None,
            license,
            retrieved_utc: "2026-12-23T00:00:00Z".to_string(),
            source_revision: "gbif-api-v1".to_string(),
            payload_sha256: None,
        };
        if validate_source_license(&meta, cfg).is_err() {
            continue;
        }

        let tid = resolver.ensure_taxon_from_path(
            name,
            None,
            row.kingdom.as_deref(),
            Some("species"),
        )?;

        let iucn = row.iucn_red_list_category.as_deref().unwrap_or("");
        let iucn_sensitive = matches!(iucn, "CR" | "EN" | "VU" | "NT");
        let sensitive = iucn_sensitive || resolver.snapshot().is_sensitive(&tid);
        if iucn_sensitive {
            resolver.snapshot_mut().mark_sensitive(tid.clone());
        }
        let tier = if matches!(iucn, "CR") {
            SensitivityTier::CriticallyProtected
        } else if sensitive {
            SensitivityTier::Sensitive
        } else {
            SensitivityTier::Public
        };

        let location = match (row.decimal_latitude, row.decimal_longitude) {
            (Some(lat), Some(lon)) => SpatialCoordinate::new(lat, lon, None)
                .ok()
                .and_then(|c| {
                    GeneralizedLocation::from_coordinate(
                        c,
                        tier,
                        cfg.public_display_grid_deg,
                        row.locality.clone(),
                    )
                    .ok()
                }),
            _ => None,
        };

        let timestamp = row
            .event_date
            .as_deref()
            .and_then(|d| TimestampUtc::parse_flexible(d).ok())
            .unwrap_or_else(|| TimestampUtc::parse_flexible("2020-01-01").unwrap());
        let mut biome = row
            .locality
            .as_deref()
            .map(Biome::classify_text)
            .unwrap_or(Biome::Unknown);
        if biome == Biome::Unknown {
            if let (Some(la), Some(lo)) = (row.decimal_latitude, row.decimal_longitude) {
                biome = tl_spatial::classify_coordinate_biome(la, lo, row.kingdom.as_deref());
            }
        }
        let obs_key = row
            .key
            .map(|k| format!("GBIF-{}", k))
            .unwrap_or_else(|| {
                let s = format!("{}|{}|{}", source_id, tid.as_str(), timestamp.iso_utc);
                format!("GBIF-{}", &sha256_bytes(s.as_bytes()).as_str()[..14])
            });

        out.push(SurveyObservation {
            observation_id: obs_key,
            source_id: source_id.clone(),
            license,
            taxon_id: tid,
            taxon_raw: name.to_string(),
            individual_count: row.individual_count.unwrap_or(1).max(1),
            biomass_g_m2: None,
            timestamp: timestamp.clone(),
            survey: SurveyContext {
                survey_id: format!("gbif-ds-{}", dataset_key),
                survey_fold: format!("gbif:{}:{}", dataset_key, timestamp.decade()),
                method: row
                    .basis_of_record
                    .as_deref()
                    .map(SurveyMethod::parse)
                    .unwrap_or(SurveyMethod::VisualTransect),
                effort_hours: 1.0,
                season: match timestamp.month {
                    12 | 1 | 2 => "winter",
                    3 | 4 | 5 => "spring",
                    6 | 7 | 8 => "summer",
                    _ => "autumn",
                }
                .to_string(),
                biome,
                location,
            },
        });
    }
    Ok(out)
}
