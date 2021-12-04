import React from 'react';
import type { WebGraphPayload } from '../types';

interface Props {
  graph: WebGraphPayload;
}

export const EcosystemDiversityCard: React.FC<Props> = ({ graph }) => {
  const counts = graph.nodes.map((n) => Math.max(1, n.observation_count));
  const total = counts.reduce((a, b) => a + b, 0);
  if (total === 0 || counts.length === 0) {
    return null;
  }

  let shannon = 0;
  let simpsonSum = 0;
  let maxCount = 0;
  for (const c of counts) {
    const p = c / total;
    shannon -= p * Math.log(p);
    simpsonSum += p * p;
    if (c > maxCount) maxCount = c;
  }
  const pielouJ = counts.length > 1 ? shannon / Math.log(counts.length) : 1.0;
  const simpsonDiv = 1.0 - simpsonSum;
  const bergerParker = maxCount / total;

  return (
    <section className="panel" aria-label="Community Observation Evenness and Diversity Indices">
      <div className="panel-header">
        <div>
          <h2>Taxonomic Observation Diversity &amp; Evenness Indices</h2>
          <p className="muted">
            Quantifies sampling concentration vs community evenness across {counts.length} active food-web nodes
          </p>
        </div>
      </div>

      <div className="kpi-strip">
        <div className="kpi-pill">
          <span className="label">Shannon H&apos;</span>
          <span className="value">{shannon.toFixed(3)}</span>
        </div>
        <div className="kpi-pill">
          <span className="label">Pielou Evenness J&apos;</span>
          <span className="value">{pielouJ.toFixed(3)}</span>
        </div>
        <div className="kpi-pill">
          <span className="label">Gini-Simpson (1-D)</span>
          <span className="value">{simpsonDiv.toFixed(3)}</span>
        </div>
        <div className="kpi-pill">
          <span className="label">Berger-Parker Dom.</span>
          <span className="value">{(bergerParker * 100).toFixed(1)}%</span>
        </div>
      </div>
    </section>
  );
};
