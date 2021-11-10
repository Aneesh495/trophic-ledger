export interface CorpusSummary {
  total_interactions: number;
  total_observations: number;
  distinct_taxa: number;
  distinct_sources: number;
  sensitive_taxa_count: number;
  by_channel: Record<string, number>;
  by_biome: Record<string, number>;
  by_interaction_kind: Record<string, number>;
  by_decade: Record<string, number>;
  by_license: Record<string, number>;
  total_disk_bytes: number;
}

export interface AtlasSummary {
  schema_version: string;
  corpus_summary: CorpusSummary;
  available_biomes: string[];
  era_bounds: [number, number];
  edge_bundle_count: number;
  taxon_count: number;
}

export interface WebNode {
  index: number;
  taxon_id: string;
  accepted_name: string;
  guild: string;
  body_mass_g: number;
  sensitive: boolean;
  isolated: boolean;
  observation_count: number;
  mean_biomass_g_m2: number;
}

export interface WebEdge {
  consumer_idx: number;
  resource_idx: number;
  consumer_id: string;
  resource_id: string;
  weight: number;
  weight_sd: number;
  feeding_records: number;
  citation_records: number;
  co_occurrence_records: number;
  hypothesis_probability: number | null;
}

export interface TrophicLevelEstimate {
  node_index: number;
  taxon_id: string;
  accepted_name: string;
  point_tl: number;
  mc_mean_tl: number;
  mc_sd_tl: number;
  ci95_low: number;
  ci95_high: number;
  is_basal: boolean;
  is_isolated: boolean;
}

export interface WebMetrics {
  species_count: number;
  link_count: number;
  isolated_species_count: number;
  basal_species_count: number;
  top_predator_count: number;
  directed_connectance: number;
  loopless_connectance: number;
  linkage_density: number;
  mean_trophic_level: number;
  max_trophic_level: number;
  mean_omnivory_index: number;
  modularity_q: number;
  community_count: number;
  generality_sd: number;
  vulnerability_sd: number;
}

export interface WebGraphPayload {
  label: string;
  metrics: WebMetrics;
  trophic_levels: TrophicLevelEstimate[];
  nodes: WebNode[];
  edges: WebEdge[];
}

export interface TaxonTreeNode {
  label: string;
  rank: string;
  taxon_id: string | null;
  interaction_count: number;
  sensitive: boolean;
  children: TaxonTreeNode[];
}

export interface ResolutionOutcome {
  query_name: string;
  query_year: number | null;
  resolved_taxon_id: string | null;
  accepted_name: string | null;
  resolved_rank: string;
  confidence: number;
  flags: string[];
  candidate_ids: string[];
  resolver_version: string;
}

export interface ObservationGapCell {
  grid_id: string;
  biome: string;
  center_lat: number;
  center_lon: number;
  resolution_deg: number;
  generalized_for_sensitivity: boolean;
  observation_count: number;
  direct_feeding_count: number;
  citation_only_count: number;
  co_occurrence_only_count: number;
  gap_priority_score: number;
}

export interface ProvenanceStamp {
  record_id: string;
  source_id: string;
  license: string;
  channel: string;
  feeding_method: string | null;
  citation: string | null;
  doi: string | null;
  recorded_year: number | null;
  weight: number;
  is_hypothesis: boolean;
}

export interface EvidenceEdgeBundle {
  edge_id: string;
  source_taxon_id: string;
  target_taxon_id: string;
  feeding_evidence: ProvenanceStamp[];
  co_occurrence_evidence: ProvenanceStamp[];
  literature_citations: ProvenanceStamp[];
  model_hypotheses: ProvenanceStamp[];
  feeding_support_score: number;
  co_occurrence_score: number;
  citation_score: number;
  hypothesis_probability: number | null;
}

export interface EdgeAttributionPayload {
  bundle: EvidenceEdgeBundle;
  calibrated_probability: number | null;
  feature_attributions: [string, number][];
}

export interface ScenarioOutcome {
  intervention_name: string;
  parameter_family: string;
  dynamics_family: string;
  baseline_surviving: number;
  scenario_surviving: number;
  baseline_total_biomass: number;
  scenario_total_biomass: number;
  relative_total_biomass_change: number;
  stability: {
    spectral_abscissa: number;
    is_locally_stable: boolean;
    resilience_rate: number;
  };
  bootstrap: {
    replicates: number;
    surviving_mean: number;
    surviving_ci95_low: number;
    surviving_ci95_high: number;
    total_biomass_mean: number;
    total_biomass_sd: number;
  };
  contrary_or_null_outcome: boolean;
  interpretation_note: string;
}

export interface CounterfactualCampaignReport {
  web_label: string;
  outcomes: ScenarioOutcome[];
  contrary_outcomes_preserved: number;
}

export interface PortfolioDemonstrationReceipt {
  edge_id: string;
  direct_feeding_count: number;
  co_occurrence_count: number;
  literature_citation_count: number;
  feeding_support_score: number;
  co_occurrence_score: number;
  citation_score: number;
  conflict_summary: string;
  effort_sweep: {
    effort_multiplier: number;
    calibrated_probability: number;
    logit: number;
    top_attributions: [string, number][];
  }[];
  removal_projections: {
    scenario_name: string;
    dynamics_family: string;
    surviving_species: number;
    total_biomass_g_m2: number;
    target_prey_biomass_g_m2: number;
    predator_biomass_g_m2: number;
    spectral_abscissa: number;
  }[];
  receipt_sha256: string | null;
}

