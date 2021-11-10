import React, { useEffect, useState } from 'react';
import { api } from './api';
import { AuditReportPanel } from './components/AuditReportPanel';
import { BenchmarkPanel } from './components/BenchmarkPanel';
import { CalibrationDiagnostics } from './components/CalibrationDiagnostics';
import { DynamicsTrajectoryChart } from './components/DynamicsTrajectoryChart';
import { EdgeAttributionPanel } from './components/EdgeAttributionPanel';
import { EnaAndNullPanel } from './components/EnaAndNullPanel';
import { EraTurnoverView } from './components/EraTurnoverView';
import { FluxWebMatrix } from './components/FluxWebMatrix';
import { FoodWebCanvas } from './components/FoodWebCanvas';
import { GapAtlasMap } from './components/GapAtlasMap';
import { HypothesisStudio } from './components/HypothesisStudio';
import { IsotopeMixerPanel } from './components/IsotopeMixerPanel';
import { KeyboardHelpBar } from './components/KeyboardHelpBar';
import { MetacommunityPanel } from './components/MetacommunityPanel';
import { PhenologyShiftsPanel } from './components/PhenologyShiftsPanel';
import { ProvenanceLedgerTable } from './components/ProvenanceLedgerTable';
import { ScenarioLab } from './components/ScenarioLab';
import { SpatialEffortSurface } from './components/SpatialEffortSurface';
import { TaxonExplorer } from './components/TaxonExplorer';
import { TaxonTraitInspector } from './components/TaxonTraitInspector';
import type {
  AtlasSummary,
  BenchmarkSummaryPayload,
  EdgeAttributionPayload,
  ObservationGapCell,
  TaxonTreeNode,
  WebGraphPayload,
} from './types';

type Tab = 'web' | 'ledger' | 'taxa' | 'map' | 'eras' | 'ena' | 'scenarios' | 'benchmarks';

