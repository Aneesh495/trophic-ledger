import React, { useEffect, useState } from 'react';
import { api } from '../api';
import type { TimeseriesMismatchPayload } from '../types';

interface Props {
  biome: string;
}

export const PhenologyShiftsPanel: React.FC<Props> = ({ biome }) => {
  const [cutoffYear, setCutoffYear] = useState(2005);
  const [data, setData] = useState<TimeseriesMismatchPayload | null>(null);

  useEffect(() => {
    api
      .timeseriesMismatch(biome, cutoffYear)
      .then((res) => setData(res))
      .catch(() => {});
  }, [biome, cutoffYear]);

  if (!data) {
    return <section className="panel">Loading phenological mismatch and epoch beta partition...</section>;
  }

  const pairs = data.phenology_mismatch.annual_pairs;
  const minY = pairs[0]?.year ?? 2000;
  const maxY = pairs[pairs.length - 1]?.year ?? 2022;
  const toX = (yr: number) => 50 + ((yr - minY) / Math.max(1, maxY - minY)) * 490;
  const toY = (doy: number) => 200 - ((doy - 125) / 28) * 165;

  const conPath = pairs
    .map((p, idx) => `${idx === 0 ? 'M' : 'L'}${toX(p.year).toFixed(1)},${toY(p.consumer_mean_doy).toFixed(1)}`)
    .join(' ');
  const resPath = pairs
    .map((p, idx) => `${idx === 0 ? 'M' : 'L'}${toX(p.year).toFixed(1)},${toY(p.resource_mean_doy).toFixed(1)}`)
    .join(' ');

  return (
    <section className="panel" aria-label="Phenology Mismatch and Shifting Baseline Beta Diversity">
      <div className="panel-header">
        <div>
          <h2>Phenological Trophic Mismatch &amp; Shifting Baselines ({biome})</h2>
          <p className="muted">
            Circular DOY drift across warming decades and Baselga (2010) Sorensen turnover vs nestedness
          </p>
        </div>
        <label className="control-group">
          Historical Epoch Cutoff ({cutoffYear})
          <input
            type="range"
            min={1985}
            max={2018}
            value={cutoffYear}
            onChange={(e) => setCutoffYear(Number(e.target.value))}
          />
        </label>
      </div>

      <div className="grid-2">
        <div>
          <h3>Consumer vs Resource Peak Emergence (Day of Year)</h3>
          <svg viewBox="0 0 560 230" className="chart-svg" role="img" aria-label="Phenological shift curves">
            <line x1={50} y1={200} x2={545} y2={200} stroke="#475569" />
            <line x1={50} y1={25} x2={50} y2={200} stroke="#475569" />
            <path d={conPath} fill="none" stroke="#f59e0b" strokeWidth={2.5} />
            <path d={resPath} fill="none" stroke="#22c55e" strokeWidth={2.5} />
            <text x={360} y={38} fill="#f59e0b" fontSize="11">
              Consumer ({data.phenology_mismatch.consumer_shift_days_per_decade.toFixed(1)} d/dec)
            </text>
            <text x={360} y={56} fill="#22c55e" fontSize="11">
              Resource ({data.phenology_mismatch.resource_shift_days_per_decade.toFixed(1)} d/dec)
            </text>
          </svg>
        </div>

        <div>
          <h3>Baselga (2010) Era Beta-Diversity Partition (pre vs post {cutoffYear})</h3>
          <table className="data-table">
            <thead>
              <tr>
                <th>Layer</th>
                <th>Shared</th>
                <th>β_SOR</th>
                <th>β_SIM (Turnover)</th>
                <th>β_SNE (Nestedness)</th>
              </tr>
            </thead>
            <tbody>
              <tr>
                <td>Taxa</td>
                <td className="mono">{data.epoch_shift.taxon_beta.shared_items}</td>
                <td className="mono">{data.epoch_shift.taxon_beta.beta_sorensen.toFixed(3)}</td>
                <td className="mono">{data.epoch_shift.taxon_beta.beta_sim_turnover.toFixed(3)}</td>
                <td className="mono">{data.epoch_shift.taxon_beta.beta_sne_nestedness.toFixed(3)}</td>
              </tr>
              <tr>
                <td>Trophic Links</td>
                <td className="mono">{data.epoch_shift.edge_beta.shared_items}</td>
                <td className="mono">{data.epoch_shift.edge_beta.beta_sorensen.toFixed(3)}</td>
                <td className="mono">{data.epoch_shift.edge_beta.beta_sim_turnover.toFixed(3)}</td>
                <td className="mono">{data.epoch_shift.edge_beta.beta_sne_nestedness.toFixed(3)}</td>
              </tr>
            </tbody>
          </table>
          <p className="muted" style={{ fontSize: '0.84rem', marginTop: 10 }}>
            Historical records: <strong>{data.epoch_shift.historical_interactions}</strong> | Contemporary records:{' '}
            <strong>{data.epoch_shift.contemporary_interactions}</strong> | Mismatch drift:{' '}
            <strong>+{data.phenology_mismatch.mismatch_trend_days_per_decade.toFixed(2)} days/decade</strong>
          </p>
        </div>
      </div>
    </section>
  );
};
