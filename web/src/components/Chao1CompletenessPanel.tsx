import React, { useEffect, useState } from 'react';
import { api } from '../api';
import type { SpatialChao1Payload } from '../types';

export const Chao1CompletenessPanel: React.FC = () => {
  const [data, setData] = useState<SpatialChao1Payload | null>(null);

  useEffect(() => {
    api
      .spatialChao1()
      .then(setData)
      .catch(() => {});
  }, []);

  if (!data || data.cells.length === 0) {
    return null;
  }

  return (
    <section className="panel" aria-label="Grid Cell Chao1 Asymptotic Completeness">
      <div className="panel-header">
        <div>
          <h2>Grid Cell Chao1 Inventory Completeness (Undersampled Cells First)</h2>
          <p className="muted">
            Asymptotic richness estimates across {data.cell_count} generalized WGS-84 grid cells
          </p>
        </div>
      </div>

      <div style={{ maxHeight: 240, overflowY: 'auto' }}>
        <table className="data-table">
          <thead>
            <tr>
              <th>Grid Cell</th>
              <th>Observed Spp</th>
              <th>Singletons f₁</th>
              <th>Chao1 Richness</th>
              <th>Completeness</th>
            </tr>
          </thead>
          <tbody>
            {data.cells.slice(0, 12).map((c) => (
              <tr key={c.grid_id}>
                <td className="mono">{c.grid_id}</td>
                <td className="mono">{c.observed_species}</td>
                <td className="mono">{c.singletons_f1}</td>
                <td className="mono">{c.chao1_richness.toFixed(1)}</td>
                <td className="mono">{(c.inventory_completeness * 100).toFixed(1)}%</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </section>
  );
};
