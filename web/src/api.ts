import type {
  AtlasSummary,
  AuditReportPayload,
  BenchmarkSummaryPayload,
  CounterfactualCampaignReport,
  EdgeAttributionPayload,
  FluxWebAnalyzePayload,
  IsotopeSolvePayload,
  ObservationGapCell,
  PortfolioDemonstrationReceipt,
  ResolutionOutcome,
  SpatialHotspotsPayload,
  TaxonTreeNode,
  TimeseriesMismatchPayload,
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
  exportUrl: (biome: string, format: 'json' | 'csv' | 'graphml') =>
    `/api/export?biome=${encodeURIComponent(biome)}&format=${format}`,
};
