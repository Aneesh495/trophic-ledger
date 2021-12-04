import React, { useEffect, useState } from 'react';
import { api } from '../api';
import type { MotifsControlPayload } from '../types';

interface Props {
  biome: string;
}

export const MotifCensusPanel: React.FC<Props> = ({ biome }) => {
  const [data, setData] = useState<MotifsControlPayload | null>(null);

  useEffect(() => {
    api
      .motifsControl(biome)
      .then(setData)
      .catch(() => {});
  }, [biome]);

  if (!data) {
    return <section className="panel">Evaluating 3-node triad motif z-scores...</section>;
  }

  const m = data.motifs;
  const rows = [
    { name: 'Tri-Trophic Chain (S1)', count: m.tri_trophic_chain_s1, z: m.z_s1_chain },
    { name: 'Omnivory Loop (S2)', count: m.omnivory_loop_s2, z: m.z_s2_omnivory },
    { name: 'Directed Cycle (S3)', count: m.cyclic_loop_s3, z: m.z_s3_cycle },
    { name: 'Exploitative Comp. (S4)', count: m.exploitative_competition_s4, z: m.z_s4_exploitative },
    { name: 'Apparent Comp. (S5)', count: m.apparent_competition_s5, z: m.z_s5_apparent },
  ];

  return (
    <section className="panel" aria-label="Triad Motif Profile and Structural Controllability">
      <div className="panel-header">
        <div>
          <h2>Triad Motif Census (S1-S5) &amp; Structural Controllability ({biome})</h2>
          <p className="muted">
            Stouffer configuration-model z-scores and Liu et al. minimum driver species fraction
          </p>
        </div>
        <span className="badge-ok">
          Driver Species N_D: {data.controllability.minimum_driver_species} / {data.controllability.total_species} (
          {(data.controllability.driver_fraction * 100).toFixed(1)}%)
        </span>
      </div>

      <table className="data-table">
        <thead>
          <tr>
            <th>Canonical Triad Motif</th>
            <th>Observed Triads</th>
            <th>Null Z-Score</th>
            <th>Representation</th>
          </tr>
        </thead>
        <tbody>
          {rows.map((r) => (
            <tr key={r.name}>
              <td>{r.name}</td>
              <td className="mono">{r.count}</td>
              <td className="mono">{r.z >= 0 ? `+${r.z.toFixed(2)}` : r.z.toFixed(2)}</td>
              <td>{r.z > 1.96 ? 'Over-represented' : r.z < -1.96 ? 'Under-represented' : 'Null-consistent'}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </section>
  );
};
