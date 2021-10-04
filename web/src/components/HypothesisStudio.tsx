import React from 'react';

interface HypothesisCard {
  id: string;
  title: string;
  prediction: string;
  verificationArtifact: string;
  command: string;
}

const HYPOTHESES: HypothesisCard[] = [
  {
    id: 'H1',
    title: 'Network Recency and Citation Inflation',
    prediction:
      'Legacy literature citations inflate directed connectance and apparent trophic positions relative to DirectFeedingOnly reconstructions.',
    verificationArtifact: 'docs/research/PROVENANCE_IMPACT.md',
    command: 'trophic web --ledger data/ledger --biome forest --layer feeding_plus_citations',
  },
  {
    id: 'H2',
    title: 'Transfer Efficiency and Dynamical Family Divergence',
    prediction:
      'ATN bioenergetic saturation and GLV mass-action differ in biomass cascade magnitude and preserve compensatory or null outcomes.',
    verificationArtifact: 'docs/research/campaign_results.json',
    command: 'trophic scenario --ledger data/ledger --biome forest --remove TL:Canis_lupus',
  },
  {
    id: 'H3',
    title: 'Cold-Start Generalization Across Realms and Taxa',
    prediction:
      'Graph+Trait models outperform abundance baselines on survey-fold splits while taxon-family holdouts expose coverage-dependent failure.',
    verificationArtifact: 'notebooks/03_model_benchmarks_and_calibration.ipynb',
    command: 'trophic train --ledger data/ledger --out evidence/benchmark_report.json',
  },
  {
    id: 'H4',
    title: 'Topological Robustness and Omnivory Buffering',
    prediction:
      'Basal producer removals trigger earlier secondary extinction R50 collapse than apex-first removals.',
    verificationArtifact: 'notebooks/04_cascades_and_hypotheses.ipynb',
    command: 'trophic acceptance --ledger data/ledger --out-dir evidence/real-acceptance',
  },
  {
    id: 'H5',
    title: 'Taxonomy Lumping, Dominance, and Tangled Seasons',
    prediction:
      'Genus/family lumping, dominant-species filtering, and single-season slices distort connectance and modularity Q.',
    verificationArtifact: 'GET /api/scenarios/distortions',
    command: 'python3 research/campaign.py',
  },
];

export const HypothesisStudio: React.FC = () => {
  return (
    <div className="panel" style={{ marginTop: 18 }}>
      <h3>Preregistered Research Hypotheses (H1 to H5)</h3>
      <table className="data-table">
        <thead>
          <tr>
            <th>ID</th>
            <th>Hypothesis</th>
            <th>Preregistered Prediction</th>
            <th>Evidence / Command</th>
          </tr>
        </thead>
        <tbody>
          {HYPOTHESES.map((h) => (
            <tr key={h.id}>
              <td className="mono">{h.id}</td>
              <td>
                <strong>{h.title}</strong>
              </td>
              <td>{h.prediction}</td>
              <td className="mono" style={{ fontSize: '0.78rem' }}>
                <div>{h.verificationArtifact}</div>
                <div style={{ color: '#8b9eb0' }}>{h.command}</div>
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
};
