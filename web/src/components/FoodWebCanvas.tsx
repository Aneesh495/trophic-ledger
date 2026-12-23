import React, { useMemo, useState } from 'react';
import type { WebEdge, WebGraphPayload } from '../types';

interface Props {
  graph: WebGraphPayload;
  onSelectEdge: (consumerId: string, resourceId: string) => void;
}

const GUILD_COLORS: Record<string, string> = {
  primary_producer: '#22c55e',
  herbivore: '#38bdf8',
  omnivore: '#f59e0b',
  carnivore: '#f43f5e',
  decomposer: '#a78bfa',
  detritivore: '#c084fc',
  parasite: '#fb7185',
};

export const FoodWebCanvas: React.FC<Props> = ({ graph, onSelectEdge }) => {
  const [tableMode, setTableMode] = useState(false);

  const layout = useMemo(() => {
    const tlMap = new Map(graph.trophic_levels.map((t) => [t.node_index, t]));
    const byBucket = new Map<number, number[]>();
    for (const node of graph.nodes) {
      const tl = tlMap.get(node.index)?.point_tl ?? 1.0;
      const bucket = Math.round(tl * 2);
      const list = byBucket.get(bucket) ?? [];
      list.push(node.index);
      byBucket.set(bucket, list);
    }

    const width = 760;
    const height = 430;
    const coords = new Map<number, { x: number; y: number; tl: number }>();
    const maxTl = Math.max(3.5, ...graph.trophic_levels.map((t) => t.point_tl));

    for (const [, indices] of byBucket.entries()) {
      const n = indices.length;
      indices.forEach((nodeIdx, pos) => {
        const tl = tlMap.get(nodeIdx)?.point_tl ?? 1.0;
        const x = ((pos + 1) / (n + 1)) * (width - 100) + 50;
        const yNorm = (tl - 1.0) / Math.max(1.0, maxTl - 1.0);
        const y = height - 48 - yNorm * (height - 96);
        coords.set(nodeIdx, { x, y, tl });
      });
    }
    return { width, height, coords, tlMap };
  }, [graph]);

  const handleEdgeClick = (e: WebEdge) => {
    onSelectEdge(e.consumer_id, e.resource_id);
  };

  return (
    <div className="panel" aria-label="Food web graph explorer">
      <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: 10 }}>
        <h2 style={{ margin: 0 }}>Food Web Topology: {graph.label}</h2>
        <button className="secondary" onClick={() => setTableMode(!tableMode)}>
          {tableMode ? 'Show Trophic Graph' : 'Accessible Table View'}
        </button>
      </div>

      <div className="kpi-strip" style={{ marginBottom: 12 }}>
        <div className="kpi-pill">
          <span className="label">Species</span>
          <span className="value">{graph.metrics.species_count}</span>
        </div>
        <div className="kpi-pill">
          <span className="label">Trophic Links</span>
          <span className="value">{graph.metrics.link_count}</span>
        </div>
        <div className="kpi-pill">
          <span className="label">Connectance</span>
          <span className="value">{graph.metrics.directed_connectance.toFixed(3)}</span>
        </div>
        <div className="kpi-pill">
          <span className="label">Modularity Q</span>
          <span className="value">{graph.metrics.modularity_q.toFixed(3)}</span>
        </div>
        <div className="kpi-pill">
          <span className="label">Max TL</span>
          <span className="value">{graph.metrics.max_trophic_level.toFixed(2)}</span>
        </div>
      </div>

      {!tableMode ? (
        <svg
          viewBox={`0 0 ${layout.width} ${layout.height}`}
          style={{ width: '100%', height: 'auto', background: '#0b1014', borderRadius: 8, border: '1px solid #2c3b47' }}
          role="img"
          aria-label="Directed trophic food web layered by fractional trophic level"
        >
          <defs>
            <marker id="arrow" markerWidth="7" markerHeight="7" refX="6" refY="3.5" orient="auto">
              <polygon points="0 0, 7 3.5, 0 7" fill="#64748b" />
            </marker>
          </defs>
          {[1, 2, 3, 4].map((lvl) => {
            const y = layout.height - 48 - ((lvl - 1) / Math.max(2.5, graph.metrics.max_trophic_level - 1)) * (layout.height - 96);
            return (
              <g key={lvl}>
                <line x1={20} y1={y} x2={layout.width - 20} y2={y} stroke="#1e293b" strokeDasharray="4 4" />
                <text x={8} y={y + 4} fill="#64748b" fontSize="10">
                  TL {lvl}
                </text>
              </g>
            );
          })}

          {graph.edges.map((edge, idx) => {
            const p1 = layout.coords.get(edge.consumer_idx);
            const p2 = layout.coords.get(edge.resource_idx);
            if (!p1 || !p2) return null;
            const strokeColor =
              edge.feeding_records > 0 ? '#22c55e' : edge.citation_records > 0 ? '#a78bfa' : '#f59e0b';
            return (
              <line
                key={idx}
                x1={p1.x}
                y1={p1.y}
                x2={p2.x}
                y2={p2.y}
                stroke={strokeColor}
                strokeOpacity={0.62}
                strokeWidth={Math.min(4.5, 1 + Math.log1p(edge.weight))}
                markerEnd="url(#arrow)"
                style={{ cursor: 'pointer' }}
                onClick={() => handleEdgeClick(edge)}
              >
                <title>
                  {edge.consumer_id} -&gt; {edge.resource_id} | feeding={edge.feeding_records}, cit={edge.citation_records}, co-occ={edge.co_occurrence_records}
                </title>
              </line>
            );
          })}

          {graph.nodes.map((node) => {
            const pos = layout.coords.get(node.index);
            if (!pos) return null;
            const r = Math.min(18, 7 + Math.log1p(node.observation_count) * 1.4);
            const fill = GUILD_COLORS[node.guild] ?? '#94a3b8';
            return (
              <g key={node.taxon_id}>
                <circle
                  cx={pos.x}
                  cy={pos.y}
                  r={r}
                  fill={fill}
                  stroke={node.sensitive ? '#f43f5e' : '#0f1419'}
                  strokeWidth={node.sensitive ? 3 : 1.5}
                />
                <text
                  x={pos.x}
                  y={pos.y + r + 12}
                  textAnchor="middle"
                  fill="#cbd5e1"
                  fontSize="10"
                >
                  {node.accepted_name.split(' ').slice(0, 2).join(' ')}
                </text>
              </g>
            );
          })}
        </svg>
      ) : (
        <div style={{ maxHeight: 420, overflowY: 'auto' }}>
          <table className="data-table">
            <thead>
              <tr>
                <th>Consumer</th>
                <th>Resource</th>
                <th>Feeding</th>
                <th>Co-occ</th>
                <th>Citations</th>
                <th>Model P</th>
                <th>Action</th>
              </tr>
            </thead>
            <tbody>
              {graph.edges.map((e, idx) => (
                <tr key={idx}>
                  <td>{graph.nodes[e.consumer_idx]?.accepted_name}</td>
                  <td>{graph.nodes[e.resource_idx]?.accepted_name}</td>
                  <td>
                    <span className="badge feeding">{e.feeding_records}</span>
                  </td>
                  <td>
                    <span className="badge coocc">{e.co_occurrence_records}</span>
                  </td>
                  <td>
                    <span className="badge citation">{e.citation_records}</span>
                  </td>
                  <td className="mono">
                    {e.hypothesis_probability !== null ? e.hypothesis_probability.toFixed(3) : 'n/a'}
                  </td>
                  <td>
                    <button className="secondary" onClick={() => handleEdgeClick(e)}>
                      Inspect
                    </button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}

      <p style={{ color: '#8b9eb0', fontSize: '0.8rem', marginBottom: 0 }}>
        Click any directed link (green = direct feeding, purple = citation layer, amber = co-occurrence) to audit separated provenance and calibrated edge probability. Red rings denote spatially generalized sensitive taxa.
      </p>
    </div>
  );
};
