import React from 'react';
import type { BenchmarkSummaryPayload } from '../types';

export const CalibrationDiagnostics: React.FC<{ benchmark: BenchmarkSummaryPayload | null }> = ({
  benchmark,
}) => {
  if (!benchmark || benchmark.entries.length === 0) {
    return null;
  }

  const mlpEntry =
    benchmark.entries.find((e) => e.model_kind === 'graph_trait_mlp') ?? benchmark.entries[0];
  const baseEntry =
    benchmark.entries.find(
      (e) =>
        e.model_kind === 'abundance_taxonomy_baseline' &&
        e.holdout_kind === mlpEntry.holdout_kind &&
        e.seed === mlpEntry.seed
    ) ?? benchmark.entries[0];

  const size = 280;
  const pad = 34;
  const inner = size - 2 * pad;

  return (
    <div className="panel" style={{ marginTop: 18 }}>
      <h3>Reliability Calibration Curve ({mlpEntry.holdout_kind})</h3>
      <div style={{ display: 'flex', flexWrap: 'wrap', gap: 20, alignItems: 'center' }}>
        <svg
          width={size}
          height={size}
          viewBox={`0 0 ${size} ${size}`}
          style={{ background: '#0b1014', borderRadius: 8, border: '1px solid #2c3b47' }}
          role="img"
          aria-label="Predicted probability vs empirical positive rate calibration curve"
        >
          <line
            x1={pad}
            y1={pad + inner}
            x2={pad + inner}
            y2={pad}
            stroke="#475569"
            strokeDasharray="4 4"
          />
          {mlpEntry.metrics.reliability_bins.map((b) => {
            const x = pad + b.mean_predicted * inner;
            const y = pad + inner - b.empirical_positive_rate * inner;
            return (
              <circle
                key={`mlp-${b.bin_index}`}
                cx={x}
                cy={y}
                r={Math.min(8, 3 + Math.sqrt(b.count))}
                fill="#38bdf8"
              />
            );
          })}
          {baseEntry.metrics.reliability_bins.map((b) => {
            const x = pad + b.mean_predicted * inner;
            const y = pad + inner - b.empirical_positive_rate * inner;
            return (
              <rect
                key={`base-${b.bin_index}`}
                x={x - 3}
                y={y - 3}
                width={6}
                height={6}
                fill="#f59e0b"
              />
            );
          })}
          <text x={size / 2} y={size - 8} textAnchor="middle" fill="#8b9eb0" fontSize="10">
            Predicted Probability
          </text>
          <text
            x={12}
            y={size / 2}
            textAnchor="middle"
            transform={`rotate(-90 12 ${size / 2})`}
            fill="#8b9eb0"
            fontSize="10"
          >
            Empirical Positive Rate
          </text>
        </svg>

        <div style={{ fontSize: '0.86rem', color: '#cbd5e1' }}>
          <div>
            <span className="badge" style={{ background: 'rgba(56,189,248,0.2)', color: '#38bdf8' }}>
              Graph+Trait MLP
            </span>{' '}
            ECE: <span className="mono">{mlpEntry.metrics.ece.toFixed(4)}</span> | Brier:{' '}
            <span className="mono">{mlpEntry.metrics.brier_score.toFixed(4)}</span>
          </div>
          <div style={{ marginTop: 8 }}>
            <span className="badge coocc">Abundance+Taxonomy Baseline</span> ECE:{' '}
            <span className="mono">{baseEntry.metrics.ece.toFixed(4)}</span> | Brier:{' '}
            <span className="mono">{baseEntry.metrics.brier_score.toFixed(4)}</span>
          </div>
          <div style={{ marginTop: 8, color: '#8b9eb0' }}>
            Measured Negative Control FPR@0.5:{' '}
            <span className="mono">{(mlpEntry.metrics.measured_neg_fpr_at_05 * 100).toFixed(1)}%</span>
          </div>
        </div>
      </div>
    </div>
  );
};
