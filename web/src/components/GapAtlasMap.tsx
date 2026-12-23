import React from 'react';
import type { ObservationGapCell } from '../types';

interface Props {
  gaps: ObservationGapCell[];
}

export const GapAtlasMap: React.FC<Props> = ({ gaps }) => {
  const width = 760;
  const height = 380;

  const project = (lat: number, lon: number) => {
    const x = ((lon + 180) / 360) * width;
    const y = ((90 - lat) / 180) * height;
    return { x, y };
  };

  return (
    <div className="panel">
      <h2>Survey Coverage &amp; Observation-Gap Atlas</h2>
      <p style={{ color: '#8b9eb0', fontSize: '0.86rem' }}>
        Sensitive taxa are strictly quantized to coarse grid cells (&gt;= 1.0 degree) with raw point coordinates stripped prior to persistence and map rendering.
      </p>

      <svg
        viewBox={`0 0 ${width} ${height}`}
        style={{ width: '100%', height: 'auto', background: '#091118', borderRadius: 8, border: '1px solid #2c3b47', marginBottom: 14 }}
        role="img"
        aria-label="Equirectangular global survey and observation-gap grid map"
      >
        {[-60, -30, 0, 30, 60].map((lat) => {
          const y = ((90 - lat) / 180) * height;
          return <line key={lat} x1={0} y1={y} x2={width} y2={y} stroke="#17232e" />;
        })}
        {[-120, -60, 0, 60, 120].map((lon) => {
          const x = ((lon + 180) / 360) * width;
          return <line key={lon} x1={x} y1={0} x2={x} y2={height} stroke="#17232e" />;
        })}

        {gaps.map((cell) => {
          const { x, y } = project(cell.center_lat, cell.center_lon);
          const boxSize = Math.max(8, (cell.resolution_deg / 360) * width * 1.4);
          const fill = cell.generalized_for_sensitivity
            ? '#f43f5e'
            : cell.gap_priority_score > 3.0
              ? '#f59e0b'
              : '#22c55e';
          return (
            <g key={cell.grid_id}>
              <rect
                x={x - boxSize / 2}
                y={y - boxSize / 2}
                width={boxSize}
                height={boxSize}
                fill={fill}
                fillOpacity={0.55}
                stroke={fill}
                strokeWidth={1.2}
              >
                <title>
                  {cell.grid_id} ({cell.biome}) | obs={cell.observation_count}, feeding={cell.direct_feeding_count}, gap={cell.gap_priority_score.toFixed(2)}
                </title>
              </rect>
            </g>
          );
        })}
      </svg>

      <div style={{ maxHeight: 260, overflowY: 'auto' }}>
        <table className="data-table">
          <thead>
            <tr>
              <th>Grid Cell</th>
              <th>Biome</th>
              <th>Resolution</th>
              <th>Observations</th>
              <th>Direct Feeding</th>
              <th>Unverified (Co/Cit)</th>
              <th>Gap Priority</th>
            </tr>
          </thead>
          <tbody>
            {gaps.slice(0, 25).map((g) => (
              <tr key={g.grid_id}>
                <td className="mono">{g.grid_id}</td>
                <td>{g.biome}</td>
                <td className="mono">
                  {g.resolution_deg.toFixed(2)} deg{' '}
                  {g.generalized_for_sensitivity && <span className="badge sensitive">AGG</span>}
                </td>
                <td className="mono">{g.observation_count}</td>
                <td className="mono">{g.direct_feeding_count}</td>
                <td className="mono">{g.co_occurrence_only_count + g.citation_only_count}</td>
                <td className="mono">{g.gap_priority_score.toFixed(2)}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </div>
  );
};
