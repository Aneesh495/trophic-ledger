import React, { useEffect, useState } from 'react';
import { api } from '../api';
import type { ShapleyInteractionPayload } from '../types';

export const ShapleyPairMatrix: React.FC = () => {
  const [data, setData] = useState<ShapleyInteractionPayload | null>(null);

  useEffect(() => {
    api
      .shapleyPairMatrix()
      .then(setData)
      .catch(() => {});
  }, []);

  if (!data || data.pair_contributions.length === 0) {
    return null;
  }

  return (
    <section className="panel" aria-label="Pairwise Feature Interaction Decomposition">
      <div className="panel-header">
        <div>
          <h2>Pairwise Feature Interactions (Trait × Sampling Effort Decoupling)</h2>
          <p className="muted">
            Finite-difference second-order interaction strengths isolating morphological signal from observation propensity
          </p>
        </div>
        <span className="badge-ok">Base Logit: {data.base_logit.toFixed(3)}</span>
      </div>

      <table className="data-table">
        <thead>
          <tr>
            <th>Feature A</th>
            <th>Feature B</th>
            <th>Hessian Strength</th>
            <th>Effort Coupling</th>
          </tr>
        </thead>
        <tbody>
          {data.pair_contributions.slice(0, 10).map((r) => (
            <tr key={`${r.feature_a}-${r.feature_b}`}>
              <td className="mono">{r.feature_a}</td>
              <td className="mono">{r.feature_b}</td>
              <td className="mono">{r.interaction_strength.toFixed(4)}</td>
              <td>{r.decouples_effort_bias ? 'Trait × Effort Boundary' : 'Pure Trait/Graph Pair'}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </section>
  );
};
