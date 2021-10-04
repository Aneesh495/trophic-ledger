import React, { useEffect, useState } from 'react';

interface PatchOutcome {
  patch_id: string;
  habitat_quality: number;
  isolated_surviving: number;
  coupled_surviving: number;
  rescue_effect_species: number;
  total_biomass_g_m2: number;
}

interface MetacommunityPayload {
  patch_count: number;
  species_count: number;
  total_rescue_gain: number;
  patches: PatchOutcome[];
}

interface RewiringPayload {
  web_label: string;
  adaptation_rate: number;
  rigid_surviving: number;
  adaptive_surviving: number;
  rigid_total_biomass: number;
  adaptive_total_biomass: number;
  mean_diet_shift_l1: number;
}

export const MetacommunityPanel: React.FC<{ biome: string }> = ({ biome }) => {
  const [meta, setMeta] = useState<MetacommunityPayload | null>(null);
  const [rewire, setRewire] = useState<RewiringPayload | null>(null);

  useEffect(() => {
    fetch(`/api/sim/metacommunity?biome=${encodeURIComponent(biome)}`)
      .then((r) => (r.ok ? r.json() : null))
      .then(setMeta)
      .catch(() => setMeta(null));
    fetch(`/api/sim/rewiring?biome=${encodeURIComponent(biome)}`)
      .then((r) => (r.ok ? r.json() : null))
      .then(setRewire)
      .catch(() => setRewire(null));
  }, [biome]);

  return (
    <div className="grid-2" style={{ marginTop: 18 }}>
      <div className="panel">
        <h3>Spatial Metacommunity Dispersal &amp; Rescue Effects</h3>
        {meta ? (
          <>
            <p style={{ color: '#8b9eb0', fontSize: '0.85rem' }}>
              Net spatial rescue gain across {meta.patch_count} habitat patches:{' '}
              <span className="mono">{meta.total_rescue_gain >= 0 ? `+${meta.total_rescue_gain}` : meta.total_rescue_gain}</span> species-patch persistences.
            </p>
            <table className="data-table">
              <thead>
                <tr>
                  <th>Patch</th>
                  <th>Quality</th>
                  <th>Isolated</th>
                  <th>Coupled</th>
                  <th>Rescue Delta</th>
                  <th>Biomass</th>
                </tr>
              </thead>
              <tbody>
                {meta.patches.map((p) => (
                  <tr key={p.patch_id}>
                    <td>{p.patch_id}</td>
                    <td className="mono">{p.habitat_quality.toFixed(2)}</td>
                    <td className="mono">{p.isolated_surviving}</td>
                    <td className="mono">{p.coupled_surviving}</td>
                    <td className="mono">{p.rescue_effect_species >= 0 ? `+${p.rescue_effect_species}` : p.rescue_effect_species}</td>
                    <td className="mono">{p.total_biomass_g_m2.toFixed(1)}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </>
        ) : (
          <p style={{ color: '#8b9eb0' }}>Loading spatial metacommunity projection...</p>
        )}
      </div>

      <div className="panel">
        <h3>Adaptive Prey-Switching vs Rigid Diet Webs</h3>
        {rewire ? (
          <div className="kpi-strip">
            <div className="kpi-pill">
              <span className="label">Rigid Surviving</span>
              <span className="value">{rewire.rigid_surviving}</span>
            </div>
            <div className="kpi-pill">
              <span className="label">Adaptive Surviving</span>
              <span className="value">{rewire.adaptive_surviving}</span>
            </div>
            <div className="kpi-pill">
              <span className="label">Rigid Biomass</span>
              <span className="value">{rewire.rigid_total_biomass.toFixed(1)}</span>
            </div>
            <div className="kpi-pill">
              <span className="label">Adaptive Biomass</span>
              <span className="value">{rewire.adaptive_total_biomass.toFixed(1)}</span>
            </div>
            <div className="kpi-pill">
              <span className="label">Mean Diet Shift L1</span>
              <span className="value">{rewire.mean_diet_shift_l1.toFixed(3)}</span>
            </div>
          </div>
        ) : (
          <p style={{ color: '#8b9eb0' }}>Loading adaptive rewiring comparison...</p>
        )}
      </div>
    </div>
  );
};
