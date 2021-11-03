use crate::license::{infer_globi_source_license, validate_source_license};
use flate2::read::GzDecoder;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::io::{BufRead, BufReader, Read};
use std::time::Duration;
use tl_taxonomy::{is_citation_or_url_noise, TaxonResolver};
use tl_types::geo::{Biome, GeneralizedLocation, SensitivityTier, SpatialCoordinate};
use tl_types::provenance::{EvidenceChannel, FeedingMethod};
use tl_types::units::TimestampUtc;
use tl_types::{
    sha256_bytes, IngestionConfig, InteractionKind, InteractionRecord, LedgerError, LedgerResult,
    ResourceBounds, SourceMetadata, SurveyContext, SurveyMethod,
};

pub const GLOBI_SNAPSHOT_TSV_GZ_URL: &str =
    "https://depot.globalbioticinteractions.org/snapshot/target/data/tsv/interactions.tsv.gz";
pub const GLOBI_API_INTERACTION_URL: &str = "https://api.globalbioticinteractions.org/interaction";

/// Counters recorded during GloBI ingestion for provenance and quality auditing.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GlobiIngestStats {
    pub rows_scanned: usize,
    pub rows_accepted: usize,
    pub rows_rejected_noise: usize,
    pub rows_rejected_license: usize,
    pub rows_rejected_parse: usize,
    pub bytes_read: u64,
}

/// Bounded streaming reader capping transfer bytes to respect resource limits.
struct BoundedReader<R: Read> {
    inner: R,
    read_bytes: u64,
    max_bytes: u64,
}

impl<R: Read> Read for BoundedReader<R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if self.read_bytes >= self.max_bytes {
            return Ok(0);
        }
        let remaining = (self.max_bytes - self.read_bytes) as usize;
        let to_read = buf.len().min(remaining);
        let n = self.inner.read(&mut buf[..to_read])?;
        self.read_bytes += n as u64;
        Ok(n)
    }
}

/// Streams a bounded prefix of GloBI's `interactions.tsv.gz` snapshot, decompressing on the fly
/// without writing huge temporary files to disk.
pub fn stream_globi_snapshot_prefix(
    max_compressed_bytes: u64,
    max_records: usize,
    cfg: &IngestionConfig,
    bounds: &ResourceBounds,
    resolver: &mut TaxonResolver,
) -> LedgerResult<(
    Vec<InteractionRecord>,
    BTreeMap<String, SourceMetadata>,
    GlobiIngestStats,
)> {
    cfg.validate()?;
    bounds.validate()?;
    let cap = max_compressed_bytes.min(bounds.max_transfer_bytes);
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(15))
        .timeout_read(Duration::from_secs(60))
        .build();
    let resp = agent
        .get(GLOBI_SNAPSHOT_TSV_GZ_URL)
        .call()
        .map_err(|e| LedgerError::StorageIoError {
            path: GLOBI_SNAPSHOT_TSV_GZ_URL.to_string(),
            reason: e.to_string(),
        })?;
    let reader = resp.into_reader();
    let bounded = BoundedReader {
        inner: reader,
        read_bytes: 0,
        max_bytes: cap,
    };
    let gz = GzDecoder::new(bounded);
    ingest_globi_tsv_reader(gz, max_records, cfg, resolver)
}

