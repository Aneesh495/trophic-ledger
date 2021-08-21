import React, { useEffect, useState } from 'react';

interface NullBench {
  model_kind: string;
  observed_modularity: number;
  null_modularity_mean: number;
  modularity_z_score: number;
  observed_omnivory: number;
  null_omnivory_mean: number;
  omnivory_z_score: number;
  observed_max_tl: number;
  null_max_tl_mean: number;
  max_tl_z_score: number;
}

interface EnaPayload {
  total_system_throughput: number;
  ascendency: number;
  development_capacity: number;
  system_overhead: number;
  relative_ascendency: number;
  finn_cycling_index: number;
  keystone_rankings: {
    taxon_id: string;
    accepted_name: string;
    overall_effect_epsilon: number;
    biomass_proportion: number;
    keystone_index: number;
  }[];
}

export const EnaAndNullPanel: React.FC<{ biome: string }> = ({ biome }) => {
  const [nulls, setNulls] = useState<{ niche: NullBench; degree_preserving: NullBench } | null>(null);
  const [ena, setEna] = useState<EnaPayload | null>(null);

  useEffect(() => {
    fetch(`/api/web/null_models?biome=${encodeURIComponent(biome)}`)
      .then((r) => r.json())
      .then(setNulls)
      .catch(() => setNulls(null));
    fetch(`/api/web/ena?biome=${encodeURIComponent(biome)}`)
      .then((r) => r.json())
      .then(setEna)
      .catch(() => setEna(null));
  }, [biome]);

  return (
    <div className="grid-2">
      <div className="panel">
        <h2>Ecological Network Analysis (Ulanowicz &amp; Keystones)</h2>
        {ena ? (
          <>
            <div className="kpi-strip" style={{ marginBottom: 14 }}>
              <div className="kpi-pill">
                <span className="label">Throughput</span>
                <span className="value">{ena.total_system_throughput.toFixed(1)}</span>
              </div>
              <div className="kpi-pill">
                <span className="label">Rel. Ascendency</span>
                <span className="value">{(ena.relative_ascendency * 100).toFixed(1)}%</span>
              </div>
              <div className="kpi-pill">
                <span className="label">Finn Cycling</span>
                <span className="value">{(ena.finn_cycling_index * 100).toFixed(2)}%</span>
              </div>
            </div>

            <h3>Libralato Keystone Rankings (Mixed Trophic Impact)</h3>
            <table className="data-table">
              <thead>
                <tr>
                  <th>Taxon</th>
                  <th>Overall Impact</th>
                  <th>Biomass Share</th>
                  <th>Keystone Index</th>
                </tr>
              </thead>
              <tbody>
                {ena.keystone_rankings.slice(0, 10).map((k) => (
                  <tr key={k.taxon_id}>
                    <td>{k.accepted_name}</td>
                    <td className="mono">{k.overall_effect_epsilon.toFixed(3)}</td>
                    <td className="mono">{(k.biomass_proportion * 100).toFixed(1)}%</td>
                    <td className="mono">{k.keystone_index.toFixed(3)}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </>
        ) : (
          <p>Loading ENA flow metrics...</p>
        )}
      </div>

      <div className="panel">
        <h2>Niche &amp; Degree-Preserving Null Model Benchmarks</h2>
        {nulls ? (
          <table className="data-table">
            <thead>
              <tr>
                <th>Null Ensemble</th>
                <th>Metric</th>
                <th>Observed</th>
                <th>Null Mean</th>
                <th>Z-Score</th>
              </tr>
            </thead>
            <tbody>
              {[nulls.niche, nulls.degree_preserving].map((b) => (
                <React.Fragment key={b.model_kind}>
                  <tr>
                    <td>{b.model_kind}</td>
                    <td>Modularity Q</td>
                    <td className="mono">{b.observed_modularity.toFixed(3)}</td>
                    <td className="mono">{b.null_modularity_mean.toFixed(3)}</td>
                    <td className="mono">{b.modularity_z_score.toFixed(2)}</td>
                  </tr>
                  <tr>
                    <td>{b.model_kind}</td>
                    <td>Omnivory Index</td>
                    <td className="mono">{b.observed_omnivory.toFixed(3)}</td>
                    <td className="mono">{b.null_omnivory_mean.toFixed(3)}</td>
                    <td className="mono">{b.omnivory_z_score.toFixed(2)}</td>
                  </tr>
                  <tr>
                    <td>{b.model_kind}</td>
                    <td>Max Trophic Level</td>
                    <td className="mono">{b.observed_max_tl.toFixed(3)}</td>
                    <td className="mono">{b.null_max_tl_mean.toFixed(3)}</td>
                    <td className="mono">{b.max_tl_z_score.toFixed(2)}</td>
                  </tr>
                </React.Fragment>
              ))}
            </tbody>
          </table>
        ) : (
          <p>Loading null model ensembles...</p>
        )}
      </div>
    </div>
  );
};
