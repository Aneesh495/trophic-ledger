import React from 'react';
import type { BenchmarkSummaryPayload } from '../types';

interface Props {
  benchmark: BenchmarkSummaryPayload | null;
}

export const BenchmarkPanel: React.FC<Props> = ({ benchmark }) => {
  if (!benchmark) {
    return <div className="panel">Loading multi-seed benchmark summary...</div>;
  }

  const sampleEntry = benchmark.entries.find((e) => e.model_kind === 'graph_trait_mlp') ?? benchmark.entries[0];

  return (
    <div className="grid-2">
      <div className="panel">
        <h2>Relation Predictor Benchmarks ({benchmark.seeds.length} Seeds)</h2>
        <p style={{ color: '#8b9eb0', fontSize: '0.86rem' }}>
          Evaluated across Geographic Realm Holdout, Taxonomic Family Holdout, and disjoint Survey-Fold Splits with effort-propensity weighting and measured negative controls.
        </p>
        <table className="data-table">
          <thead>
            <tr>
              <th>Holdout</th>
              <th>Model</th>
              <th>AUROC (mean +/- SD)</th>
              <th>AUPRC</th>
              <th>ECE</th>
              <th>P@10%</th>
            </tr>
          </thead>
          <tbody>
            {benchmark.aggregates.map((a, i) => (
              <tr key={i}>
                <td>{a.holdout_kind}</td>
                <td>{a.model_kind}</td>
                <td className="mono">
                  {a.auroc_mean.toFixed(3)} +/- {a.auroc_sd.toFixed(3)}
                </td>
                <td className="mono">{a.auprc_mean.toFixed(3)}</td>
                <td className="mono">{a.ece_mean.toFixed(3)}</td>
                <td className="mono">{(a.precision_10pct_mean * 100).toFixed(1)}%</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>

      <div className="panel">
        <h2>Calibration &amp; Failure by Species Coverage</h2>
        {sampleEntry && (
          <>
            <h3>Coverage Stratification ({sampleEntry.model_kind} / {sampleEntry.holdout_kind})</h3>
            <table className="data-table" style={{ marginBottom: 16 }}>
              <thead>
                <tr>
                  <th>Coverage Bucket</th>
                  <th>Pairs</th>
                  <th>Positives</th>
                  <th>Brier Score</th>
                  <th>Recall@0.5</th>
                </tr>
              </thead>
              <tbody>
                {sampleEntry.metrics.by_species_coverage.map((b) => (
                  <tr key={b.bucket_name}>
                    <td className="mono">{b.bucket_name}</td>
                    <td className="mono">{b.count}</td>
                    <td className="mono">{b.positive_count}</td>
                    <td className="mono">{b.brier_score.toFixed(4)}</td>
                    <td className="mono">{(b.recall_at_05 * 100).toFixed(1)}%</td>
                  </tr>
                ))}
              </tbody>
            </table>

            <h3>Reliability Bins</h3>
            <table className="data-table">
              <thead>
                <tr>
                  <th>Bin</th>
                  <th>Count</th>
                  <th>Mean Pred P</th>
                  <th>Empirical Positive Rate</th>
                </tr>
              </thead>
              <tbody>
                {sampleEntry.metrics.reliability_bins.map((bin) => (
                  <tr key={bin.bin_index}>
                    <td className="mono">{bin.bin_index}</td>
                    <td className="mono">{bin.count}</td>
                    <td className="mono">{bin.mean_predicted.toFixed(3)}</td>
                    <td className="mono">{bin.empirical_positive_rate.toFixed(3)}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </>
        )}
      </div>
    </div>
  );
};