/// Parses GloBI TSV rows from any `Read` stream, enforcing taxon cleanup, license filtering,
/// channel separation, and sensitive-species spatial generalization.
pub fn ingest_globi_tsv_reader<R: Read>(
    reader: R,
    max_records: usize,
    cfg: &IngestionConfig,
    resolver: &mut TaxonResolver,
) -> LedgerResult<(
    Vec<InteractionRecord>,
    BTreeMap<String, SourceMetadata>,
    GlobiIngestStats,
)> {
    let mut buf_reader = BufReader::with_capacity(64 * 1024, reader);
    let mut header_line = String::new();
    let header_bytes = buf_reader
        .read_line(&mut header_line)
        .map_err(|e| LedgerError::StorageIoError {
            path: "globi_tsv_stream".into(),
            reason: e.to_string(),
        })?;
    if header_bytes == 0 {
        return Ok((Vec::new(), BTreeMap::new(), GlobiIngestStats::default()));
    }

    let col_idx = map_header_columns(&header_line);
    let mut records = Vec::new();
    let mut sources: BTreeMap<String, SourceMetadata> = BTreeMap::new();
    let mut stats = GlobiIngestStats {
        bytes_read: header_bytes as u64,
        ..Default::default()
    };

    let mut line = String::new();
    loop {
        if records.len() >= max_records {
            break;
        }
        line.clear();
        let n = match buf_reader.read_line(&mut line) {
            Ok(0) => break,
            Ok(n) => n,
            Err(_) => {
                // Bounded gzip stream truncation at EOF of prefix is expected
                break;
            }
        };
        stats.bytes_read += n as u64;
        stats.rows_scanned += 1;

        if line.len() > 16_384 {
            stats.rows_rejected_parse += 1;
            continue;
        }
        let cols: Vec<&str> = line.trim_end_matches(['\r', '\n']).split('\t').collect();
        let src_name = get_col(&cols, &col_idx, "sourceTaxonName");
        let tgt_name = get_col(&cols, &col_idx, "targetTaxonName");
        if src_name.is_empty()
            || tgt_name.is_empty()
            || (cfg.reject_url_taxon_tokens
                && (is_citation_or_url_noise(src_name) || is_citation_or_url_noise(tgt_name)))
        {
            stats.rows_rejected_noise += 1;
            continue;
        }

        let ns = get_col(&cols, &col_idx, "sourceNamespace");
        let source_id = if ns.is_empty() {
            "globi:unattributed".to_string()
        } else {
            format!("globi:{}", ns)
        };
        let citation = non_empty(get_col(&cols, &col_idx, "referenceCitation"))
            .or_else(|| non_empty(get_col(&cols, &col_idx, "sourceCitation")));
        let doi = non_empty(get_col(&cols, &col_idx, "referenceDoi"))
            .or_else(|| non_empty(get_col(&cols, &col_idx, "sourceDOI")));

        if !sources.contains_key(&source_id) {
            let license = infer_globi_source_license(ns, citation.as_deref());
            let meta = SourceMetadata {
                source_id: source_id.clone(),
                dataset_name: if ns.is_empty() {
                    "GloBI Snapshot".to_string()
                } else {
                    ns.to_string()
                },
                source_url: non_empty(get_col(&cols, &col_idx, "sourceArchiveURI"))
                    .unwrap_or_else(|| GLOBI_SNAPSHOT_TSV_GZ_URL.to_string()),
                doi: doi.clone(),
                license,
                retrieved_utc: "2026-12-23T00:00:00Z".to_string(),
                source_revision: "globi-snapshot".to_string(),
                payload_sha256: None,
            };
            if validate_source_license(&meta, cfg).is_err() {
                stats.rows_rejected_license += 1;
                continue;
            }
            sources.insert(source_id.clone(), meta);
        }

        let src_ext_id = non_empty(get_col(&cols, &col_idx, "sourceTaxonId"));
        let src_path = non_empty(get_col(&cols, &col_idx, "sourceTaxonPathNames"));
        let src_rank = non_empty(get_col(&cols, &col_idx, "sourceTaxonRank"));
        let Ok(src_tid) = resolver.ensure_taxon_from_path(
            src_name,
            src_ext_id.as_deref(),
            src_path.as_deref(),
            src_rank.as_deref(),
        ) else {
            stats.rows_rejected_noise += 1;
            continue;
        };

        let tgt_ext_id = non_empty(get_col(&cols, &col_idx, "targetTaxonId"));
        let tgt_path = non_empty(get_col(&cols, &col_idx, "targetTaxonPathNames"));
        let tgt_rank = non_empty(get_col(&cols, &col_idx, "targetTaxonRank"));
        let Ok(tgt_tid) = resolver.ensure_taxon_from_path(
            tgt_name,
            tgt_ext_id.as_deref(),
            tgt_path.as_deref(),
            tgt_rank.as_deref(),
        ) else {
            stats.rows_rejected_noise += 1;
            continue;
        };

        let kind = InteractionKind::parse_globi(get_col(&cols, &col_idx, "interactionTypeName"));
        let basis = non_empty(get_col(&cols, &col_idx, "sourceBasisOfRecordName"))
            .or_else(|| non_empty(get_col(&cols, &col_idx, "argumentTypeId")));
        let channel = kind.default_channel(basis.as_deref());
        let feeding_method = if channel == EvidenceChannel::DirectFeeding {
            Some(infer_feeding_method(basis.as_deref()))
        } else {
            None
        };

        let event_date = non_empty(get_col(&cols, &col_idx, "eventDate"));
        let timestamp = event_date
            .as_deref()
            .and_then(|d| TimestampUtc::parse_flexible(d).ok());

        let lat = non_empty(get_col(&cols, &col_idx, "decimalLatitude"))
            .and_then(|s| s.parse::<f64>().ok());
        let lon = non_empty(get_col(&cols, &col_idx, "decimalLongitude"))
            .and_then(|s| s.parse::<f64>().ok());

        let locality = non_empty(get_col(&cols, &col_idx, "localityName"));
        let mut biome = locality
            .as_deref()
            .map(Biome::classify_text)
            .unwrap_or(Biome::Unknown);
        if biome == Biome::Unknown {
            if let (Some(la), Some(lo)) = (lat, lon) {
                biome = tl_spatial::classify_coordinate_biome(la, lo, src_path.as_deref());
            }
        }

        let sensitive =
            resolver.snapshot().is_sensitive(&src_tid) || resolver.snapshot().is_sensitive(&tgt_tid);
        let tier = if sensitive {
            SensitivityTier::Sensitive
        } else {
            SensitivityTier::Public
        };

        let location = match (lat, lon) {
            (Some(la), Some(lo)) => SpatialCoordinate::new(la, lo, None)
                .ok()
                .and_then(|c| {
                    GeneralizedLocation::from_coordinate(
                        c,
                        tier,
                        cfg.public_display_grid_deg,
                        locality.clone(),
                    )
                    .ok()
                }),
            _ => None,
        };

        let method = basis
            .as_deref()
            .map(SurveyMethod::parse)
            .unwrap_or(SurveyMethod::Unknown);
        let season = timestamp
            .as_ref()
            .map(|t| season_from_month(t.month))
            .unwrap_or_else(|| "unspecified".to_string());
        let survey_fold = format!(
            "{}:{}:{}",
            source_id,
            biome.realm(),
            timestamp.as_ref().map(|t| t.decade()).unwrap_or(0)
        );

        let rec_seed = format!(
            "{}|{}|{}|{:?}|{}|{}",
            source_id,
            src_tid.as_str(),
            tgt_tid.as_str(),
            kind,
            timestamp.as_ref().map(|t| t.iso_utc.as_str()).unwrap_or(""),
            stats.rows_scanned
        );
        let record_id = format!("GLB-{}", &sha256_bytes(rec_seed.as_bytes()).as_str()[..16]);
        let license = sources.get(&source_id).map(|m| m.license).unwrap_or(tl_types::LicenseKind::CcBy);

        records.push(InteractionRecord {
            record_id,
            source_id,
            license,
            source_taxon_raw: src_name.to_string(),
            target_taxon_raw: tgt_name.to_string(),
            source_taxon_id: src_tid,
            target_taxon_id: tgt_tid,
            interaction_kind: kind,
            channel,
            feeding_method,
            observed_count: 1,
            timestamp,
            survey: SurveyContext {
                survey_id: format!("globi-survey-{}", ns),
                survey_fold,
                method,
                effort_hours: 1.0,
                season,
                biome,
                location,
            },
            citation,
            doi,
            is_hypothesis: false,
        });
        stats.rows_accepted += 1;
    }

    Ok((records, sources, stats))
}

