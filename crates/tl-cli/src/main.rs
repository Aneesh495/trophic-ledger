mod commands;

use clap::{Parser, Subcommand};
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Parser)]
#[command(
    name = "trophic",
    version,
    about = "Trophic Ledger: auditable food web lab, relation predictor, and counterfactual atlas"
)]
struct Cli {
    /// Optional path to a versioned ConfigV1 JSON file.
    #[arg(long, global = true)]
    config: Option<PathBuf>,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Initialize a verified ledger corpus (synthetic multi-biome baseline and optional live GloBI/GBIF streams).
    Bootstrap {
        #[arg(long, default_value = "data/ledger")]
        out_dir: PathBuf,
        #[arg(long, default_value_t = false)]
        real: bool,
        #[arg(long, default_value_t = 18_000_000)]
        globi_bytes: u64,
        #[arg(long, default_value_t = 125_000)]
        globi_max_records: usize,
        #[arg(long, default_value = "local-dev")]
        source_revision: String,
    },
    /// Stream GloBI TSV/API or GBIF occurrences into an existing or new ledger.
    Ingest {
        #[arg(long, value_parser = ["globi-snapshot", "globi-api", "gbif"])]
        source: String,
        #[arg(long, default_value = "data/ledger")]
        ledger_dir: PathBuf,
        #[arg(long, default_value = "preysOn")]
        query: String,
        #[arg(long, default_value_t = 10_000_000)]
        max_bytes: u64,
        #[arg(long, default_value_t = 50_000)]
        max_records: usize,
    },
    /// Resolve a taxonomic name with optional historical year and kingdom disambiguation.
    Resolve {
        #[arg(long, default_value = "data/ledger")]
        ledger: PathBuf,
        #[arg(long)]
        name: String,
        #[arg(long)]
        year: Option<i32>,
        #[arg(long)]
        kingdom: Option<String>,
    },
    /// Compute food web metrics, fractional trophic levels with uncertainty, and oracle checks.
    Web {
        #[arg(long, default_value = "data/ledger")]
        ledger: PathBuf,
        #[arg(long)]
        biome: Option<String>,
        #[arg(long)]
        year_min: Option<i32>,
        #[arg(long)]
        year_max: Option<i32>,
        #[arg(long, default_value = "direct_feeding_only")]
        layer: String,
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Train and benchmark all relation predictors across >=3 seeds and holdout regimes.
    Train {
        #[arg(long, default_value = "data/ledger")]
        ledger: PathBuf,
        #[arg(long, default_value = "evidence/benchmark_report.json")]
        out: PathBuf,
    },
    /// Run counterfactual ecological scenarios across ATN and GLV dynamics.
    Scenario {
        #[arg(long, default_value = "data/ledger")]
        ledger: PathBuf,
        #[arg(long)]
        biome: Option<String>,
        #[arg(long)]
        remove: Option<String>,
        #[arg(long, allow_negative_numbers = true)]
        delta_celsius: Option<f64>,
        #[arg(long)]
        producer_scale: Option<f64>,
        #[arg(long, default_value = "evidence/scenario_report.json")]
        out: PathBuf,
    },
    /// Run the seeded end-to-end demonstration including conflicting-edge evidence & effort sweep.
    Demo {
        #[arg(long, default_value = "first-demo")]
        run_id: String,
        #[arg(long, default_value = "evidence/first-demo")]
        out_dir: PathBuf,
    },
    /// Generate the full Gate G01-G06 acceptance bundle from a verified ledger.
    Acceptance {
        #[arg(long)]
        ledger: Option<PathBuf>,
        #[arg(long, default_value = "evidence/acceptance")]
        out_dir: PathBuf,
        #[arg(long, default_value = "local-dev")]
        source_revision: String,
    },
    /// Independently verify an acceptance bundle's hashes, oracles, and provenance invariants.
    Verify {
        #[arg(long)]
        bundle: PathBuf,
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Run the 5 semantic negative controls with recomputed hashes against an acceptance bundle.
    NegControls {
        #[arg(long)]
        bundle: PathBuf,
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Serve the interactive Trophic Ledger Web Atlas UI and HTTP API.
    Serve {
        #[arg(long, default_value = "data/ledger")]
        ledger: PathBuf,
        #[arg(long, default_value = "web/dist")]
        web_dist: PathBuf,
        #[arg(long, default_value_t = 8765)]
        port: u16,
    },
    /// Export a food web to JSON, CSV, or GraphML.
    Export {
        #[arg(long, default_value = "data/ledger")]
        ledger: PathBuf,
        #[arg(long)]
        biome: Option<String>,
        #[arg(long, default_value = "json")]
        format: String,
        #[arg(long)]
        out: PathBuf,
    },
    /// Stage a complete release bundle with verified acceptance evidence and RELEASE_EVIDENCE.md.
    Release {
        #[arg(long)]
        tag: String,
        #[arg(long)]
        ledger: Option<PathBuf>,
        #[arg(long, default_value = "dist_pkg/release")]
        out_dir: PathBuf,
        #[arg(long, default_value = "release-build")]
        source_revision: String,
    },
    /// Solve Bayesian stable-isotope diet mixtures and export ModelHypothesis evidence.
    Isotopes {
        #[arg(long, default_value = "TL:Vulpes_vulpes")]
        consumer: String,
        #[arg(long, default_value_t = -25.1, allow_negative_numbers = true)]
        d13c: f64,
        #[arg(long, default_value_t = 8.05, allow_negative_numbers = true)]
        d15n: f64,
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Analyze spatial sampling hotspots (Getis-Ord Gi*) and k-anonymity sensitivity privacy.
    SpatialHotspots {
        #[arg(long, default_value = "data/ledger")]
        ledger: PathBuf,
        #[arg(long, default_value_t = 650.0)]
        bandwidth_km: f64,
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Detect epochal shifting-baseline beta diversity and phenological mismatch trends.
    Phenology {
        #[arg(long, default_value = "data/ledger")]
        ledger: PathBuf,
        #[arg(long, default_value = "forest")]
        biome: String,
        #[arg(long, default_value_t = 2005)]
        cutoff_year: i32,
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Solve steady-state Gauzens FluxWeb energy fluxes, Ulanowicz ENA indices, and keystoneness.
    Fluxweb {
        #[arg(long, default_value = "data/ledger")]
        ledger: PathBuf,
        #[arg(long)]
        biome: Option<String>,
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Run completeness, metadata coverage, and provenance isolation audit on a ledger.
    Audit {
        #[arg(long, default_value = "data/ledger")]
        ledger: PathBuf,
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Evaluate 3-node triad motif z-scores and structural controllability driver taxa.
    Motifs {
        #[arg(long, default_value = "data/ledger")]
        ledger: PathBuf,
        #[arg(long)]
        biome: Option<String>,
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Compute Levins dietary breadth, Pianka overlaps, and resource competition projection.
    Niche {
        #[arg(long, default_value = "data/ledger")]
        ledger: PathBuf,
        #[arg(long)]
        biome: Option<String>,
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Compare modern web body-mass spectrum against Quaternary baselines & defaunation cascades.
    Paleo {
        #[arg(long, default_value = "data/ledger")]
        ledger: PathBuf,
        #[arg(long)]
        biome: Option<String>,
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Compute Arnot-Gobas kinetic biomagnification and cross-web Trophic Magnification Factor (TMF).
    Tmf {
        #[arg(long, default_value = "data/ledger")]
        ledger: PathBuf,
        #[arg(long)]
        biome: Option<String>,
        #[arg(long, default_value = "mehg")]
        compound: String,
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Simulate Warren trophic prerequisite assembly order and compute Brandes centralities.
    Assembly {
        #[arg(long, default_value = "data/ledger")]
        ledger: PathBuf,
        #[arg(long)]
        biome: Option<String>,
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Evaluate Almeida-Neto NODF nestedness on food web incidence matrices.
    Nestedness {
        #[arg(long, default_value = "data/ledger")]
        ledger: PathBuf,
        #[arg(long)]
        biome: Option<String>,
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Compute Bluthgen bipartite specialization d' and vector-borne dilution effect R0.
    Parasite {
        #[arg(long, default_value = "data/ledger")]
        ledger: PathBuf,
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Run spatial reserve complementarity optimization and trophic viability assessment.
    Conservation {
        #[arg(long, default_value = "data/ledger")]
        ledger: PathBuf,
        #[arg(long)]
        biome: Option<String>,
        #[arg(long)]
        out: Option<PathBuf>,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match commands::dispatch(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            let payload = serde_json::json!({
                "status": "error",
                "code": err.code(),
                "message": err.to_string(),
            });
            eprintln!("{}", serde_json::to_string_pretty(&payload).unwrap_or_else(|_| err.to_string()));
            ExitCode::from(1)
        }
    }
}
