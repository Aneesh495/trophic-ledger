import React from 'react';
import type { WebGraphPayload } from '../types';

interface Props {
  graph: WebGraphPayload;
  onSelectEdge: (consumer: string, resource: string) => void;
}

export const InteractionMatrixHeatmap: React.FC<Props> = ({ graph, onSelectEdge }) => {
  const tlMap = new Map<string, number>();
  for (const t of graph.trophic_levels) {
    tlMap.set(t.taxon_id, t.point_tl);
  }

  const ordered = [...graph.nodes]
    .sort((a, b) => (tlMap.get(a.taxon_id) ?? 1) - (tlMap.get(b.taxon_id) ?? 1))
    .slice(0, 18);
  const idxMap = new Map(ordered.map((n, i) => [n.taxon_id, i]));
  const size = ordered.length;
  const cell = 18;
  const padLeft = 128;
  const padTop = 30;

  return (
    <section className="panel" aria-label="Sorted Trophic Adjacency Heatmap">
      <div className="panel-header">
        <div>
          <h2>Trophic-Ordered Interaction Adjacency Matrix (Bottom-to-Top)</h2>
          <p className="muted">
            Click any populated consumer-resource cell to inspect provenance channel evidence
          </p>
        </div>
      </div>

      <div style={{ overflowX: 'auto' }}>
        <svg
          width={padLeft + size * cell + 24}
          height={padTop + size * cell + 24}
          role="img"
          aria-label="Food web adjacency matrix heatmap"
        >
          <rect
            x={padLeft}
            y={padTop}
            width={size * cell}
            height={size * cell}
            fill="#0c1218"
            stroke="#2c3b47"
          />
          {ordered.map((nd, row) => (
            <text
              key={nd.taxon_id}
              x={padLeft - 6}
              y={padTop + row * cell + 13}
              textAnchor="end"
              fill="#94a3b8"
              fontSize="10"
            >
              {nd.accepted_name.slice(0, 18)}
            </text>
          ))}
          {graph.edges.map((e) => {
            const r = idxMap.get(e.consumer_id);
            const c = idxMap.get(e.resource_id);
            if (r === undefined || c === undefined) return null;
            const alpha = Math.min(0.95, 0.25 + Math.log1p(e.weight) * 0.35);
            const hasCitationOnly = e.feeding_records === 0 && e.citation_records > 0;
            const color = hasCitationOnly
              ? `rgba(167, 139, 250, ${alpha})`
              : `rgba(34, 197, 94, ${alpha})`;
            return (
              <rect
                key={`${e.consumer_id}-${e.resource_id}`}
                x={padLeft + c * cell + 1}
                y={padTop + r * cell + 1}
                width={cell - 2}
                height={cell - 2}
                fill={color}
                style={{ cursor: 'pointer' }}
                onClick={() => onSelectEdge(e.consumer_id, e.resource_id)}
              >
                <title>
                  {e.consumer_id.replace('TL:', '')} -&gt; {e.resource_id.replace('TL:', '')} (wt{' '}
                  {e.weight.toFixed(2)})
                </title>
              </rect>
            );
          })}
        </svg>
      </div>
    </section>
  );
};
