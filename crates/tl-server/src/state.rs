use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::path::PathBuf;
use tl_ingest::ShardedLedger;
use tl_predict::{run_full_benchmark_suite, BenchmarkSuiteReport, TrainedRelationModel};
use tl_scenarios::{compute_observation_gaps, ObservationGapCell};
use tl_types::{LedgerResult, ModelConfig};

/// Shared read/query state powering the Web Atlas HTTP API and export handlers.
#[derive(Debug, Clone)]
pub struct AtlasState {
    pub ledger: ShardedLedger,
    pub web_dist_dir: Option<PathBuf>,
    pub benchmark: BenchmarkSuiteReport,
    pub inference_model: Option<TrainedRelationModel>,
    pub observation_gaps: Vec<ObservationGapCell>,
    pub available_biomes: Vec<String>,
}

/// Request payload for `POST /api/scenarios/run`.
#[derive(Debug, Clone, Deserialize)]
pub struct ScenarioRunRequest {
    pub biome: Option<String>,
    pub intervention_type: String,
    pub target_taxon_id: Option<String>,
    pub capacity_scale: Option<f64>,
    pub delta_celsius: Option<f64>,
    pub bootstrap_replicates: Option<usize>,
}

/// Request payload for `POST /api/demonstration/run`.
#[derive(Debug, Clone, Deserialize)]
pub struct DemoRunRequest {
    pub consumer_taxon_id: Option<String>,
    pub resource_taxon_id: Option<String>,
}

/// Summary payload for `GET /api/atlas/summary`.
#[derive(Debug, Clone, Serialize)]
pub struct AtlasSummaryPayload {
    pub schema_version: String,
    pub corpus_summary: tl_ingest::CorpusSummary,
    pub available_biomes: Vec<String>,
    pub era_bounds: (i32, i32),
    pub edge_bundle_count: usize,
    pub taxon_count: usize,
}

impl AtlasState {
    /// Initializes server state from an existing verified `ShardedLedger`, fitting the
    /// multi-seed benchmark models once at startup for interactive queries.
    pub fn from_ledger(ledger: ShardedLedger, web_dist_dir: Option<PathBuf>) -> LedgerResult<Self> {
        let mcfg = ModelConfig {
            max_epochs: 40,
            ..Default::default()
        };
        let benchmark = run_full_benchmark_suite(&ledger, &mcfg)?;
        let inference_model = benchmark.best_model_for_inference.clone();
        let observation_gaps = compute_observation_gaps(&ledger)?;

        let mut biome_set = BTreeSet::new();
        for rec in &ledger.interactions {
            biome_set.insert(format!("{:?}", rec.survey.biome));
        }
        for obs in &ledger.observations {
            biome_set.insert(format!("{:?}", obs.survey.biome));
        }

        Ok(Self {
            ledger,
            web_dist_dir,
            benchmark,
            inference_model,
            observation_gaps,
            available_biomes: biome_set.into_iter().collect(),
        })
    }
}