export interface ModelAggregate {
  holdout_kind: string;
  model_kind: string;
  seeds_count: number;
  auroc_mean: number;
  auroc_sd: number;
  auprc_mean: number;
  ece_mean: number;
  brier_mean: number;
  precision_10pct_mean: number;
}

export interface BenchmarkSummaryPayload {
  seeds: number[];
  aggregates: ModelAggregate[];
  entries: {
    holdout_kind: string;
    model_kind: string;
    seed: number;
    metrics: {
      auroc: number;
      ece: number;
      brier_score: number;
      precision_at_budget_10pct: number;
      recall_at_budget_10pct: number;
      measured_neg_fpr_at_05: number;
      reliability_bins: {
        bin_index: number;
        count: number;
        mean_predicted: number;
        empirical_positive_rate: number;
      }[];
      by_species_coverage: {
        bucket_name: string;
        count: number;
        positive_count: number;
        brier_score: number;
        recall_at_05: number;
      }[];
    };
  }[];
}

export interface SpatialHotspotsPayload {
  cell_count: number;
  hotspots: {
    bandwidth_km: number;
    cell_count: number;
    global_mean: number;
    global_sd: number;
    hot_spot_count: number;
    cold_spot_count: number;
    cells: {
      cell_key: string;
      lat_deg: number;
      lon_deg: number;
      observed_value: number;
      gi_star_z: number;
      regime: string;
      taxon_richness: number;
    }[];
  } | null;
  effort_surface: {
    cell_count: number;
    bandwidth_km: number;
    gini_inequality: number;
    max_density: number;
    cells: {
      grid_id: string;
      center_lat: number;
      center_lon: number;
      smoothed_effort_density: number;
      relative_sampling_completeness: number;
      is_under_sampled_gap: boolean;
    }[];
  } | null;
}

export interface IsotopeSolvePayload {
  posterior: {
    consumer_taxon_id: string;
    observed_d13c: number;
    observed_d15n: number;
    predicted_d13c: number;
    predicted_d15n: number;
    mahalanobis_residual: number;
    max_rhat: number;
    acceptance_rate: number;
    posterior_draws_kept: number;
    fractions: {
      prey_taxon_id: string;
      prey_label: string;
      mean: number;
      sd: number;
      median: number;
      q025: number;
      q975: number;
      gelman_rubin_rhat: number;
    }[];
  };
  layman_niche: {
    taxon_count: number;
    nitrogen_range_nr: number;
    carbon_range_cr: number;
    convex_hull_area_ta: number;
    centroid_distance_cd: number;
    mean_nearest_neighbor_dist_mnnd: number;
    sd_nearest_neighbor_dist_sdnnd: number;
  };
  provenance_bridge: {
    provenance_note: string;
    hypothesis_edges: {
      hypothesis_id: string;
      source_taxon_id: string;
      target_taxon_id: string;
      calibrated_probability: number;
      rationale: string;
    }[];
  };
}

export interface TimeseriesMismatchPayload {
  epoch_shift: {
    biome: string;
    cutoff_year: number;
    historical_interactions: number;
    contemporary_interactions: number;
    taxon_beta: {
      shared_items: number;
      epoch_a_unique: number;
      epoch_b_unique: number;
      beta_sorensen: number;
      beta_sim_turnover: number;
      beta_sne_nestedness: number;
    };
    edge_beta: {
      shared_items: number;
      epoch_a_unique: number;
      epoch_b_unique: number;
      beta_sorensen: number;
      beta_sim_turnover: number;
      beta_sne_nestedness: number;
    };
    extirpated_top_candidates: string[];
    colonizer_candidates: string[];
  };
  phenology_mismatch: {
    consumer_taxon_id: string;
    resource_taxon_id: string;
    consumer_shift_days_per_decade: number;
    resource_shift_days_per_decade: number;
    mismatch_trend_days_per_decade: number;
    mean_abs_mismatch_days: number;
    annual_pairs: {
      year: number;
      consumer_mean_doy: number;
      resource_mean_doy: number;
      mismatch_days: number;
      gaussian_overlap: number;
    }[];
  };
}

export interface FluxWebAnalyzePayload {
  fluxweb: {
    node_count: number;
    edge_count: number;
    total_system_flux: number;
    herbivory_flux: number;
    carnivory_flux: number;
    basal_respiration: number;
    top_predator_respiration: number;
    max_energy_balance_residual: number;
    edges: {
      consumer_taxon_id: string;
      resource_taxon_id: string;
      flux: number;
      diet_share: number;
    }[];
  };
  ulanowicz_ena: {
    total_system_throughput_tst: number;
    ascendency_a: number;
    development_capacity_c: number;
    overhead_phi: number;
    relative_ascendency: number;
    average_mutual_information_ami: number;
    effective_trophic_links: number;
    vitality_regime: string;
  };
  keystoneness: {
    species_count: number;
    mean_cascade_magnification: number;
    top_keystone_taxa: {
      taxon_id: string;
      biomass_proportion: number;
      total_interaction_effect: number;
      libralato_keystoneness: number;
      top_down_cascade_share: number;
    }[];
  };
}

export interface AuditReportPayload {
  completeness: {
    total_records: number;
    distinct_taxa: number;
    distinct_sources: number;
    direct_feeding_share: number;
    timestamp_completeness: number;
    coordinate_completeness: number;
    classified_biome_share: number;
    sensitive_records_properly_generalized: boolean;
    channel_counts: Record<string, number>;
    missing_biome_realms: string[];
  };
  provenance: {
    passed: boolean;
    total_interactions: number;
    violation_count: number;
    violations: string[];
  };
}
