import React, { useEffect, useState } from 'react';
import { api } from '../api';
import type { NestednessLyapunovPayload } from '../types';

interface Props {
  biome: string;
}

export const NestednessLyapunovPanel: React.FC<Props> = ({ biome }) => {
  const [data, setData] = useState<NestednessLyapunovPayload | null>(null);

  useEffect(() => {
    api
      .nestednessLyapunov(biome)
      .then(setData)
      .catch(() => {});
  }, [biome]);

  if (!data) {
    return <section className="panel">Computing NODF nestedness and Lyapunov exponent...</section>;
  }

  return (
    <section className="panel" aria-label="NODF Nestedness and Maximal Lyapunov Exponent">
      <div className="panel-header">
        <div>
          <h2>NODF Nestedness &amp; Lyapunov Dynamical Regime ({biome})</h2>
          <p className="muted">
            Almeida-Neto overlapping fill index and twin-trajectory Maximal Lyapunov Exponent (MLE)
          </p>
        </div>
        <span className="badge-ok">{data.lyapunov.attractor_regime}</span>
      </div>

      <div className="kpi-strip">
        <div className="kpi-pill">
          <span className="label">Total NODF (0-100)</span>
          <span className="value">{data.nestedness.nodf_total.toFixed(2)}</span>
        </div>
        <div className="kpi-pill">
          <span className="label">Row / Col NODF</span>
          <span className="value">
            {data.nestedness.nodf_rows.toFixed(1)} / {data.nestedness.nodf_cols.toFixed(1)}
          </span>
        </div>
        <div className="kpi-pill">
          <span className="label">Max Lyapunov λ₁</span>
          <span className="value">{data.lyapunov.maximal_lyapunov_exponent.toFixed(4)}</span>
        </div>
        <div className="kpi-pill">
          <span className="label">Matrix Density</span>
          <span className="value">{(data.nestedness.connectance_incidence * 100).toFixed(2)}%</span>
        </div>
      </div>
    </section>
  );
};
