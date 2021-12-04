import React, { useEffect, useState } from 'react';
import { api } from '../api';
import type { MorrisSensitivityPayload } from '../types';

interface Props {
  biome: string;
}

export const SensitivityMorrisPanel: React.FC<Props> = ({ biome }) => {
  const [data, setData] = useState<MorrisSensitivityPayload | null>(null);

  useEffect(() => {
    api
      .sensitivityMorris(biome)
      .then(setData)
      .catch(() => {});
  }, [biome]);

  if (!data) {
    return <section className="panel">Ranking biophysical ODE parameters via Morris elementary effects...</section>;
  }

  return (
    <section className="panel" aria-label="Morris Parameter Sensitivity Ranking">
      <div className="panel-header">
        <div>
          <h2>Morris Elementary-Effects Parameter Sensitivity ({biome})</h2>
          <p className="muted">
            Ranks biophysical drivers of projected biomass variance (baseline {data.baseline_biomass_g_m2.toFixed(1)} g/m²)
          </p>
        </div>
      </div>

      <table className="data-table">
        <thead>
          <tr>
            <th>Biophysical Parameter</th>
            <th>Morris μ*</th>
            <th>Nonlinearity σ</th>
            <th>Classification</th>
          </tr>
        </thead>
        <tbody>
          {data.ranked_parameters.map((p) => (
            <tr key={p.parameter_name}>
              <td className="mono">{p.parameter_name}</td>
              <td className="mono">{p.mu_star_abs_mean.toFixed(3)}</td>
              <td className="mono">{p.sigma_sd.toFixed(3)}</td>
              <td>{p.sensitivity_class}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </section>
  );
};
