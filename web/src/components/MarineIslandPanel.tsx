import React, { useEffect, useState } from 'react';
import { api } from '../api';
import type { MarineIslandPayload } from '../types';

export const MarineIslandPanel: React.FC = () => {
  const [sst, setSst] = useState(14.0);
  const [areaKm2, setAreaKm2] = useState(120.0);
  const [data, setData] = useState<MarineIslandPayload | null>(null);

  useEffect(() => {
    api
      .marineIsland(sst, areaKm2)
      .then(setData)
      .catch(() => {});
  }, [sst, areaKm2]);

  return (
    <section className="panel" aria-label="Marine Carbon Pump and Island Biogeography">
      <div className="panel-header">
        <div>
          <h2>Marine DVM Carbon Pump &amp; Trophic Island Biogeography</h2>
          <p className="muted">
            Eppley-Peterson carbon export attenuation to 1000 m and MacArthur-Wilson equilibrium richness
          </p>
        </div>
        {data && <span className="badge-ok">{data.spectrum.exploitation_status}</span>}
      </div>

      <div className="controls-row">
        <label className="control-group">
          Sea Surface Temp ({sst.toFixed(1)} °C)
          <input type="range" min={1} max={28} step={1} value={sst} onChange={(e) => setSst(Number(e.target.value))} />
        </label>
        <label className="control-group">
          Island / Fragment Area ({areaKm2.toFixed(0)} km²)
          <input type="range" min={10} max={800} step={10} value={areaKm2} onChange={(e) => setAreaKm2(Number(e.target.value))} />
        </label>
      </div>

      {data && (
        <div className="kpi-strip">
          <div className="kpi-pill">
            <span className="label">Eppley f-ratio</span>
            <span className="value">{data.pump.eppley_f_ratio.toFixed(3)}</span>
          </div>
          <div className="kpi-pill">
            <span className="label">1000 m Carbon Flux</span>
            <span className="value">{data.pump.flux_reaching_bathypelagic_1000m.toFixed(1)} mgC/m²/d</span>
          </div>
          <div className="kpi-pill">
            <span className="label">Sheldon Slope b</span>
            <span className="value">{data.spectrum.log10_slope_b.toFixed(3)}</span>
          </div>
          <div className="kpi-pill">
            <span className="label">Equilibrium S*</span>
            <span className="value">{data.island.equilibrium_richness_s_star.toFixed(1)} spp</span>
          </div>
        </div>
      )}
    </section>
  );
};