/// Fetches targeted feeding interactions from the GloBI HTTP API (`api.globalbioticinteractions.org`)
/// across specific interaction types to ensure direct predation/consumption representation.
pub fn fetch_globi_api_interactions(
    interaction_type: &str,
    limit: usize,
    offset: usize,
    cfg: &IngestionConfig,
    resolver: &mut TaxonResolver,
) -> LedgerResult<Vec<InteractionRecord>> {
    cfg.validate()?;
    let url = format!(
        "{}?interactionType={}&limit={}&offset={}&type=csv",
        GLOBI_API_INTERACTION_URL,
        interaction_type,
        limit.min(1024),
        offset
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

    let mut lines = body.lines();
    let Some(_header) = lines.next() else {
        return Ok(Vec::new());
    };
    let mut out = Vec::new();
    for (idx, line) in lines.enumerate() {
        let fields = split_simple_csv_line(line);
        if fields.len() < 12 {
            continue;
        }
        let src_ext = &fields[0];
        let src_name = &fields[1];
        let src_path = &fields[2];
        let basis = &fields[8];
        let itype = &fields[9];
        let tgt_ext = &fields[10];
        let tgt_name = &fields[11];
        let tgt_path = fields.get(12).map(|s| s.as_str()).unwrap_or("");
        if is_citation_or_url_noise(src_name) || is_citation_or_url_noise(tgt_name) {
            continue;
        }
        let Ok(src_tid) = resolver.ensure_taxon_from_path(
            src_name,
            non_empty(src_ext).as_deref(),
            non_empty(src_path).as_deref(),
            None,
        ) else {
            continue;
        };
        let Ok(tgt_tid) = resolver.ensure_taxon_from_path(
            tgt_name,
            non_empty(tgt_ext).as_deref(),
            non_empty(tgt_path).as_deref(),
            None,
        ) else {
            continue;
        };
        let kind = InteractionKind::parse_globi(itype);
        let channel = kind.default_channel(non_empty(basis).as_deref());
        let lat = fields.get(19).and_then(|s| s.parse::<f64>().ok());
        let lon = fields.get(20).and_then(|s| s.parse::<f64>().ok());
        let study_title = fields.get(21).and_then(|s| non_empty(s));
        let sensitive =
            resolver.snapshot().is_sensitive(&src_tid) || resolver.snapshot().is_sensitive(&tgt_tid);
        let tier = if sensitive {
            SensitivityTier::Sensitive
        } else {
            SensitivityTier::Public
        };
        let location = match (lat, lon) {
            (Some(la), Some(lo)) => SpatialCoordinate::new(la, lo, None)
                .ok()
                .and_then(|c| {
                    GeneralizedLocation::from_coordinate(
                        c,
                        tier,
                        cfg.public_display_grid_deg,
                        None,
                    )
                    .ok()
                }),
            _ => None,
        };
        let seed = format!("globi-api|{}|{}|{}|{}", interaction_type, offset, idx, src_tid.as_str());
        let record_id = format!("GAPI-{}", &sha256_bytes(seed.as_bytes()).as_str()[..16]);

        out.push(InteractionRecord {
            record_id,
            source_id: format!("globi:api:{}", interaction_type),
            license: tl_types::LicenseKind::CcBy,
            source_taxon_raw: src_name.clone(),
            target_taxon_raw: tgt_name.clone(),
            source_taxon_id: src_tid,
            target_taxon_id: tgt_tid,
            interaction_kind: kind,
            channel,
            feeding_method: if channel == EvidenceChannel::DirectFeeding {
                Some(infer_feeding_method(non_empty(basis).as_deref()))
            } else {
                None
            },
            observed_count: 1,
            timestamp: None,
            survey: SurveyContext {
                survey_id: format!("globi-api-{}", interaction_type),
                survey_fold: format!("globi-api:{}:{}", interaction_type, offset / 1000),
                method: SurveyMethod::parse(basis),
                effort_hours: 1.0,
                season: "unspecified".to_string(),
                biome: Biome::Unknown,
                location,
            },
            citation: study_title,
            doi: None,
            is_hypothesis: false,
        });
    }
    Ok(out)
}

fn map_header_columns(header: &str) -> HashMap<String, usize> {
    header
        .trim_end_matches(['\r', '\n'])
        .split('\t')
        .enumerate()
        .map(|(i, name)| (name.trim().to_string(), i))
        .collect()
}

fn get_col<'a>(cols: &[&'a str], idx_map: &HashMap<String, usize>, key: &str) -> &'a str {
    idx_map
        .get(key)
        .and_then(|&i| cols.get(i).copied())
        .map(|s| s.trim())
        .unwrap_or("")
}

