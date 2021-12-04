import type {
  AtlasSummary,
  AuditReportPayload,
  BenchmarkSummaryPayload,
  BioaccumTmfPayload,
  BiogeochemTerPayload,
  CommunityAssemblyPayload,
  ConservationReservePayload,
  CounterfactualCampaignReport,
  EcohydroDetritalPayload,
  EdgeAttributionPayload,
  EdgeComparePayload,
  FluxWebAnalyzePayload,
  IsotopeSolvePayload,
  MarineIslandPayload,
  MorrisSensitivityPayload,
  MotifsControlPayload,
  NestednessLyapunovPayload,
  NicheBreadthPayload,
  ObservationGapCell,
  PaleoDownsizingPayload,
  ParasiteDilutionPayload,
  PortfolioDemonstrationReceipt,
  PressPulsePayload,
  RarefactionCurvePayload,
  ResolutionOutcome,
  ShapleyInteractionPayload,
  SpatialChao1Payload,
  SpatialHotspotsPayload,
  StabilityMetawebPayload,
  TaxonTreeNode,
  ThermalLandscapePayload,
  TimeseriesMismatchPayload,
  VennAbersPayload,
  WebGraphPayload,
} from './types';

async function getJson<T>(url: string): Promise<T> {
  const res = await fetch(url);
  if (!res.ok) {
    const errText = await res.text();
    throw new Error(`HTTP ${res.status}: ${errText}`);
  }
  return res.json() as Promise<T>;
}

async function postJson<T>(url: string, body: unknown): Promise<T> {
  const res = await fetch(url, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(body),
  });
  if (!res.ok) {
    const errText = await res.text();
    throw new Error(`HTTP ${res.status}: ${errText}`);
  }
  return res.json() as Promise<T>;
}

