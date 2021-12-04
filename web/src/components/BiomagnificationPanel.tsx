import React, { useEffect, useState } from 'react';
import { api } from '../api';
import type { BioaccumTmfPayload } from '../types';

interface Props {
  biome: string;
}

export const BiomagnificationPanel: React.FC<Props> = ({ biome }) => {
  const [compound, setCompound] = useState<'mehg' | 'pcb'>('mehg');
  const [data, setData] = useState<BioaccumTmfPayload | null>(null);

  useEffect(() => {
    api
      .bioaccumTmf(biome, compound)
      .then(setData)
      .catch(() => {});
  }, [biome, compound]);

  return (
    <section className="panel" aria-label="Trophic Magnification Factor and Apex Risk">
      <div className="panel-header">
        <div>
          <h2>Trophic Biomagnification (TMF) &amp; Apex Exposure ({biome})</h2>
          <p className="muted">
            Log-linear regression of contaminant load across fractional trophic levels via Arnot-Gobas kinetic partitioning
          </p>
        </div>
        <select value={compound} onChange={(e) => setCompound(e.target.value as 'mehg' | 'pcb')}>
          <option value="mehg">Methylmercury (MeHg+)</option>
          <option value="pcb">PCB-153 (log Kow 6.9)</option>
        </select>
      </div>

      {data && (
        <div className="grid-2">
          <div>
            <div className="kpi-strip">
              <div className="kpi-pill">
                <span className="label">Fitted TMF (10^b)</span>
                <span className="value">{data.regression.tmf.toFixed(3)}</span>
              </div>
              <div className="kpi-pill">
                <span className="label">Regression R²</span>
                <span className="value">{data.regression.r_squared.toFixed(3)}</span>
              </div>
              <div className="kpi-pill">
                <span className="label">Step BMF Mean</span>
                <span className="value">{data.step_bmf_mean.toFixed(3)}</span>
              </div>
            </div>
            <p className={data.regression.biomagnifying ? 'badge-warning' : 'badge-ok'} style={{ marginTop: 12 }}>
              {data.regression.biomagnifying
                ? `Biomagnification detected (TMF = ${data.regression.tmf.toFixed(2)} > 1.0 per trophic level)`
                : 'Biodilution regime (TMF <= 1.0)'}
            </p>
          </div>

          <div style={{ maxHeight: 240, overflowY: 'auto' }}>
            <table className="data-table">
              <thead>
                <tr>
                  <th>Taxon</th>
                  <th>TL</th>
                  <th>Projected ug/g</th>
                  <th>Hazard Quot.</th>
                </tr>
              </thead>
              <tbody>
                {data.top_exposed_taxa.slice(0, 10).map((t) => (
                  <tr key={t.taxon_id}>
                    <td>{t.accepted_name}</td>
                    <td className="mono">{t.trophic_level.toFixed(2)}</td>
                    <td className="mono">{t.projected_concentration_ug_g.toFixed(3)}</td>
                    <td className="mono">{t.hazard_quotient.toFixed(3)}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </div>
      )}
    </section>
  );
};
