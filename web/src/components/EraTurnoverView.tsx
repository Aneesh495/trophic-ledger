import React, { useEffect, useState } from 'react';

interface EraMetric {
  era_label: string;
  year_start: number;
  year_end: number;
  web_metrics: {
    species_count: number;
    link_count: number;
    directed_connectance: number;
    modularity_q: number;
    max_trophic_level: number;
    mean_omnivory_index: number;
  };
  observed_mean_biomass_g_m2: number;
  atn_projected_biomass_g_m2: number;
  glv_projected_biomass_g_m2: number;
  jaccard_link_turnover_from_prev: number | null;
}

interface ReplayPayload {
  biome_label: string;
  eras: EraMetric[];
  connectance_trend_delta: number;
  max_tl_shift: number;
}

interface DistortionPayload {
  baseline_species: number;
  baseline_links: number;
  baseline_connectance: number;
  baseline_modularity: number;
  baseline_max_tl: number;
  genus_lumped_species: number;
  genus_lumped_connectance: number;
  genus_lumped_modularity: number;
  family_lumped_species: number;
  family_lumped_connectance: number;
  common_species_only_connectance: number;
  single_season_summer_connectance: number;
  citation_inflated_connectance: number;
  citation_inflated_max_tl: number;
}

export const EraTurnoverView: React.FC<{ biome: string }> = ({ biome }) => {
  const [replay, setReplay] = useState<ReplayPayload | null>(null);
  const [distortions, setDistortions] = useState<DistortionPayload | null>(null);

  useEffect(() => {
    fetch(`/api/scenarios/replay?biome=${encodeURIComponent(biome)}`)
      .then((r) => r.json())
      .then(setReplay)
      .catch(() => setReplay(null));
    fetch(`/api/scenarios/distortions?biome=${encodeURIComponent(biome)}`)
      .then((r) => r.json())
      .then(setDistortions)
      .catch(() => setDistortions(null));
  }, [biome]);

  return (
    <div className="grid-2">
      <div className="panel">
        <h2>Temporal Ecosystem Replay Across Survey Eras</h2>
        {replay ? (
          <>
            <p style={{ color: '#8b9eb0', fontSize: '0.86rem' }}>
              Connectance delta: <span className="mono">{replay.connectance_trend_delta.toFixed(4)}</span> | Max TL shift: <span className="mono">{replay.max_tl_shift.toFixed(3)}</span>
            </p>
            <table className="data-table">
              <thead>
                <tr>
                  <th>Era</th>
                  <th>Species / Links</th>
                  <th>Connectance</th>
                  <th>Observed Biomass</th>
                  <th>ATN Proj</th>
                  <th>GLV Proj</th>
                  <th>Link Turnover</th>
                </tr>
              </thead>
              <tbody>
                {replay.eras.map((e) => (
                  <tr key={e.era_label}>
                    <td>{e.era_label}</td>
                    <td className="mono">
                      {e.web_metrics.species_count} / {e.web_metrics.link_count}
                    </td>
                    <td className="mono">{e.web_metrics.directed_connectance.toFixed(3)}</td>
                    <td className="mono">{e.observed_mean_biomass_g_m2.toFixed(1)}</td>
                    <td className="mono">{e.atn_projected_biomass_g_m2.toFixed(1)}</td>
                    <td className="mono">{e.glv_projected_biomass_g_m2.toFixed(1)}</td>
                    <td className="mono">
                      {e.jaccard_link_turnover_from_prev !== null
                        ? `${(e.jaccard_link_turnover_from_prev * 100).toFixed(1)}%`
                        : 'baseline'}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </>
        ) : (
          <p>Loading temporal replay...</p>
        )}
      </div>

      <div className="panel">
        <h2>Sampling Process &amp; Taxonomic Distortion Sensitivity</h2>
        {distortions ? (
          <table className="data-table">
            <thead>
              <tr>
                <th>Regime</th>
                <th>Species</th>
                <th>Connectance</th>
                <th>Delta vs Clean Baseline</th>
              </tr>
            </thead>
            <tbody>
              <tr>
                <td>Clean Direct-Feeding Species Web</td>
                <td className="mono">{distortions.baseline_species}</td>
                <td className="mono">{distortions.baseline_connectance.toFixed(4)}</td>
                <td className="mono">0.0000</td>
              </tr>
              <tr>
                <td>Unresolved Taxonomy (Genus Lumping)</td>
                <td className="mono">{distortions.genus_lumped_species}</td>
                <td className="mono">{distortions.genus_lumped_connectance.toFixed(4)}</td>
                <td className="mono">
                  {(distortions.genus_lumped_connectance - distortions.baseline_connectance).toFixed(4)}
                </td>
              </tr>
              <tr>
                <td>Unresolved Taxonomy (Family Lumping)</td>
                <td className="mono">{distortions.family_lumped_species}</td>
                <td className="mono">{distortions.family_lumped_connectance.toFixed(4)}</td>
                <td className="mono">
                  {(distortions.family_lumped_connectance - distortions.baseline_connectance).toFixed(4)}
                </td>
              </tr>
              <tr>
                <td>Common-Species Dominance Filter</td>
                <td className="mono">-</td>
                <td className="mono">{distortions.common_species_only_connectance.toFixed(4)}</td>
                <td className="mono">
                  {(distortions.common_species_only_connectance - distortions.baseline_connectance).toFixed(4)}
                </td>
              </tr>
              <tr>
                <td>Tangled Single-Season (Summer Only)</td>
                <td className="mono">-</td>
                <td className="mono">{distortions.single_season_summer_connectance.toFixed(4)}</td>
                <td className="mono">
                  {(distortions.single_season_summer_connectance - distortions.baseline_connectance).toFixed(4)}
                </td>
              </tr>
              <tr>
                <td>Provenance Mixing (Citations Merged)</td>
                <td className="mono">{distortions.baseline_species}</td>
                <td className="mono">{distortions.citation_inflated_connectance.toFixed(4)}</td>
                <td className="mono">
                  {(distortions.citation_inflated_connectance - distortions.baseline_connectance).toFixed(4)}
                </td>
              </tr>
            </tbody>
          </table>
        ) : (
          <p>Loading distortion diagnostics...</p>
        )}
      </div>
    </div>
  );
};
