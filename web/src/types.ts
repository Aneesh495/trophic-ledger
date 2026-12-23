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
