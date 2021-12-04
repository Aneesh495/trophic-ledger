import React, { useEffect, useState } from 'react';
import { api } from '../api';
import type { ConservationReservePayload } from '../types';

interface Props {
  biome: string;
}

export const ConservationReservePanel: React.FC<Props> = ({ biome }) => {
  const [data, setData] = useState<ConservationReservePayload | null>(null);

  useEffect(() => {
    api
      .conservationPlan(biome)
      .then(setData)
      .catch(() => {});
  }, [biome]);

  if (!data) {
    return <section className="panel">Solving reserve complementarity and trophic viability...</section>;
  }

  return (
    <section className="panel" aria-label="Spatial Reserve Selection and Trophic Viability">
      <div className="panel-header">
        <div>
          <h2>Reserve Complementarity &amp; Food-Web Viability ({biome})</h2>
          <p className="muted">
            Minimum-set cost-weighted spatial reserve prioritization and prey-buffered species persistence
          </p>
        </div>
        <span className="badge-ok">
          Coverage: {(data.reserve_plan.representation_fraction * 100).toFixed(1)}% (
          {data.reserve_plan.selected_units.length} planning units)
        </span>
      </div>

      <div className="kpi-strip">
        <div className="kpi-pill">
          <span className="label">Selected Units</span>
          <span className="value">{data.reserve_plan.selected_units.join(', ') || 'None'}</span>
        </div>
        <div className="kpi-pill">
          <span className="label">Reserve Area</span>
          <span className="value">{data.reserve_plan.total_selected_area_km2.toFixed(0)} km²</span>
        </div>
        <div className="kpi-pill">
          <span className="label">Mean Viability</span>
          <span className="value">{data.viability.mean_viability.toFixed(3)}</span>
        </div>
        <div className="kpi-pill">
          <span className="label">Brittle Specialists</span>
          <span className="value">{data.viability.brittle_specialist_count}</span>
        </div>
      </div>

      <table className="data-table" style={{ marginTop: 12 }}>
        <thead>
          <tr>
            <th>Most Vulnerable Taxon</th>
            <th>Prey Support</th>
            <th>Viability Score</th>
            <th>Tier</th>
          </tr>
        </thead>
        <tbody>
          {data.viability.scores.slice(0, 8).map((s) => (
            <tr key={s.taxon_id}>
              <td>{s.accepted_name}</td>
              <td className="mono">{s.prey_redundancy_count}</td>
              <td className="mono">{s.geometric_viability_score.toFixed(3)}</td>
              <td>{s.conservation_tier}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </section>
  );
};
