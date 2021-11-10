import React, { useEffect, useState } from 'react';
import { api } from '../api';
import type { IsotopeSolvePayload } from '../types';

const PREY_SIGNATURES = [
  { label: 'Odocoileus hemionus', d13c: -26.8, d15n: 4.5, color: '#22c55e' },
  { label: 'Myodes rutilus', d13c: -24.1, d15n: 5.0, color: '#38bdf8' },
  { label: 'Lepus americanus', d13c: -27.4, d15n: 4.0, color: '#a78bfa' },
];

export const IsotopeMixerPanel: React.FC = () => {
  const [consumer, setConsumer] = useState('TL:Vulpes_vulpes');
  const [d13c, setD13c] = useState(-25.1);
  const [d15n, setD15n] = useState(8.05);
  const [data, setData] = useState<IsotopeSolvePayload | null>(null);
  const [loading, setLoading] = useState(false);

  const runMixer = () => {
    setLoading(true);
    api
      .isotopeSolve(consumer, d13c, d15n)
      .then((res) => setData(res))
      .catch(() => {})
      .finally(() => setLoading(false));
  };

  useEffect(() => {
    runMixer();
  }, []);

  const toX = (c: number) => 55 + ((c - -29.0) / 7.0) * 340;
  const toY = (n: number) => 225 - ((n - 2.5) / 7.5) * 195;

  return (
    <section className="panel" aria-label="Bayesian Stable Isotope Diet Mixing Solver">
      <div className="panel-header">
        <div>
          <h2>Bayesian Stable Isotope Diet Mixer (δ¹³C / δ¹⁵N)</h2>
          <p className="muted">
            CLR-simplex MCMC mixing with TDF uncertainty and strict{' '}
            <code>ModelHypothesis</code> provenance isolation
          </p>
        </div>
        <button type="button" onClick={runMixer} disabled={loading}>
          {loading ? 'Sampling MCMC...' : 'Re-run Posterior'}
        </button>
      </div>

      <div className="controls-row">
        <label className="control-group">
          Consumer Taxon ID
          <input
            type="text"
            value={consumer}
            onChange={(e) => setConsumer(e.target.value)}
          />
        </label>
        <label className="control-group">
          Observed δ¹³C ({d13c.toFixed(2)}‰)
          <input
            type="range"
            min={-28.2}
            max={-23.2}
            step={0.05}
            value={d13c}
            onChange={(e) => setD13c(Number(e.target.value))}
          />
        </label>
        <label className="control-group">
          Observed δ¹⁵N ({d15n.toFixed(2)}‰)
          <input
            type="range"
            min={6.5}
            max={9.5}
            step={0.05}
            value={d15n}
            onChange={(e) => setD15n(Number(e.target.value))}
          />
        </label>
      </div>

      {data && (
        <div className="grid-2" style={{ marginTop: 14 }}>
          <div>
            <h3>Isotope Mixing Polygon (TDF-corrected)</h3>
            <svg viewBox="0 0 430 260" className="chart-svg" role="img" aria-label="Isotope mixing biplot">
              <line x1={55} y1={225} x2={400} y2={225} stroke="#475569" strokeWidth={1.2} />
              <line x1={55} y1={25} x2={55} y2={225} stroke="#475569" strokeWidth={1.2} />
              <polygon
                points={PREY_SIGNATURES.map((s) => `${toX(s.d13c + 0.4)},${toY(s.d15n + 3.4)}`).join(' ')}
                fill="rgba(56,189,248,0.12)"
                stroke="#38bdf8"
                strokeDasharray="4,3"
                strokeWidth={1.5}
              />
              {PREY_SIGNATURES.map((s) => {
                const cx = toX(s.d13c + 0.4);
                const cy = toY(s.d15n + 3.4);
                return (
                  <g key={s.label}>
                    <circle cx={cx} cy={cy} r={6} fill={s.color} />
                    <text x={cx + 8} y={cy + 4} fill="#cbd5e1" fontSize="10">
                      {s.label}
                    </text>
                  </g>
                );
              })}
              <circle
                cx={toX(data.posterior.observed_d13c)}
                cy={toY(data.posterior.observed_d15n)}
                r={7}
                fill="#f43f5e"
                stroke="#fff"
                strokeWidth={1.5}
              />
              <text
                x={toX(data.posterior.observed_d13c) + 10}
                y={toY(data.posterior.observed_d15n) - 4}
                fill="#fda4af"
                fontSize="11"
                fontWeight="600"
              >
                Consumer Obs
              </text>
              <text x={200} y={248} fill="#94a3b8" fontSize="11">
                δ¹³C (‰ VPDB)
              </text>
              <text x={12} y={130} fill="#94a3b8" fontSize="11" transform="rotate(-90 12 130)">
                δ¹⁵N (‰ AIR)
              </text>
            </svg>
            <p className="muted" style={{ fontSize: '0.82rem' }}>
              Convergence max R̂ = <strong>{data.posterior.max_rhat.toFixed(3)}</strong> | Acceptance{' '}
              {(data.posterior.acceptance_rate * 100).toFixed(1)}% | Mahalanobis residual{' '}
              {data.posterior.mahalanobis_residual.toFixed(3)}
            </p>
          </div>

          <div>
            <h3>Posterior Diet Fractions &amp; Layman Niche Width</h3>
            <table className="data-table">
              <thead>
                <tr>
                  <th>Prey Source</th>
                  <th>Mean</th>
                  <th>95% CrI</th>
                  <th>R̂</th>
                </tr>
              </thead>
              <tbody>
                {data.posterior.fractions.map((f) => (
                  <tr key={f.prey_taxon_id}>
                    <td>{f.prey_label}</td>
                    <td className="mono">{(f.mean * 100).toFixed(1)}%</td>
                    <td className="mono">
                      [{(f.q025 * 100).toFixed(1)}%, {(f.q975 * 100).toFixed(1)}%]
                    </td>
                    <td className="mono">{f.gelman_rubin_rhat.toFixed(3)}</td>
                  </tr>
                ))}
              </tbody>
            </table>

            <div className="kpi-strip" style={{ marginTop: 12 }}>
              <div className="kpi-pill">
                <span className="label">Nitrogen Range (NR)</span>
                <span className="value">{data.layman_niche.nitrogen_range_nr.toFixed(2)}‰</span>
              </div>
              <div className="kpi-pill">
                <span className="label">Carbon Range (CR)</span>
                <span className="value">{data.layman_niche.carbon_range_cr.toFixed(2)}‰</span>
              </div>
              <div className="kpi-pill">
                <span className="label">Convex Hull Area</span>
                <span className="value">{data.layman_niche.convex_hull_area_ta.toFixed(2)}</span>
              </div>
            </div>

            <p className="badge-warning" style={{ marginTop: 10 }}>
              {data.provenance_bridge.provenance_note}
            </p>
          </div>
        </div>
      )}
    </section>
  );
};
