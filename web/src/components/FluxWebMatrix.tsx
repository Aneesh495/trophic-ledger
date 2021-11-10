import React, { useEffect, useState } from 'react';
import { api } from '../api';
import type { FluxWebAnalyzePayload } from '../types';

interface Props {
  biome: string;
}

export const FluxWebMatrix: React.FC<Props> = ({ biome }) => {
  const [data, setData] = useState<FluxWebAnalyzePayload | null>(null);

  useEffect(() => {
    api
      .fluxwebAnalyze(biome)
      .then((res) => setData(res))
      .catch(() => {});
  }, [biome]);

  if (!data) {
    return <section className="panel">Solving energetic FluxWeb steady-state balance...</section>;
  }

  return (
    <section className="panel" aria-label="Gauzens FluxWeb Energy Balance and Ulanowicz ENA">
      <div className="panel-header">
        <div>
          <h2>Gauzens FluxWeb Energetic Balance &amp; Ulanowicz ENA ({biome})</h2>
          <p className="muted">
            Linear top-down metabolic balance residual:{' '}
            <span className="mono">{data.fluxweb.max_energy_balance_residual.toExponential(2)}</span>
          </p>
        </div>
      </div>

      <div className="kpi-strip">
        <div className="kpi-pill">
          <span className="label">Total System Flux</span>
          <span className="value">{data.fluxweb.total_system_flux.toFixed(2)}</span>
        </div>
        <div className="kpi-pill">
          <span className="label">Herbivory / Carnivory</span>
          <span className="value">
            {data.fluxweb.herbivory_flux.toFixed(1)} / {data.fluxweb.carnivory_flux.toFixed(1)}
          </span>
        </div>
        <div className="kpi-pill">
          <span className="label">Ascendency (A/C)</span>
          <span className="value">{data.ulanowicz_ena.relative_ascendency.toFixed(3)}</span>
        </div>
        <div className="kpi-pill">
          <span className="label">Overhead (Φ)</span>
          <span className="value">{data.ulanowicz_ena.overhead_phi.toFixed(2)}</span>
        </div>
        <div className="kpi-pill">
          <span className="label">Vitality Regime</span>
          <span className="value">{data.ulanowicz_ena.vitality_regime}</span>
        </div>
      </div>

      <div className="grid-2" style={{ marginTop: 14 }}>
        <div style={{ maxHeight: 280, overflowY: 'auto' }}>
          <h3>Strongest Energetic Flux Pathways</h3>
          <table className="data-table">
            <thead>
              <tr>
                <th>Consumer</th>
                <th>Resource</th>
                <th>Flux</th>
                <th>Diet Share</th>
              </tr>
            </thead>
            <tbody>
              {data.fluxweb.edges.slice(0, 12).map((e) => (
                <tr key={`${e.consumer_taxon_id}-${e.resource_taxon_id}`}>
                  <td>{e.consumer_taxon_id.replace('TL:', '')}</td>
                  <td>{e.resource_taxon_id.replace('TL:', '')}</td>
                  <td className="mono">{e.flux.toFixed(3)}</td>
                  <td className="mono">{(e.diet_share * 100).toFixed(1)}%</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>

        <div style={{ maxHeight: 280, overflowY: 'auto' }}>
          <h3>Libralato Keystoneness Ranking</h3>
          <table className="data-table">
            <thead>
              <tr>
                <th>Taxon</th>
                <th>Keystoneness</th>
                <th>Top-Down Share</th>
                <th>Biomass %</th>
              </tr>
            </thead>
            <tbody>
              {data.keystoneness.top_keystone_taxa.slice(0, 12).map((k) => (
                <tr key={k.taxon_id}>
                  <td>{k.taxon_id.replace('TL:', '')}</td>
                  <td className="mono">{k.libralato_keystoneness.toFixed(3)}</td>
                  <td className="mono">{(k.top_down_cascade_share * 100).toFixed(1)}%</td>
                  <td className="mono">{(k.biomass_proportion * 100).toFixed(2)}%</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </div>
    </section>
  );
};
