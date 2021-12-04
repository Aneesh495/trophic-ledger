import React, { useEffect, useState } from 'react';
import { api } from '../api';
import type { PaleoDownsizingPayload } from '../types';

interface Props {
  biome: string;
}

export const TrophicDownsizingPanel: React.FC<Props> = ({ biome }) => {
  const [data, setData] = useState<PaleoDownsizingPayload | null>(null);

  useEffect(() => {
    api
      .paleoDownsizing(biome)
      .then(setData)
      .catch(() => {});
  }, [biome]);

  if (!data) {
    return <section className="panel">Comparing body-mass spectrum against Quaternary baseline...</section>;
  }

  return (
    <section className="panel" aria-label="Trophic Downsizing and Defaunation Cascades">
      <div className="panel-header">
        <div>
          <h2>Trophic Downsizing &amp; Size-Selective Defaunation ({biome})</h2>
          <p className="muted">
            Quaternary megafaunal apex mass truncation (Smith et al. 2018) and secondary co-extinction R50
          </p>
        </div>
      </div>

      <div className="kpi-strip">
        <div className="kpi-pill">
          <span className="label">Modern Max Mass</span>
          <span className="value">{(data.downsizing.modern_max_mass_g / 1000).toFixed(1)} kg</span>
        </div>
        <div className="kpi-pill">
          <span className="label">Quaternary Max Mass</span>
          <span className="value">{(data.downsizing.quaternary_max_mass_g / 1000).toFixed(0)} kg</span>
        </div>
        <div className="kpi-pill">
          <span className="label">Apex Truncation</span>
          <span className="value">{data.downsizing.apex_truncation_orders_of_magnitude.toFixed(2)} dex</span>
        </div>
        <div className="kpi-pill">
          <span className="label">Size-Selective R50</span>
          <span className="value">{data.defaunation.r50_size_selective.toFixed(3)}</span>
        </div>
      </div>

      <h3 style={{ marginTop: 14 }}>Functional Guild Response Diversity &amp; Single Points of Failure</h3>
      <table className="data-table">
        <thead>
          <tr>
            <th>Trophic Guild</th>
            <th>Species</th>
            <th>Log10 Mass Span</th>
            <th>Response Diversity</th>
            <th>Vulnerability Flag</th>
          </tr>
        </thead>
        <tbody>
          {data.guild_redundancy.map((g) => (
            <tr key={g.guild}>
              <td>{g.guild}</td>
              <td className="mono">{g.species_count}</td>
              <td className="mono">{g.log10_mass_span.toFixed(2)}</td>
              <td className="mono">{g.response_diversity_score.toFixed(2)}</td>
              <td>{g.single_point_of_failure ? 'LOW REDUNDANCY (<=2 spp)' : 'Buffered'}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </section>
  );
};
