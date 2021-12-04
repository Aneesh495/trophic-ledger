import React, { useEffect, useState } from 'react';
import { api } from '../api';
import type { PressPulsePayload } from '../types';

interface Props {
  biome: string;
}

export const PerturbationFactorialPanel: React.FC<Props> = ({ biome }) => {
  const [intensity, setIntensity] = useState(0.45);
  const [data, setData] = useState<PressPulsePayload | null>(null);

  useEffect(() => {
    api
      .pressPulseExperiment(biome, intensity)
      .then(setData)
      .catch(() => {});
  }, [biome, intensity]);

  return (
    <section className="panel" aria-label="Press vs Pulse Perturbation and Power Analysis">
      <div className="panel-header">
        <div>
          <h2>Press vs. Pulse Perturbation Dynamics &amp; Survey Power ({biome})</h2>
          <p className="muted">
            Contrasts acute transient mortality shocks (half-life return) against chronic warming/capacity stress
          </p>
        </div>
        <label className="control-group">
          Shock Intensity ({(intensity * 100).toFixed(0)}%)
          <input
            type="range"
            min={0.15}
            max={0.80}
            step={0.05}
            value={intensity}
            onChange={(e) => setIntensity(Number(e.target.value))}
          />
        </label>
      </div>

      {data && (
        <div className="grid-2">
          <table className="data-table">
            <thead>
              <tr>
                <th>Regime</th>
                <th>Surviving Spp</th>
                <th>Nadir Biomass</th>
                <th>Terminal Biomass</th>
                <th>Recovery %</th>
              </tr>
            </thead>
            <tbody>
              <tr>
                <td>Acute Pulse</td>
                <td className="mono">{data.press_pulse.pulse.surviving_species}</td>
                <td className="mono">{data.press_pulse.pulse.nadir_biomass_g_m2.toFixed(1)}</td>
                <td className="mono">{data.press_pulse.pulse.terminal_biomass_g_m2.toFixed(1)}</td>
                <td className="mono">{(data.press_pulse.pulse.recovery_fraction * 100).toFixed(1)}%</td>
              </tr>
              <tr>
                <td>Chronic Press</td>
                <td className="mono">{data.press_pulse.press.surviving_species}</td>
                <td className="mono">{data.press_pulse.press.nadir_biomass_g_m2.toFixed(1)}</td>
                <td className="mono">{data.press_pulse.press.terminal_biomass_g_m2.toFixed(1)}</td>
                <td className="mono">{(data.press_pulse.press.recovery_fraction * 100).toFixed(1)}%</td>
              </tr>
            </tbody>
          </table>

          <div className="kpi-strip">
            <div className="kpi-pill">
              <span className="label">Hysteresis Gap</span>
              <span className="value">{data.press_pulse.hysteresis_gap_g_m2.toFixed(1)} g/m²</span>
            </div>
            <div className="kpi-pill">
              <span className="label">Pulse Half-Life</span>
              <span className="value">
                {data.press_pulse.pulse.return_half_life_years !== null
                  ? `${data.press_pulse.pulse.return_half_life_years.toFixed(2)} yr`
                  : 'N/A'}
              </span>
            </div>
            <div className="kpi-pill">
              <span className="label">Survey Power (20 reps)</span>
              <span className="value">{(data.power.simulated_power * 100).toFixed(1)}%</span>
            </div>
            <div className="kpi-pill">
              <span className="label">Min Surveys (80%)</span>
              <span className="value">{data.power.recommended_min_surveys_for_80pct_power}</span>
            </div>
          </div>
        </div>
      )}
    </section>
  );
};
