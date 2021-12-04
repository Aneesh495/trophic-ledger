import React, { useEffect, useState } from 'react';
import { api } from './api';
import { AuditReportPanel } from './components/AuditReportPanel';
import { BenchmarkPanel } from './components/BenchmarkPanel';
import { BiomagnificationPanel } from './components/BiomagnificationPanel';
import { CalibrationDiagnostics } from './components/CalibrationDiagnostics';
import { Chao1CompletenessPanel } from './components/Chao1CompletenessPanel';
import { CommunityAssemblyPanel } from './components/CommunityAssemblyPanel';
import { ConformalCalibrationPanel } from './components/ConformalCalibrationPanel';
import { ConservationReservePanel } from './components/ConservationReservePanel';
import { DynamicsTrajectoryChart } from './components/DynamicsTrajectoryChart';
import { DwCExportPanel } from './components/DwCExportPanel';
import { EcohydroDetritalPanel } from './components/EcohydroDetritalPanel';
import { EcosystemDiversityCard } from './components/EcosystemDiversityCard';
import { EdgeAttributionPanel } from './components/EdgeAttributionPanel';
import { EdgeComparisonMatrix } from './components/EdgeComparisonMatrix';
import { EnaAndNullPanel } from './components/EnaAndNullPanel';
import { EraTurnoverView } from './components/EraTurnoverView';
import { FluxWebMatrix } from './components/FluxWebMatrix';
import { FoodWebCanvas } from './components/FoodWebCanvas';
import { GapAtlasMap } from './components/GapAtlasMap';
import { HostParasiteDilutionPanel } from './components/HostParasiteDilutionPanel';
import { HypothesisStudio } from './components/HypothesisStudio';
import { InteractionMatrixHeatmap } from './components/InteractionMatrixHeatmap';
import { IsotopeMixerPanel } from './components/IsotopeMixerPanel';
import { KeyboardHelpBar } from './components/KeyboardHelpBar';
import { MarineIslandPanel } from './components/MarineIslandPanel';
import { MetacommunityPanel } from './components/MetacommunityPanel';
import { MotifCensusPanel } from './components/MotifCensusPanel';
import { NestednessLyapunovPanel } from './components/NestednessLyapunovPanel';
import { NicheOverlapHeatmap } from './components/NicheOverlapHeatmap';
import { PerturbationFactorialPanel } from './components/PerturbationFactorialPanel';
import { PhenologyShiftsPanel } from './components/PhenologyShiftsPanel';
import { ProvenanceLedgerTable } from './components/ProvenanceLedgerTable';
import { RarefactionCurvePanel } from './components/RarefactionCurvePanel';
import { ScenarioLab } from './components/ScenarioLab';
import { SensitivityMorrisPanel } from './components/SensitivityMorrisPanel';
import { ShapleyPairMatrix } from './components/ShapleyPairMatrix';
import { SpatialEffortSurface } from './components/SpatialEffortSurface';
import { StabilityMetawebPanel } from './components/StabilityMetawebPanel';
import { StoichiometryPanel } from './components/StoichiometryPanel';
import { TaxonExplorer } from './components/TaxonExplorer';
import { TaxonTraitInspector } from './components/TaxonTraitInspector';
import { ThermalLandscapePanel } from './components/ThermalLandscapePanel';
import { TrophicDownsizingPanel } from './components/TrophicDownsizingPanel';
import { TrophicPyramidSvg } from './components/TrophicPyramidSvg';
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
        <>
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
          {graph && (
            <>
              <EcosystemDiversityCard graph={graph} />
              <TrophicPyramidSvg graph={graph} />
              <InteractionMatrixHeatmap
                graph={graph}
                onSelectEdge={(c, r) => setSelectedEdge([c, r])}
              />
            </>
          )}
        </>
      )}

      {tab === 'ledger' && (
        <>
          <AuditReportPanel />
          <EdgeComparisonMatrix />
          <DwCExportPanel biome={biome} />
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
          <RarefactionCurvePanel />
          <ConservationReservePanel biome={biome} />
          <Chao1CompletenessPanel />
          <GapAtlasMap gaps={gaps} />
        </>
      )}
      {tab === 'eras' && (
        <>
          <PhenologyShiftsPanel biome={biome} />
          <CommunityAssemblyPanel biome={biome} />
          <TrophicDownsizingPanel biome={biome} />
          <EraTurnoverView biome={biome} />
        </>
      )}
      {tab === 'ena' && (
        <>
          <NestednessLyapunovPanel biome={biome} />
          <StabilityMetawebPanel biome={biome} />
          <MotifCensusPanel biome={biome} />
          <NicheOverlapHeatmap biome={biome} />
          <BiomagnificationPanel biome={biome} />
          <FluxWebMatrix biome={biome} />
          <StoichiometryPanel />
          <EcohydroDetritalPanel />
          <EnaAndNullPanel biome={biome} />
          <DynamicsTrajectoryChart biome={biome} />
        </>
      )}
      {tab === 'scenarios' && (
        <>
          <ScenarioLab biome={biome} nodes={graph?.nodes ?? []} />
          <PerturbationFactorialPanel biome={biome} />
          <SensitivityMorrisPanel biome={biome} />
          <ThermalLandscapePanel />
          <MarineIslandPanel />
          <HostParasiteDilutionPanel />
          <IsotopeMixerPanel />
          <MetacommunityPanel biome={biome} />
          <HypothesisStudio />
        </>
      )}
      {tab === 'benchmarks' && (
        <>
          <BenchmarkPanel benchmark={benchmark} />
          <ShapleyPairMatrix />
          <ConformalCalibrationPanel />
          <CalibrationDiagnostics benchmark={benchmark} />
        </>
      )}
    </div>
  );
};
