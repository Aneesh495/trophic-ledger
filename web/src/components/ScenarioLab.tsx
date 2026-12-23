import React, { useState } from 'react';
import { api } from '../api';
import type { CounterfactualCampaignReport, PortfolioDemonstrationReceipt, WebNode } from '../types';

interface Props {
  biome: string;
  nodes: WebNode[];
}

export const ScenarioLab: React.FC<Props> = ({ biome, nodes }) => {
  const [interventionType, setInterventionType] = useState('species_removal');
  const [targetTaxon, setTargetTaxon] = useState('TL:Canis_lupus');
  const [capacityScale, setCapacityScale] = useState(0.55);
  const [deltaCelsius, setDeltaCelsius] = useState(3.0);
  const [report, setReport] = useState<CounterfactualCampaignReport | null>(null);
  const [demoReceipt, setDemoReceipt] = useState<PortfolioDemonstrationReceipt | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const runScenario = async () => {
    setLoading(true);
    setError(null);
    try {
      const res = await api.runScenario({
        biome,
        intervention_type: interventionType,
        target_taxon_id: targetTaxon,
        capacity_scale: capacityScale,
        delta_celsius: deltaCelsius,
        bootstrap_replicates: 10,
      });
      setReport(res);
    } catch (err) {
      setError(String(err));
    } finally {
      setLoading(false);
    }
  };

  const runPortfolioDemo = async () => {
    setLoading(true);
    setError(null);
    try {
      const res = await api.runDemo('TL:Vulpes_vulpes', 'TL:Odocoileus_hemionus');
      setDemoReceipt(res);
    } catch (err) {
      setError(String(err));
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="grid-2">
      <div className="panel">
        <h2>Counterfactual Ecological Scenarios (ATN vs GLV)</h2>
        <div className="controls-bar" style={{ marginBottom: 14 }}>
          <label className="control-group">
            Intervention
            <select value={interventionType} onChange={(e) => setInterventionType(e.target.value)}>
              <option value="species_removal">Species Removal</option>
              <option value="producer_shock">Primary Producer Shock</option>
              <option value="warming">Warming Metabolic Shift</option>
            </select>
          </label>

          {interventionType === 'species_removal' && (
            <label className="control-group">
              Taxon
              <select value={targetTaxon} onChange={(e) => setTargetTaxon(e.target.value)}>
                {nodes.map((n) => (
                  <option key={n.taxon_id} value={n.taxon_id}>
                    {n.accepted_name}
                  </option>
                ))}
                {nodes.length === 0 && <option value="TL:Canis_lupus">Canis lupus</option>}
              </select>
            </label>
          )}

          {interventionType === 'producer_shock' && (
            <label className="control-group">
              Capacity Scale
              <input
                type="number"
                step="0.05"
                min="0.1"
                max="1.5"
                value={capacityScale}
                onChange={(e) => setCapacityScale(Number(e.target.value))}
              />
            </label>
          )}

          {interventionType === 'warming' && (
            <label className="control-group">
              Delta C
              <input
                type="number"
                step="0.5"
                min="-4"
                max="8"
                value={deltaCelsius}
                onChange={(e) => setDeltaCelsius(Number(e.target.value))}
              />
            </label>
          )}

          <button className="primary" onClick={runScenario} disabled={loading}>
            {loading ? 'Running...' : 'Run Bootstrap Scenarios'}
          </button>
        </div>

        {error && <div className="error-banner">{error}</div>}

        {report && (
          <table className="data-table">
            <thead>
              <tr>
                <th>Scenario</th>
                <th>Model Family</th>
                <th>Surviving</th>
                <th>Biomass Delta</th>
                <th>Bootstrap CI95</th>
                <th>Stability Re(lam)</th>
                <th>Note</th>
              </tr>
            </thead>
            <tbody>
              {report.outcomes.map((o, i) => (
                <tr key={i}>
                  <td>{o.intervention_name}</td>
                  <td className="mono">{o.parameter_family}</td>
                  <td className="mono">
                    {o.scenario_surviving}/{o.baseline_surviving}
                  </td>
                  <td className="mono" style={{ color: o.relative_total_biomass_change >= 0 ? '#22c55e' : '#f43f5e' }}>
                    {(o.relative_total_biomass_change * 100).toFixed(2)}%
                  </td>
                  <td className="mono">
                    [{o.bootstrap.surviving_ci95_low.toFixed(1)}, {o.bootstrap.surviving_ci95_high.toFixed(1)}]
                  </td>
                  <td className="mono">{o.stability.spectral_abscissa.toFixed(3)}</td>
                  <td>
                    {o.contrary_or_null_outcome && <span className="badge coocc">NULL/CONTRARY </span>}
                    {o.interpretation_note}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </div>

      <div className="panel">
        <h2>Conflicting-Edge Portfolio Demonstration</h2>
        <p style={{ color: '#8b9eb0', fontSize: '0.86rem' }}>
          Inspects <code>Vulpes vulpes -&gt; Odocoileus hemionus</code> (conflicting monograph citation vs camera co-occurrence vs trace gut DNA), sweeps sampling effort, and runs apex/prey trophic removals.
        </p>
        <button className="primary" onClick={runPortfolioDemo} disabled={loading}>
          Run Verified Edge &amp; Removal Demonstration
        </button>

        {demoReceipt && (
          <div style={{ marginTop: 14 }}>
            <div style={{ background: '#0b1014', padding: 10, borderRadius: 8, border: '1px solid #2c3b47', fontSize: '0.84rem' }}>
              <div>{demoReceipt.conflict_summary}</div>
              <div className="mono" style={{ color: '#8b9eb0', marginTop: 6 }}>
                Receipt SHA-256: {demoReceipt.receipt_sha256?.slice(0, 24)}...
              </div>
            </div>

            <h3 style={{ marginTop: 14 }}>Sampling Effort Sweep</h3>
            <table className="data-table">
              <thead>
                <tr>
                  <th>Effort</th>
                  <th>Calibrated P</th>
                  <th>Logit</th>
                </tr>
              </thead>
              <tbody>
                {demoReceipt.effort_sweep.map((pt) => (
                  <tr key={pt.effort_multiplier}>
                    <td className="mono">{pt.effort_multiplier.toFixed(2)}x</td>
                    <td className="mono">{(pt.calibrated_probability * 100).toFixed(2)}%</td>
                    <td className="mono">{pt.logit.toFixed(3)}</td>
                  </tr>
                ))}
              </tbody>
            </table>

            <h3 style={{ marginTop: 14 }}>Trophic Removal Projections</h3>
            <table className="data-table">
              <thead>
                <tr>
                  <th>Scenario</th>
                  <th>Family</th>
                  <th>Surviving</th>
                  <th>Total Biomass</th>
                </tr>
              </thead>
              <tbody>
                {demoReceipt.removal_projections.map((rp, i) => (
                  <tr key={i}>
                    <td>{rp.scenario_name}</td>
                    <td className="mono">{rp.dynamics_family}</td>
                    <td className="mono">{rp.surviving_species}</td>
                    <td className="mono">{rp.total_biomass_g_m2.toFixed(1)} g/m^2</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </div>
    </div>
  );
};