fn non_empty(s: &str) -> Option<String> {
    let t = s.trim();
    if t.is_empty() || t == "null" || t == "NA" {
        None
    } else {
        Some(t.to_string())
    }
}

fn infer_feeding_method(basis: Option<&str>) -> FeedingMethod {
    let Some(b) = basis else {
        return FeedingMethod::UnspecifiedField;
    };
    let lower = b.to_ascii_lowercase();
    if lower.contains("gut") || lower.contains("stomach") {
        FeedingMethod::GutContent
    } else if lower.contains("isotope") {
        FeedingMethod::StableIsotope
    } else if lower.contains("dna") || lower.contains("metabarcod") {
        FeedingMethod::DnaMetabarcoding
    } else if lower.contains("scat") || lower.contains("pellet") {
        FeedingMethod::ScatOrPellet
    } else if lower.contains("experiment") {
        FeedingMethod::ControlledExperiment
    } else if lower.contains("observation") || lower.contains("specimen") {
        FeedingMethod::DirectObservation
    } else {
        FeedingMethod::UnspecifiedField
    }
}

fn season_from_month(month: u32) -> String {
    match month {
        12 | 1 | 2 => "winter",
        3 | 4 | 5 => "spring",
        6 | 7 | 8 => "summer",
        _ => "autumn",
    }
    .to_string()
}

fn split_simple_csv_line(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '"' {
            if in_quotes && chars.peek() == Some(&'"') {
                cur.push('"');
                let _ = chars.next();
            } else {
                in_quotes = !in_quotes;
            }
        } else if c == ',' && !in_quotes {
            fields.push(std::mem::take(&mut cur));
        } else {
            cur.push(c);
        }
    }
    fields.push(cur);
    fields
}
