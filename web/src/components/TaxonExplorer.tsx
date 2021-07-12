import React, { useState } from 'react';
import { api } from '../api';
import type { ResolutionOutcome, TaxonTreeNode } from '../types';

interface Props {
  tree: TaxonTreeNode[];
}

export const TaxonExplorer: React.FC<Props> = ({ tree }) => {
  const [query, setQuery] = useState('Felis concolor');
  const [year, setYear] = useState('1985');
  const [kingdom, setKingdom] = useState('');
  const [resolution, setResolution] = useState<ResolutionOutcome | null>(null);
  const [error, setError] = useState<string | null>(null);

  const handleResolve = async (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);
    try {
      const y = year.trim() ? Number(year) : undefined;
      const k = kingdom.trim() || undefined;
      const res = await api.resolveTaxon(query, y, k);
      setResolution(res);
    } catch (err) {
      setError(String(err));
    }
  };

  return (
    <div className="grid-2">
      <div className="panel">
        <h2>Taxonomic Hierarchy &amp; Sensitivity Flags</h2>
        <div style={{ maxHeight: 480, overflowY: 'auto' }}>
          {tree.map((k) => (
            <details key={k.label} open>
              <summary style={{ cursor: 'pointer', fontWeight: 600, padding: '4px 0' }}>
                {k.label} ({k.interaction_count} links)
              </summary>
              {k.children.map((fam) => (
                <div key={fam.label} className="tree-node">
                  <div style={{ fontWeight: 500, color: '#94a3b8' }}>
                    {fam.label} <span className="mono">[{fam.interaction_count}]</span>
                  </div>
                  {fam.children.map((sp) => (
                    <div key={sp.taxon_id ?? sp.label} className="tree-node">
                      <span>{sp.label}</span>{' '}
                      <span className="mono" style={{ color: '#8b9eb0' }}>
                        ({sp.interaction_count})
                      </span>{' '}
                      {sp.sensitive && <span className="badge sensitive">SENSITIVE</span>}
                    </div>
                  ))}
                </div>
              ))}
            </details>
          ))}
        </div>
      </div>

      <div className="panel">
        <h2>Versioned Taxon Resolver</h2>
        <p style={{ color: '#8b9eb0', fontSize: '0.86rem' }}>
          Test historical synonyms (e.g. <code>Felis concolor</code> in 1985, <code>Salmo gairdneri</code> in 1980) or homonyms (<code>Morus</code> with kingdom hint <code>Plantae</code> vs <code>Animalia</code>).
        </p>
        <form onSubmit={handleResolve} style={{ display: 'flex', flexDirection: 'column', gap: 10 }}>
          <label>
            Scientific Name
            <input
              type="text"
              value={query}
              onChange={(e) => setQuery(e.target.value)}
              style={{ width: '100%', marginTop: 4 }}
            />
          </label>
          <div style={{ display: 'flex', gap: 10 }}>
            <label style={{ flex: 1 }}>
              Observation Year
              <input
                type="number"
                value={year}
                onChange={(e) => setYear(e.target.value)}
                style={{ width: '100%', marginTop: 4 }}
              />
            </label>
            <label style={{ flex: 1 }}>
              Kingdom Hint
              <input
                type="text"
                placeholder="Animalia / Plantae"
                value={kingdom}
                onChange={(e) => setKingdom(e.target.value)}
                style={{ width: '100%', marginTop: 4 }}
              />
            </label>
          </div>
          <button type="submit" className="primary">
            Resolve Taxon
          </button>
        </form>

        {error && <div className="error-banner" style={{ marginTop: 12 }}>{error}</div>}

        {resolution && (
          <div style={{ marginTop: 16, background: '#0b1014', padding: 12, borderRadius: 8, border: '1px solid #2c3b47' }}>
            <div>
              <strong>Accepted Name:</strong> {resolution.accepted_name ?? 'Unresolved'}
            </div>
            <div className="mono" style={{ fontSize: '0.84rem', marginTop: 4 }}>
              Taxon ID: {resolution.resolved_taxon_id ?? 'None'} | Rank: {resolution.resolved_rank}
            </div>
            <div className="mono" style={{ fontSize: '0.84rem', marginTop: 4 }}>
              Confidence: {(resolution.confidence * 100).toFixed(1)}% | Version: {resolution.resolver_version}
            </div>
            <div style={{ marginTop: 8, display: 'flex', flexWrap: 'wrap', gap: 6 }}>
              {resolution.flags.map((f) => (
                <span key={f} className="badge coocc">
                  {f}
                </span>
              ))}
            </div>
            {resolution.candidate_ids.length > 1 && (
              <div style={{ marginTop: 8, fontSize: '0.82rem', color: '#8b9eb0' }}>
                Candidates: {resolution.candidate_ids.join(', ')}
              </div>
            )}
          </div>
        )}
      </div>
    </div>
  );
};
