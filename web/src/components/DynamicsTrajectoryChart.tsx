import React, { useEffect, useState } from 'react';

interface IncoherencePayload {
  web_label: string;
  trophic_incoherence_q: number;
  mean_trophic_distance: number;
  basal_edge_fraction: number;
  algebraic_connectivity: number;
  spectral_gap_ratio: number;
}

interface BifurcationPoint {
  carrying_capacity: number;
  surviving_species: number;
  total_final_biomass: number;
  tail_oscillation_cv: number;
  spectral_abscissa: number;
  oscillatory_regime: boolean;
}

interface BifurcationPayload {
  web_label: string;
  points: BifurcationPoint[];
  critical_destabilization_k: number | null;
}

export const DynamicsTrajectoryChart: React.FC<{ biome: string }> = ({ biome }) => {
  const [incoh, setIncoh] = useState<IncoherencePayload | null>(null);
  const [bif, setBif] = useState<BifurcationPayload | null>(null);

  useEffect(() => {
    fetch(`/api/web/incoherence?biome=${encodeURIComponent(biome)}`)
      .then((r) => (r.ok ? r.json() : null))
      .then(setIncoh)
      .catch(() => setIncoh(null));
    fetch(`/api/dynamics/bifurcation?biome=${encodeURIComponent(biome)}`)
      .then((r) => (r.ok ? r.json() : null))
      .then(setBif)
      .catch(() => setBif(null));
  }, [biome]);

  const width = 540;
  const height = 220;
  const pad = 34;

  const points = bif?.points ?? [];
  const maxBm = Math.max(10, ...points.map((p) => p.total_final_biomass));
  const minK = points.length > 0 ? points[0].carrying_capacity : 20;
  const maxK = points.length > 0 ? points[points.length - 1].carrying_capacity : 240;

  return (
    <div className="grid-2" style={{ marginTop: 18 }}>
      <div className="panel">
        <h3>Trophic Incoherence &amp; Spectral Connectivity</h3>
        {incoh ? (
          <div className="kpi-strip">
            <div className="kpi-pill">
              <span className="label">Incoherence q</span>
              <span className="value">{incoh.trophic_incoherence_q.toFixed(4)}</span>
            </div>
            <div className="kpi-pill">
              <span className="label">Mean TL Step</span>
              <span className="value">{incoh.mean_trophic_distance.toFixed(3)}</span>
            </div>
            <div className="kpi-pill">
              <span className="label">Basal Edge Share</span>
              <span className="value">{(incoh.basal_edge_fraction * 100).toFixed(1)}%</span>
            </div>
            <div className="kpi-pill">
              <span className="label">Algebraic Conn.</span>
              <span className="value">{incoh.algebraic_connectivity.toFixed(4)}</span>
            </div>
          </div>
        ) : (
          <p style={{ color: '#8b9eb0' }}>Loading trophic incoherence metrics...</p>
        )}
      </div>

      <div className="panel">
        <h3>Enrichment Paradox Bifurcation Sweep (Carrying Capacity K)</h3>
        {bif && points.length > 0 ? (
          <>
            <svg
              viewBox={`0 0 ${width} ${height}`}
              style={{ width: '100%', height: 'auto', background: '#0b1014', borderRadius: 8, border: '1px solid #2c3b47' }}
              role="img"
              aria-label="Biomass and stability across enrichment carrying capacity K"
            >
              {points.map((pt, idx) => {
                const x = pad + ((pt.carrying_capacity - minK) / Math.max(1, maxK - minK)) * (width - 2 * pad);
                const y = height - pad - (pt.total_final_biomass / maxBm) * (height - 2 * pad);
                return (
                  <g key={idx}>
                    <circle
                      cx={x}
                      cy={y}
                      r={5}
                      fill={pt.oscillatory_regime ? '#f43f5e' : '#38bdf8'}
                    >
                      <title>
                        K={pt.carrying_capacity}, Biomass={pt.total_final_biomass.toFixed(1)}, Re(lam)={pt.spectral_abscissa.toFixed(4)}
                      </title>
                    </circle>
                  </g>
                );
              })}
            </svg>
            <div style={{ fontSize: '0.82rem', color: '#8b9eb0', marginTop: 6 }}>
              Critical destabilization K:{' '}
              <span className="mono">
                {bif.critical_destabilization_k !== null ? bif.critical_destabilization_k.toFixed(1) : 'none observed'}
              </span>
            </div>
          </>
        ) : (
          <p style={{ color: '#8b9eb0' }}>Loading enrichment bifurcation sweep...</p>
        )}
      </div>
    </div>
  );
};
