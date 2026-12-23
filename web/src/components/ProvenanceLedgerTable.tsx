import React, { useEffect, useState } from 'react';

interface LedgerRow {
  record_id: string;
  source_id: string;
  license: string;
  source_taxon_raw: string;
  target_taxon_raw: string;
  interaction_kind: string;
  channel: string;
  feeding_method: string | null;
  observed_count: number;
  citation: string | null;
  survey: {
    biome: string;
    season: string;
    method: string;
    effort_hours: number;
  };
}

export const ProvenanceLedgerTable: React.FC = () => {
  const [rows, setRows] = useState<LedgerRow[]>([]);
  const [channelFilter, setChannelFilter] = useState('all');
  const [search, setSearch] = useState('');

  useEffect(() => {
    const q = channelFilter === 'all' ? 'limit=250' : `limit=250&channel=${encodeURIComponent(channelFilter)}`;
    fetch(`/api/interactions?${q}`)
      .then((r) => r.json())
      .then(setRows)
      .catch(() => setRows([]));
  }, [channelFilter]);

  const filtered = rows.filter((r) => {
    if (!search.trim()) return true;
    const s = search.toLowerCase();
    return (
      r.source_taxon_raw.toLowerCase().includes(s) ||
      r.target_taxon_raw.toLowerCase().includes(s) ||
      r.source_id.toLowerCase().includes(s) ||
      (r.citation ?? '').toLowerCase().includes(s)
    );
  });

  return (
    <div className="panel">
      <div style={{ display: 'flex', flexWrap: 'wrap', gap: 12, alignItems: 'center', marginBottom: 12 }}>
        <h2 style={{ margin: 0 }}>Auditable Interaction Ledger</h2>
        <select value={channelFilter} onChange={(e) => setChannelFilter(e.target.value)}>
          <option value="all">All Evidence Channels</option>
          <option value="directfeeding">DirectFeeding Only</option>
          <option value="cooccurrence">CoOccurrence Only</option>
          <option value="literaturecitation">LiteratureCitation Only</option>
        </select>
        <input
          type="text"
          placeholder="Filter taxon, source, or citation..."
          value={search}
          onChange={(e) => setSearch(e.target.value)}
          style={{ minWidth: 240 }}
        />
        <span className="mono" style={{ color: '#8b9eb0', marginLeft: 'auto' }}>
          Showing {filtered.length} records
        </span>
      </div>

      <div style={{ maxHeight: 460, overflowY: 'auto' }}>
        <table className="data-table">
          <thead>
            <tr>
              <th>Consumer</th>
              <th>Relation</th>
              <th>Resource</th>
              <th>Channel</th>
              <th>Biome / Season</th>
              <th>Effort (h)</th>
              <th>License</th>
              <th>Citation / Source</th>
            </tr>
          </thead>
          <tbody>
            {filtered.slice(0, 120).map((r) => (
              <tr key={r.record_id}>
                <td>{r.source_taxon_raw}</td>
                <td className="mono">{r.interaction_kind}</td>
                <td>{r.target_taxon_raw}</td>
                <td>
                  <span
                    className={`badge ${
                      r.channel === 'direct_feeding'
                        ? 'feeding'
                        : r.channel === 'co_occurrence'
                          ? 'coocc'
                          : 'citation'
                    }`}
                  >
                    {r.channel}
                  </span>
                </td>
                <td>
                  {r.survey.biome} ({r.survey.season})
                </td>
                <td className="mono">{r.survey.effort_hours.toFixed(1)}</td>
                <td className="mono">{r.license}</td>
                <td style={{ maxWidth: 260, overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>
                  {r.citation ?? r.source_id}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </div>
  );
};
