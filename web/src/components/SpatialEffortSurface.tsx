import React, { useEffect, useState } from 'react';
import { api } from '../api';
import type { SpatialHotspotsPayload } from '../types';

export const SpatialEffortSurface: React.FC = () => {
  const [bandwidth, setBandwidth] = useState(650);
  const [payload, setPayload] = useState<SpatialHotspotsPayload | null>(null);

  useEffect(() => {
    api
      .spatialHotspots(bandwidth)
      .then((res) => setPayload(res))
      .catch(() => {});
  }, [bandwidth]);

  const lonToX = (lon: number) => 20 + ((lon + 180) / 360) * 560;
  const latToY = (lat: number) => 240 - ((lat + 90) / 180) * 220;

  return (
    <section className="panel" aria-label="Getis-Ord Spatial Sampling Hotspot Surface">
      <div className="panel-header">
        <div>
          <h2>Spatial Sampling Effort KDE &amp; Getis-Ord Gi* Hotspots</h2>
          <p className="muted">
            Coarse grid cells enforce sensitive-taxon coordinate redaction (≥1.0° sensitive, ≥2.0° critically protected)
          </p>
        </div>
        <label className="control-group">
          Kernel Bandwidth ({bandwidth} km)
          <input
            type="range"
            min={250}
            max={1500}
            step={50}
            value={bandwidth}
            onChange={(e) => setBandwidth(Number(e.target.value))}
          />
        </label>
      </div>

      {payload && payload.hotspots ? (
        <div className="grid-2">
          <div>
            <svg viewBox="0 0 600 260" className="chart-svg" role="img" aria-label="Global grid effort clusters">
              <rect x={20} y={20} width={560} height={220} fill="#0c1218" stroke="#2c3b47" />
              <line x1={20} y1={130} x2={580} y2={130} stroke="#1f2a33" strokeDasharray="3,3" />
              <line x1={300} y1={20} x2={300} y2={240} stroke="#1f2a33" strokeDasharray="3,3" />
              {payload.hotspots.cells.slice(0, 120).map((cell) => {
                const color =
                  cell.gi_star_z >= 1.96
                    ? '#f43f5e'
                    : cell.gi_star_z <= -1.96
                      ? '#38bdf8'
                      : '#22c55e';
                const r = Math.max(3, Math.min(11, Math.sqrt(cell.taxon_richness + 1)));
                return (
                  <circle
                    key={cell.cell_key}
                    cx={lonToX(cell.lon_deg)}
                    cy={latToY(cell.lat_deg)}
                    r={r}
                    fill={color}
                    fillOpacity={0.78}
                  >
                    <title>
                      {cell.cell_key}: Gi* z={cell.gi_star_z.toFixed(2)}, taxa={cell.taxon_richness}
                    </title>
                  </circle>
                );
              })}
            </svg>
            <div className="kpi-strip">
              <div className="kpi-pill">
                <span className="label">Grid Cells</span>
                <span className="value">{payload.cell_count}</span>
              </div>
              <div className="kpi-pill">
                <span className="label">Hotspots (p&lt;0.05)</span>
                <span className="value">{payload.hotspots.hot_spot_count}</span>
              </div>
              <div className="kpi-pill">
                <span className="label">Coldspots (p&lt;0.05)</span>
                <span className="value">{payload.hotspots.cold_spot_count}</span>
              </div>
              {payload.effort_surface && (
                <div className="kpi-pill">
                  <span className="label">Effort Gini</span>
                  <span className="value">{payload.effort_surface.gini_inequality.toFixed(3)}</span>
                </div>
              )}
            </div>
          </div>

          <div style={{ maxHeight: 310, overflowY: 'auto' }}>
            <table className="data-table">
              <thead>
                <tr>
                  <th>Grid Cell</th>
                  <th>Taxa</th>
                  <th>Gi* z</th>
                  <th>Regime</th>
                </tr>
              </thead>
              <tbody>
                {payload.hotspots.cells.slice(0, 12).map((cell) => (
                  <tr key={cell.cell_key}>
                    <td className="mono">{cell.cell_key}</td>
                    <td className="mono">{cell.taxon_richness}</td>
                    <td className="mono">{cell.gi_star_z.toFixed(2)}</td>
                    <td>{cell.regime}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </div>
      ) : (
        <p className="muted">Fewer than 3 generalized coordinate cells found in current slice.</p>
      )}
    </section>
  );
};
