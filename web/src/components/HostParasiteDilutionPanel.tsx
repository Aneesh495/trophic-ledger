import React, { useEffect, useState } from 'react';
import { api } from '../api';
import type { ParasiteDilutionPayload } from '../types';

export const HostParasiteDilutionPanel: React.FC = () => {
  const [data, setData] = useState<ParasiteDilutionPayload | null>(null);

  useEffect(() => {
    api
      .parasiteDilution()
      .then(setData)
      .catch(() => {});
  }, []);

  if (!data) {
    return <section className="panel">Evaluating Blüthgen specialization and vector-borne dilution effect...</section>;
  }

  return (
    <section className="panel" aria-label="Host-Parasite Specialization and Disease Dilution">
      <div className="panel-header">
        <div>
          <h2>Bipartite Specialization (d&apos;) &amp; Vector Dilution Effect</h2>
          <p className="muted">
            Blüthgen Kullback-Leibler niche specialization and multi-host Ross-Macdonald R0 dilution ratio
          </p>
        </div>
        <span className="badge-ok">{data.dilution.disease_regime}</span>
      </div>

      <div className="kpi-strip">
        <div className="kpi-pill">
          <span className="label">Mean Bipartite d&apos;</span>
          <span className="value">{data.specialization.mean_d_prime.toFixed(3)}</span>
        </div>
        <div className="kpi-pill">
          <span className="label">Network H2&apos; Proxy</span>
          <span className="value">{data.specialization.network_h2_prime_proxy.toFixed(3)}</span>
        </div>
        <div className="kpi-pill">
          <span className="label">Community R0 Scale</span>
          <span className="value">{data.dilution.effective_r0_scaled.toFixed(3)}</span>
        </div>
        <div className="kpi-pill">
          <span className="label">Dilution Ratio</span>
          <span className="value">{(data.dilution.dilution_ratio * 100).toFixed(1)}%</span>
        </div>
      </div>
    </section>
  );
};
