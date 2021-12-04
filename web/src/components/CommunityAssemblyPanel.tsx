import React, { useEffect, useState } from 'react';
import { api } from '../api';
import type { CommunityAssemblyPayload } from '../types';

interface Props {
  biome: string;
}

export const CommunityAssemblyPanel: React.FC<Props> = ({ biome }) => {
  const [data, setData] = useState<CommunityAssemblyPayload | null>(null);

  useEffect(() => {
    api
      .communityAssembly(biome)
      .then(setData)
      .catch(() => {});
  }, [biome]);

  if (!data) {
    return <section className="panel">Evaluating assembly colonization rules and Brandes centralities...</section>;
  }

  return (
    <section className="panel" aria-label="Sequential Community Assembly and Network Centrality">
      <div className="panel-header">
        <div>
          <h2>Community Assembly Rules &amp; Brandes Centrality ({biome})</h2>
          <p className="muted">
            Warren trophic prerequisite colonization sequence and flow PageRank / betweenness connectors
          </p>
        </div>
      </div>

      <div className="kpi-strip">
        <div className="kpi-pill">
          <span className="label">Candidate Pool</span>
          <span className="value">{data.assembly.candidate_pool_size}</span>
        </div>
        <div className="kpi-pill">
          <span className="label">Established</span>
          <span className="value">{data.assembly.established_count}</span>
        </div>
        <div className="kpi-pill">
          <span className="label">Trophically Blocked</span>
          <span className="value">{data.assembly.blocked_by_trophic_dependency}</span>
        </div>
        <div className="kpi-pill">
          <span className="label">Betweenness Centr.</span>
          <span className="value">{data.centralities.betweenness_centralization.toFixed(3)}</span>
        </div>
      </div>

      <div className="grid-2" style={{ marginTop: 14 }}>
        <div style={{ maxHeight: 240, overflowY: 'auto' }}>
          <h3>Top Betweenness &amp; Flow-PageRank Connectors</h3>
          <table className="data-table">
            <thead>
              <tr>
                <th>Taxon</th>
                <th>Prey / Pred</th>
                <th>Betweenness</th>
                <th>PageRank</th>
              </tr>
            </thead>
            <tbody>
              {data.centralities.top_connectors.slice(0, 10).map((c) => (
                <tr key={c.taxon_id}>
                  <td>{c.accepted_name}</td>
                  <td className="mono">
                    {c.in_degree_prey} / {c.out_degree_predators}
                  </td>
                  <td className="mono">{c.betweenness_centrality.toFixed(3)}</td>
                  <td className="mono">{c.flow_pagerank.toFixed(3)}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>

        <div style={{ maxHeight: 240, overflowY: 'auto' }}>
          <h3>Sequential Colonization Filter Trace</h3>
          <table className="data-table">
            <thead>
              <tr>
                <th>Step</th>
                <th>Taxon</th>
                <th>Status</th>
                <th>Prey Avail</th>
              </tr>
            </thead>
            <tbody>
              {data.assembly.steps.slice(0, 10).map((s) => (
                <tr key={`${s.step_index}-${s.taxon_id}`}>
                  <td className="mono">{s.step_index + 1}</td>
                  <td>{s.accepted_name}</td>
                  <td>{s.established ? 'ESTABLISHED' : 'BLOCKED'}</td>
                  <td className="mono">{s.available_prey_in_community}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </div>
    </section>
  );
};
