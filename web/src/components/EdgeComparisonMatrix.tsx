import React, { useEffect, useState } from 'react';
import { api } from '../api';
import type { EdgeComparePayload } from '../types';

const DEFAULT_PAIRS =
  'TL:Vulpes_vulpes->TL:Odocoileus_hemionus,TL:Canis_lupus->TL:Cervus_canadensis,TL:Enhydra_lutris->TL:Strongylocentrotus_purpuratus';

export const EdgeComparisonMatrix: React.FC = () => {
  const [edgesQuery, setEdgesQuery] = useState(DEFAULT_PAIRS);
  const [data, setData] = useState<EdgeComparePayload | null>(null);

  const load = () => {
    api
      .edgeCompare(edgesQuery)
      .then(setData)
      .catch(() => {});
  };

  useEffect(() => {
    load();
  }, []);

  return (
    <section className="panel" aria-label="Multi-Edge Channel Comparison Matrix">
      <div className="panel-header">
        <div>
          <h2>Multi-Edge Provenance Comparison Matrix</h2>
          <p className="muted">
            Side-by-side separation of empirical feeding support, co-occurrence, literature citations, and model hypotheses
          </p>
        </div>
        <button type="button" onClick={load}>
          Compare Edges
        </button>
      </div>

      <label className="control-group" style={{ marginBottom: 12 }}>
        Comma-separated Edge Keys (source-&gt;target)
        <input
          type="text"
          value={edgesQuery}
          onChange={(e) => setEdgesQuery(e.target.value)}
          style={{ width: '100%' }}
        />
      </label>

      {data && (
        <table className="data-table">
          <thead>
            <tr>
              <th>Edge</th>
              <th>DirectFeeding</th>
              <th>CoOccurrence</th>
              <th>LiteratureCitation</th>
              <th>Feeding Score</th>
              <th>CoOccur Score</th>
              <th>Citation Score</th>
            </tr>
          </thead>
          <tbody>
            {data.bundles.map((b) => (
              <tr key={b.edge_id}>
                <td className="mono">
                  {b.source_taxon_id.replace('TL:', '')} -&gt; {b.target_taxon_id.replace('TL:', '')}
                </td>
                <td className="mono">{b.feeding_evidence.length}</td>
                <td className="mono">{b.co_occurrence_evidence.length}</td>
                <td className="mono">{b.literature_citations.length}</td>
                <td className="mono">{b.feeding_support_score.toFixed(3)}</td>
                <td className="mono">{b.co_occurrence_score.toFixed(3)}</td>
                <td className="mono">{b.citation_score.toFixed(3)}</td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </section>
  );
};