export const App: React.FC = () => {
  const [tab, setTab] = useState<Tab>('web');
  const [summary, setSummary] = useState<AtlasSummary | null>(null);
  const [biome, setBiome] = useState('TerrestrialForest');
  const [yearMax, setYearMax] = useState(2026);
  const [layer, setLayer] = useState('direct_feeding_only');
  const [graph, setGraph] = useState<WebGraphPayload | null>(null);
  const [tree, setTree] = useState<TaxonTreeNode[]>([]);
  const [gaps, setGaps] = useState<ObservationGapCell[]>([]);
  const [benchmark, setBenchmark] = useState<BenchmarkSummaryPayload | null>(null);
  const [selectedEdge, setSelectedEdge] = useState<[string, string]>([
    'TL:Vulpes_vulpes',
    'TL:Odocoileus_hemionus',
  ]);
  const [attribution, setAttribution] = useState<EdgeAttributionPayload | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    Promise.all([
      api.summary(),
      api.taxonTree(),
      api.observationGaps(),
      api.benchmarkSummary(),
    ])
      .then(([s, t, g, b]) => {
        setSummary(s);
        setTree(t);
        setGaps(g);
        setBenchmark(b);
      })
      .catch((err) => setError(String(err)));
  }, []);

  useEffect(() => {
    api
      .webGraph(biome, 1975, yearMax, layer)
      .then(setGraph)
      .catch((err) => setError(String(err)));
  }, [biome, yearMax, layer]);

  useEffect(() => {
    api
      .edgeAttribution(selectedEdge[0], selectedEdge[1])
      .then(setAttribution)
      .catch(() => setAttribution(null));
  }, [selectedEdge]);

  return (
    <div className="app-shell">
      <header className="top-header">
        <div className="brand">
          <h1>Trophic Ledger</h1>
          <p>Auditable food web laboratory, provenance-separated atlas, and counterfactual ecology</p>
        </div>

        {summary && (
          <div className="kpi-strip">
            <div className="kpi-pill">
              <span className="label">Interactions</span>
              <span className="value">{summary.corpus_summary.total_interactions.toLocaleString()}</span>
            </div>
            <div className="kpi-pill">
              <span className="label">Observations</span>
              <span className="value">{summary.corpus_summary.total_observations.toLocaleString()}</span>
            </div>
            <div className="kpi-pill">
              <span className="label">Taxa</span>
              <span className="value">{summary.taxon_count}</span>
            </div>
            <div className="kpi-pill">
              <span className="label">Sensitive Taxa</span>
              <span className="value">{summary.corpus_summary.sensitive_taxa_count}</span>
            </div>
          </div>
        )}
        <div style={{ display: 'flex', gap: 10, alignItems: 'center' }}>
          <KeyboardHelpBar
            onJumpTab={(idx) => {
              const order: Tab[] = ['web', 'ledger', 'taxa', 'map', 'eras', 'ena', 'scenarios', 'benchmarks'];
              if (order[idx]) setTab(order[idx]);
            }}
          />
        </div>
      </header>

      {error && <div className="error-banner">{error}</div>}

      <nav className="nav-tabs" aria-label="Atlas sections">
        <button className={`nav-tab ${tab === 'web' ? 'active' : ''}`} onClick={() => setTab('web')}>
          Food Web &amp; Attribution
        </button>
        <button className={`nav-tab ${tab === 'ledger' ? 'active' : ''}`} onClick={() => setTab('ledger')}>
          Auditable Ledger
        </button>
        <button className={`nav-tab ${tab === 'taxa' ? 'active' : ''}`} onClick={() => setTab('taxa')}>
          Taxon Tree &amp; Resolver
        </button>
        <button className={`nav-tab ${tab === 'map' ? 'active' : ''}`} onClick={() => setTab('map')}>
          Survey Map &amp; Gaps
        </button>
        <button className={`nav-tab ${tab === 'eras' ? 'active' : ''}`} onClick={() => setTab('eras')}>
          Era Replay &amp; Distortions
        </button>
        <button className={`nav-tab ${tab === 'ena' ? 'active' : ''}`} onClick={() => setTab('ena')}>
          ENA Flows &amp; Null Models
        </button>
        <button className={`nav-tab ${tab === 'scenarios' ? 'active' : ''}`} onClick={() => setTab('scenarios')}>
          Counterfactual Lab &amp; Demo
        </button>
        <button className={`nav-tab ${tab === 'benchmarks' ? 'active' : ''}`} onClick={() => setTab('benchmarks')}>
          ML Calibration &amp; Holdouts
        </button>
      </nav>

      <section className="controls-bar" aria-label="Atlas filters and export">
        <label className="control-group">
          Biome
          <select value={biome} onChange={(e) => setBiome(e.target.value)}>
            <option value="all">All Biomes</option>
            {(summary?.available_biomes ?? ['TerrestrialForest', 'FreshwaterLake', 'MarineBenthic', 'CoastalEstuary']).map(
              (b) => (
                <option key={b} value={b}>
                  {b}
                </option>
              )
            )}
          </select>
        </label>

        <label className="control-group">
          Evidence Layer
          <select value={layer} onChange={(e) => setLayer(e.target.value)}>
            <option value="direct_feeding_only">Direct Feeding Only</option>
            <option value="feeding_plus_citations">Feeding + Literature Citations</option>
          </select>
        </label>

        <label className="control-group">
          Era Cutoff (1975 - {yearMax})
          <input
            type="range"
            min={1985}
            max={2026}
            value={yearMax}
            onChange={(e) => setYearMax(Number(e.target.value))}
          />
        </label>

        <div style={{ marginLeft: 'auto', display: 'flex', gap: 8 }}>
          <a className="secondary" href={api.exportUrl(biome, 'json')} download>
            Export JSON
          </a>
          <a className="secondary" href={api.exportUrl(biome, 'csv')} download>
            Export CSV
          </a>
          <a className="secondary" href={api.exportUrl(biome, 'graphml')} download>
            Export GraphML
          </a>
        </div>
      </section>

      {tab === 'web' && (
        <div className="grid-2">
          {graph ? (
            <FoodWebCanvas
              graph={graph}
              onSelectEdge={(c, r) => setSelectedEdge([c, r])}
            />
          ) : (
            <div className="panel">Loading food web topology...</div>
          )}
          <EdgeAttributionPanel
            attribution={attribution}
            consumerId={selectedEdge[0]}
            resourceId={selectedEdge[1]}
            onInspectConflicting={() =>
              setSelectedEdge(['TL:Vulpes_vulpes', 'TL:Odocoileus_hemionus'])
            }
          />
        </div>
      )}

      {tab === 'ledger' && (
        <>
          <AuditReportPanel />
          <ProvenanceLedgerTable />
        </>
      )}
      {tab === 'taxa' && (
        <>
          <TaxonExplorer tree={tree} />
          <TaxonTraitInspector nodes={graph?.nodes ?? []} />
        </>
      )}
      {tab === 'map' && (
        <>
          <SpatialEffortSurface />
          <GapAtlasMap gaps={gaps} />
        </>
      )}
      {tab === 'eras' && (
        <>
          <PhenologyShiftsPanel biome={biome} />
          <EraTurnoverView biome={biome} />
        </>
      )}
      {tab === 'ena' && (
        <>
          <FluxWebMatrix biome={biome} />
          <EnaAndNullPanel biome={biome} />
          <DynamicsTrajectoryChart biome={biome} />
        </>
      )}
      {tab === 'scenarios' && (
        <>
          <ScenarioLab biome={biome} nodes={graph?.nodes ?? []} />
          <IsotopeMixerPanel />
          <MetacommunityPanel biome={biome} />
          <HypothesisStudio />
        </>
      )}
      {tab === 'benchmarks' && (
        <>
          <BenchmarkPanel benchmark={benchmark} />
          <CalibrationDiagnostics benchmark={benchmark} />
        </>
      )}
    </div>
  );
};
