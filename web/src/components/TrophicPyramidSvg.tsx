import React from 'react';
import type { WebGraphPayload } from '../types';

interface Props {
  graph: WebGraphPayload;
}

export const TrophicPyramidSvg: React.FC<Props> = ({ graph }) => {
  const tlMap = new Map<string, number>();
  for (const est of graph.trophic_levels) {
    tlMap.set(est.taxon_id, est.point_tl);
  }

  const levels: { band: string; minTl: number; maxTl: number; count: number; biomass: number; color: string }[] = [
    { band: 'TL 4+ (Apex)', minTl: 3.75, maxTl: 99, count: 0, biomass: 0, color: '#f43f5e' },
    { band: 'TL 3-4 (Secondary)', minTl: 2.75, maxTl: 3.75, count: 0, biomass: 0, color: '#a78bfa' },
    { band: 'TL 2-3 (Primary Cons.)', minTl: 1.75, maxTl: 2.75, count: 0, biomass: 0, color: '#38bdf8' },
    { band: 'TL 1 (Basal / Detritus)', minTl: 0, maxTl: 1.75, count: 0, biomass: 0, color: '#22c55e' },
  ];

  for (const nd of graph.nodes) {
    const tl = tlMap.get(nd.taxon_id) ?? 1.0;
    const target = levels.find((l) => tl >= l.minTl && tl < l.maxTl) ?? levels[3];
    target.count += 1;
    target.biomass += nd.mean_biomass_g_m2;
  }

  const maxCount = Math.max(1, ...levels.map((l) => l.count));

  return (
    <section className="panel" aria-label="Trophic Level Eltonian Pyramid">
      <div className="panel-header">
        <div>
          <h2>Eltonian Trophic Level Distribution &amp; Standing Biomass</h2>
          <p className="muted">Stratified across empirical fractional trophic levels from basal producers to apex predators</p>
        </div>
      </div>

      <svg viewBox="0 0 640 175" className="chart-svg" role="img" aria-label="Trophic pyramid bars">
        {levels.map((lv, idx) => {
          const y = 16 + idx * 38;
          const barW = Math.max(8, (lv.count / maxCount) * 320);
          const x = 310 - barW / 2;
          return (
            <g key={lv.band}>
              <text x={12} y={y + 18} fill="#cbd5e1" fontSize="11">
                {lv.band}
              </text>
              <rect x={x} y={y + 3} width={barW} height={22} rx={4} fill={lv.color} fillOpacity={0.82} />
              <text x={490} y={y + 18} fill="#94a3b8" fontSize="11" className="mono">
                {lv.count} spp ({lv.biomass.toFixed(0)} g/m²)
              </text>
            </g>
          );
        })}
      </svg>
    </section>
  );
};
