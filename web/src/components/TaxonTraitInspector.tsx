import React, { useMemo, useState } from 'react';
import type { WebNode } from '../types';

export const TaxonTraitInspector: React.FC<{ nodes: WebNode[] }> = ({ nodes }) => {
  const [guildFilter, setGuildFilter] = useState('all');

  const filtered = useMemo(() => {
    return nodes
      .filter((n) => guildFilter === 'all' || n.guild === guildFilter)
      .slice()
      .sort((a, b) => b.body_mass_g - a.body_mass_g);
  }, [nodes, guildFilter]);

  return (
    <div className="panel" style={{ marginTop: 18 }}>
      <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: 10 }}>
        <h3 style={{ margin: 0 }}>Allometric Body Mass &amp; Guild Biomass Profile</h3>
        <select value={guildFilter} onChange={(e) => setGuildFilter(e.target.value)}>
          <option value="all">All Guilds</option>
          <option value="primary_producer">Primary Producer</option>
          <option value="herbivore">Herbivore</option>
          <option value="omnivore">Omnivore</option>
          <option value="carnivore">Carnivore</option>
          <option value="decomposer">Decomposer</option>
        </select>
      </div>
      <div style={{ maxHeight: 280, overflowY: 'auto' }}>
        <table className="data-table">
          <thead>
            <tr>
              <th>Taxon</th>
              <th>Guild</th>
              <th>Body Mass (g)</th>
              <th>Mean Biomass (g/m^2)</th>
              <th>Observations</th>
              <th>Sensitivity</th>
            </tr>
          </thead>
          <tbody>
            {filtered.slice(0, 40).map((n) => (
              <tr key={n.taxon_id}>
                <td>{n.accepted_name}</td>
                <td className="mono">{n.guild}</td>
                <td className="mono">{n.body_mass_g.toExponential(2)}</td>
                <td className="mono">{n.mean_biomass_g_m2.toFixed(2)}</td>
                <td className="mono">{n.observation_count}</td>
                <td>{n.sensitive ? <span className="badge sensitive">SENSITIVE</span> : 'public'}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </div>
  );
};
