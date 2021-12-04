import React, { useEffect, useState } from 'react';
import { api } from '../api';
import type { RarefactionCurvePayload } from '../types';

export const RarefactionCurvePanel: React.FC = () => {
  const [data, setData] = useState<RarefactionCurvePayload | null>(null);

  useEffect(() => {
    api
      .spatialRarefaction()
      .then(setData)
      .catch(() => {});
  }, []);

  if (!data || data.points.length < 2) {
    return null;
  }

  const maxM = Math.max(1, data.total_individuals_n);
  const maxS = Math.max(1, data.observed_species_s);
  const toX = (m: number) => 50 + (m / maxM) * 480;
  const toY = (s: number) => 190 - (s / maxS) * 155;
  const path = data.points
    .map((p, idx) => `${idx === 0 ? 'M' : 'L'}${toX(p.sample_size_m).toFixed(1)},${toY(p.expected_species_s_m).toFixed(1)}`)
    .join(' ');

  return (
    <section className="panel" aria-label="Mao-Tau Species Accumulation Rarefaction Curve">
      <div className="panel-header">
        <div>
          <h2>Analytical Hurlbert/Mao-Tau Species Rarefaction Curve</h2>
          <p className="muted">
            Expected species accumulation E[S(m)] across N={data.total_individuals_n.toLocaleString()} observations (S_obs={data.observed_species_s})
          </p>
        </div>
      </div>

      <svg viewBox="0 0 560 220" className="chart-svg" role="img" aria-label="Species rarefaction curve">
        <line x1={50} y1={190} x2={535} y2={190} stroke="#475569" />
        <line x1={50} y1={25} x2={50} y2={190} stroke="#475569" />
        <path d={path} fill="none" stroke="#38bdf8" strokeWidth={2.5} />
        <text x={240} y={210} fill="#94a3b8" fontSize="11">
          Sample Size m (Observations)
        </text>
        <text x={14} y={120} fill="#94a3b8" fontSize="11" transform="rotate(-90 14 120)">
          E[S(m)]
        </text>
      </svg>
    </section>
  );
};