export const api = {
  summary: () => getJson<AtlasSummary>('/api/atlas/summary'),
  taxonTree: () => getJson<TaxonTreeNode[]>('/api/taxa/tree'),
  resolveTaxon: (name: string, year?: number, kingdom?: string) => {
    const q = new URLSearchParams({ name });
    if (year) q.set('year', String(year));
    if (kingdom) q.set('kingdom', kingdom);
    return getJson<ResolutionOutcome>(`/api/taxa/resolve?${q.toString()}`);
  },
  webGraph: (biome: string, yearMin: number, yearMax: number, layer: string) => {
    const q = new URLSearchParams({
      biome,
      year_min: String(yearMin),
      year_max: String(yearMax),
      layer,
    });
    return getJson<WebGraphPayload>(`/api/web/graph?${q.toString()}`);
  },
  edgeAttribution: (consumer: string, resource: string) => {
    const q = new URLSearchParams({ consumer, resource });
    return getJson<EdgeAttributionPayload>(`/api/edge/attribution?${q.toString()}`);
  },
  observationGaps: () => getJson<ObservationGapCell[]>('/api/atlas/gaps'),
  benchmarkSummary: () => getJson<BenchmarkSummaryPayload>('/api/benchmark/summary'),
  runScenario: (payload: {
    biome: string;
    intervention_type: string;
    target_taxon_id?: string;
    capacity_scale?: number;
    delta_celsius?: number;
    bootstrap_replicates?: number;
  }) => postJson<CounterfactualCampaignReport>('/api/scenarios/run', payload),
  runDemo: (consumer?: string, resource?: string) =>
    postJson<PortfolioDemonstrationReceipt>('/api/demonstration/run', {
      consumer_taxon_id: consumer,
      resource_taxon_id: resource,
    }),
  spatialHotspots: (bandwidthKm = 650) =>
    getJson<SpatialHotspotsPayload>(`/api/spatial/hotspots?bandwidth_km=${bandwidthKm}`),
  isotopeSolve: (consumer: string, d13c: number, d15n: number) => {
    const q = new URLSearchParams({
      consumer,
      d13c: String(d13c),
      d15n: String(d15n),
    });
    return getJson<IsotopeSolvePayload>(`/api/isotopes/solve?${q.toString()}`);
  },
  timeseriesMismatch: (biome: string, cutoffYear = 2005) =>
    getJson<TimeseriesMismatchPayload>(
      `/api/timeseries/mismatch?biome=${encodeURIComponent(biome)}&cutoff_year=${cutoffYear}`
    ),
  fluxwebAnalyze: (biome: string) =>
    getJson<FluxWebAnalyzePayload>(`/api/fluxweb/analyze?biome=${encodeURIComponent(biome)}`),
  auditReport: () => getJson<AuditReportPayload>('/api/audit/report'),
  edgeCompare: (edges: string) =>
    getJson<EdgeComparePayload>(`/api/edge/compare?edges=${encodeURIComponent(edges)}`),
  pressPulseExperiment: (biome: string, intensity = 0.45) =>
    getJson<PressPulsePayload>(
      `/api/experiments/press_pulse?biome=${encodeURIComponent(biome)}&intensity=${intensity}`
    ),
  biogeochemTer: (consumer: string, dietCn: number, dietCp: number) =>
    getJson<BiogeochemTerPayload>(
      `/api/biogeochem/ter?consumer=${encodeURIComponent(consumer)}&diet_cn=${dietCn}&diet_cp=${dietCp}`
    ),
  motifsControl: (biome: string) =>
    getJson<MotifsControlPayload>(`/api/web/motifs?biome=${encodeURIComponent(biome)}`),
  nicheBreadth: (biome: string) =>
    getJson<NicheBreadthPayload>(`/api/niche/breadth?biome=${encodeURIComponent(biome)}`),
  paleoDownsizing: (biome: string) =>
    getJson<PaleoDownsizingPayload>(`/api/paleo/downsizing?biome=${encodeURIComponent(biome)}`),
  sensitivityMorris: (biome: string) =>
    getJson<MorrisSensitivityPayload>(`/api/scenarios/sensitivity?biome=${encodeURIComponent(biome)}`),
  bioaccumTmf: (biome: string, compound = 'mehg') =>
    getJson<BioaccumTmfPayload>(
      `/api/bioaccum/tmf?biome=${encodeURIComponent(biome)}&compound=${encodeURIComponent(compound)}`
    ),
  communityAssembly: (biome: string) =>
    getJson<CommunityAssemblyPayload>(`/api/community/assembly?biome=${encodeURIComponent(biome)}`),
  nestednessLyapunov: (biome: string) =>
    getJson<NestednessLyapunovPayload>(`/api/web/nestedness?biome=${encodeURIComponent(biome)}`),
  spatialChao1: () => getJson<SpatialChao1Payload>('/api/spatial/chao1'),
  parasiteDilution: () => getJson<ParasiteDilutionPayload>('/api/parasite/dilution'),
  conservationPlan: (biome: string) =>
    getJson<ConservationReservePayload>(`/api/conservation/plan?biome=${encodeURIComponent(biome)}`),
  vennAbersDiagnostics: () => getJson<VennAbersPayload>('/api/predict/venn_abers'),
  ecohydroDetrital: (order: number, salinity: number) =>
    getJson<EcohydroDetritalPayload>(`/api/ecohydro/detrital?order=${order}&salinity=${salinity}`),
  thermalLandscape: (tempC: number, dispersalKm: number) =>
    getJson<ThermalLandscapePayload>(`/api/ecophy/landscape?temp_c=${tempC}&dispersal_km=${dispersalKm}`),
  shapleyPairMatrix: () => getJson<ShapleyInteractionPayload>('/api/predict/shap_pairs'),
  marineIsland: (sst: number, areaKm2: number) =>
    getJson<MarineIslandPayload>(`/api/marine/island?sst=${sst}&area_km2=${areaKm2}`),
  stabilityMetaweb: (biome: string) =>
    getJson<StabilityMetawebPayload>(`/api/stability/metaweb?biome=${encodeURIComponent(biome)}`),
  spatialRarefaction: () => getJson<RarefactionCurvePayload>('/api/spatial/rarefaction'),
  exportUrl: (biome: string, format: 'json' | 'csv' | 'graphml' | 'svg' | 'geojson' | 'dwc') =>
    `/api/export?biome=${encodeURIComponent(biome)}&format=${format}`,
};
