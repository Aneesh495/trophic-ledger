import React, { useEffect, useState } from 'react';
import { api } from '../api';
import type { ThermalLandscapePayload } from '../types';

export const ThermalLandscapePanel: React.FC = () => {
  const [tempC, setTempC] = useState(18.5);
  const [dispersalKm, setDispersalKm] = useState(35.0);
  const [data, setData] = useState<ThermalLandscapePayload | null>(null);

  useEffect(() => {
    api
      .thermalLandscape(tempC, dispersalKm)
      .then(setData)
      .catch(() => {});
  }, [tempC, dispersalKm]);

  return (
    <section className="panel" aria-label="Ecophysiological Thermal Performance and Hanski Connectivity">
      <div className="panel-header">
        <div>
          <h2>Metabolic Theory (MTE), Thermal Performance &amp; Patch Connectivity</h2>
          <p className="muted">
            Arrhenius warming metabolism, Deutsch asymmetric thermal performance mismatch, and Hanski capacity λ_M
          </p>
        </div>
        {data && <span className="badge-ok">{data.landscape.fragmentation_regime}</span>}
      </div>

      <div className="controls-row">
        <label className="control-group">
          Ambient Temperature ({tempC.toFixed(1)} °C)
          <input type="range" min={2} max={30} step={0.5} value={tempC} onChange={(e) => setTempC(Number(e.target.value))} />
        </label>
        <label className="control-group">
          Species Dispersal Radius ({dispersalKm.toFixed(0)} km)
          <input type="range" min={5} max={80} step={5} value={dispersalKm} onChange={(e) => setDispersalKm(Number(e.target.value))} />
        </label>
      </div>

      {data && (
        <div className="kpi-strip">
          <div className="kpi-pill">
            <span className="label">MTE Metabolic Rate</span>
            <span className="value">{data.mte.whole_organism_rate_watts.toFixed(2)} W</span>
          </div>
          <div className="kpi-pill">
            <span className="label">Bergmann Mass Shift</span>
            <span className="value">{data.mte.bergmann_projected_mass_g.toFixed(0)} g</span>
          </div>
          <div className="kpi-pill">
            <span className="label">Predator TPC Perf.</span>
            <span className="value">{(data.predator_tpc.relative_performance * 100).toFixed(1)}%</span>
          </div>
          <div className="kpi-pill">
            <span className="label">Prey TPC Perf.</span>
            <span className="value">{(data.prey_tpc.relative_performance * 100).toFixed(1)}%</span>
          </div>
          <div className="kpi-pill">
            <span className="label">Hanski Capacity λ_M</span>
            <span className="value">{data.landscape.metapopulation_capacity_lambda_m.toFixed(1)}</span>
          </div>
        </div>
      )}
    </section>
  );
};
