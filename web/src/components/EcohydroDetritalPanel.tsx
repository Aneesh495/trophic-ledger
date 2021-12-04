import React, { useEffect, useState } from 'react';
import { api } from '../api';
import type { EcohydroDetritalPayload } from '../types';

export const EcohydroDetritalPanel: React.FC = () => {
  const [strahlerOrder, setStrahlerOrder] = useState(4);
  const [salinityPsu, setSalinityPsu] = useState(12.0);
  const [data, setData] = useState<EcohydroDetritalPayload | null>(null);

  useEffect(() => {
    api
      .ecohydroDetrital(strahlerOrder, salinityPsu)
      .then(setData)
      .catch(() => {});
  }, [strahlerOrder, salinityPsu]);

  return (
    <section className="panel" aria-label="Ecohydrological Continuum and Brown Detrital Channels">
      <div className="panel-header">
        <div>
          <h2>River Continuum, Estuarine Salinity &amp; Fast/Slow Channels</h2>
          <p className="muted">
            Vannote longitudinal P/R guilds, Remane salinity bottleneck, and Rooney fast-green / slow-brown coupling
          </p>
        </div>
        {data && <span className="badge-ok">{data.channels.regime}</span>}
      </div>

      <div className="controls-row">
        <label className="control-group">
          Strahler Stream Order ({strahlerOrder})
          <input
            type="range"
            min={1}
            max={9}
            value={strahlerOrder}
            onChange={(e) => setStrahlerOrder(Number(e.target.value))}
          />
        </label>
        <label className="control-group">
          Estuary Salinity ({salinityPsu.toFixed(1)} PSU)
          <input
            type="range"
            min={0}
            max={36}
            step={1}
            value={salinityPsu}
            onChange={(e) => setSalinityPsu(Number(e.target.value))}
          />
        </label>
      </div>

      {data && (
        <div className="kpi-strip">
          <div className="kpi-pill">
            <span className="label">Reach P/R Ratio</span>
            <span className="value">{data.river.production_to_respiration_ratio.toFixed(2)}</span>
          </div>
          <div className="kpi-pill">
            <span className="label">Shredders / Grazers</span>
            <span className="value">
              {(data.river.shredder_fraction * 100).toFixed(0)}% / {(data.river.grazer_scraper_fraction * 100).toFixed(0)}%
            </span>
          </div>
          <div className="kpi-pill">
            <span className="label">Remane Richness</span>
            <span className="value">{(data.estuary.relative_richness_remane * 100).toFixed(1)}%</span>
          </div>
          <div className="kpi-pill">
            <span className="label">Coupling Gain</span>
            <span className="value">{data.channels.buffered_stability_gain.toFixed(2)}x</span>
          </div>
          <div className="kpi-pill">
            <span className="label">Fungal:Bacterial</span>
            <span className="value">{data.soil_loop.fungal_to_bacterial_ratio.toFixed(2)}</span>
          </div>
        </div>
      )}
    </section>
  );
};
