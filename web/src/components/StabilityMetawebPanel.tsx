import React, { useEffect, useState } from 'react';
import { api } from '../api';
import type { StabilityMetawebPayload } from '../types';

interface Props {
  biome: string;
}

export const StabilityMetawebPanel: React.FC<Props> = ({ biome }) => {
  const [data, setData] = useState<StabilityMetawebPayload | null>(null);

  useEffect(() => {
    api
      .stabilityMetaweb(biome)
      .then(setData)
      .catch(() => {});
  }, [biome]);

  if (!data) {
    return <section className="panel">Evaluating May complexity bound, Yodzis press sensitivity, and metaweb realization...</section>;
  }

  return (
    <section className="panel" aria-label="May Complexity, Yodzis Press Sensitivity and Metaweb Realization">
      <div className="panel-header">
        <div>
          <h2>May Complexity Bound, Yodzis Press Sensitivity &amp; Metaweb Realization ({biome})</h2>
          <p className="muted">
            Random-matrix stability criterion σ√(SC) &lt; d, inverse community Jacobian S=(-J)⁻¹, and Poisot link realization
          </p>
        </div>
        <span className={data.may.satisfies_may_bound ? 'badge-ok' : 'badge-warning'}>
          {data.may.satisfies_may_bound ? 'MAY BOUND SATISFIED' : 'COMPLEXITY > SELF-REGULATION'}
        </span>
      </div>

      <div className="kpi-strip">
        <div className="kpi-pill">
          <span className="label">May Product σ√(SC)</span>
          <span className="value">{data.may.may_complexity_product.toFixed(3)}</span>
        </div>
        <div className="kpi-pill">
          <span className="label">Self-Regulation d</span>
          <span className="value">{data.may.mean_self_regulation_d.toFixed(3)}</span>
        </div>
        <div className="kpi-pill">
          <span className="label">Structural Feasibility Ω</span>
          <span className="value">{data.feasibility.normalized_feasibility_omega.toFixed(3)}</span>
        </div>
        <div className="kpi-pill">
          <span className="label">Metaweb Realization</span>
          <span className="value">{(data.metaweb.link_realization_fraction * 100).toFixed(1)}%</span>
        </div>
        <div className="kpi-pill">
          <span className="label">Yodzis Indeterminacy</span>
          <span className="value">{(data.yodzis.indeterminacy_fraction * 100).toFixed(1)}%</span>
        </div>
      </div>

      {data.yodzis.dominant_indirect_effects.length > 0 && (
        <table className="data-table" style={{ marginTop: 12 }}>
          <thead>
            <tr>
              <th>Perturbed Taxon</th>
              <th>Affected Target</th>
              <th>Net Press Sensitivity</th>
              <th>Indirect Regime</th>
            </tr>
          </thead>
          <tbody>
            {data.yodzis.dominant_indirect_effects.slice(0, 8).map((eff) => (
              <tr key={`${eff.perturbed_taxon_id}-${eff.target_taxon_id}`}>
                <td>{eff.perturbed_taxon_id.replace('TL:', '')}</td>
                <td>{eff.target_taxon_id.replace('TL:', '')}</td>
                <td className="mono">{eff.net_press_sensitivity.toFixed(3)}</td>
                <td>{eff.sign_direction}</td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </section>
  );
};
