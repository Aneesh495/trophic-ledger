import React, { useEffect, useState } from 'react';
import { api } from '../api';
import type { VennAbersPayload } from '../types';

export const ConformalCalibrationPanel: React.FC = () => {
  const [data, setData] = useState<VennAbersPayload | null>(null);

  useEffect(() => {
    api
      .vennAbersDiagnostics()
      .then(setData)
      .catch(() => {});
  }, []);

  if (!data) {
    return null;
  }

  return (
    <section className="panel" aria-label="Inductive Venn-Abers Multiprobability Calibration">
      <div className="panel-header">
        <div>
          <h2>Venn-Abers Finite-Sample Multiprobability Intervals</h2>
          <p className="muted">
            Distribution-free [p0, p1] lower/upper epistemic confidence bands guaranteeing valid calibration
          </p>
        </div>
        <span className="badge-ok">Minimax Brier: {data.mean_brier_minimax.toFixed(4)}</span>
      </div>

      <div className="kpi-strip">
        <div className="kpi-pill">
          <span className="label">Calibration N</span>
          <span className="value">{data.calibration_size}</span>
        </div>
        <div className="kpi-pill">
          <span className="label">Mean Interval Width</span>
          <span className="value">{data.mean_interval_width.toFixed(4)}</span>
        </div>
        <div className="kpi-pill">
          <span className="label">Minimax Accuracy</span>
          <span className="value">{(data.empirical_accuracy_minimax * 100).toFixed(1)}%</span>
        </div>
      </div>

      <table className="data-table" style={{ marginTop: 12 }}>
        <thead>
          <tr>
            <th>Raw Score</th>
            <th>Lower p0</th>
            <th>Upper p1</th>
            <th>Minimax p</th>
            <th>Epistemic Width</th>
          </tr>
        </thead>
        <tbody>
          {data.sample_intervals.slice(0, 8).map((v, idx) => (
            <tr key={idx}>
              <td className="mono">{v.raw_score.toFixed(3)}</td>
              <td className="mono">{v.lower_probability_p0.toFixed(3)}</td>
              <td className="mono">{v.upper_probability_p1.toFixed(3)}</td>
              <td className="mono">{v.minimax_probability.toFixed(3)}</td>
              <td className="mono">{v.epistemic_width.toFixed(3)}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </section>
  );
};
