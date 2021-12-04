import React, { useEffect, useState } from 'react';
import { api } from '../api';
import type { NicheBreadthPayload } from '../types';

interface Props {
  biome: string;
}

export const NicheOverlapHeatmap: React.FC<Props> = ({ biome }) => {
  const [data, setData] = useState<NicheBreadthPayload | null>(null);

  useEffect(() => {
    api
      .nicheBreadth(biome)
      .then(setData)
      .catch(() => {});
  }, [biome]);

  if (!data) {
    return <section className="panel">Computing Levins dietary niche breadth and Pianka overlap...</section>;
  }

  return (
    <section className="panel" aria-label="Dietary Niche Breadth and Exploitative Competition">
      <div className="panel-header">
        <div>
          <h2>Levins Niche Breadth &amp; Pianka Diet Overlap ({biome})</h2>
          <p className="muted">
            Standardized dietary breadth B_A, pairwise Pianka O_jk overlap, and exploitative competition density
          </p>
        </div>
      </div>

      <div className="kpi-strip">
        <div className="kpi-pill">
          <span className="label">Mean Standardized B_A</span>
          <span className="value">{data.niche.mean_standardized_breadth.toFixed(3)}</span>
        </div>
        <div className="kpi-pill">
          <span className="label">Mean Pianka Overlap</span>
          <span className="value">{data.niche.mean_pianka_overlap.toFixed(3)}</span>
        </div>
        <div className="kpi-pill">
          <span className="label">Specialists / Generalists</span>
          <span className="value">
            {data.niche.specialist_count} / {data.niche.generalist_count}
          </span>
        </div>
        <div className="kpi-pill">
          <span className="label">Competition Density</span>
          <span className="value">{(data.competition.competition_density * 100).toFixed(1)}%</span>
        </div>
      </div>

      <div className="grid-2" style={{ marginTop: 14 }}>
        <div style={{ maxHeight: 260, overflowY: 'auto' }}>
          <h3>Top Dietary Generalists (Levins B_A)</h3>
          <table className="data-table">
            <thead>
              <tr>
                <th>Taxon</th>
                <th>Prey</th>
                <th>Levins B_A</th>
                <th>Role</th>
              </tr>
            </thead>
            <tbody>
              {data.niche.breadths.slice(0, 10).map((b) => (
                <tr key={b.taxon_id}>
                  <td>{b.accepted_name}</td>
                  <td className="mono">{b.prey_count}</td>
                  <td className="mono">{b.levins_standardized_ba.toFixed(3)}</td>
                  <td>{b.specialization_role}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>

        <div style={{ maxHeight: 260, overflowY: 'auto' }}>
          <h3>Highest Pianka Overlap Pairs</h3>
          <table className="data-table">
            <thead>
              <tr>
                <th>Consumer A</th>
                <th>Consumer B</th>
                <th>Pianka O_jk</th>
                <th>Shared</th>
              </tr>
            </thead>
            <tbody>
              {data.niche.top_overlaps.slice(0, 10).map((o) => (
                <tr key={`${o.consumer_a}-${o.consumer_b}`}>
                  <td>{o.consumer_a.replace('TL:', '')}</td>
                  <td>{o.consumer_b.replace('TL:', '')}</td>
                  <td className="mono">{o.pianka_overlap.toFixed(3)}</td>
                  <td className="mono">{o.shared_prey_count}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </div>
    </section>
  );
};
