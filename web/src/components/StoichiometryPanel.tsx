import React, { useEffect, useState } from 'react';
import { api } from '../api';
import type { BiogeochemTerPayload } from '../types';

export const StoichiometryPanel: React.FC = () => {
  const [dietCn, setDietCn] = useState(14.0);
  const [dietCp, setDietCp] = useState(340.0);
  const [data, setData] = useState<BiogeochemTerPayload | null>(null);

  useEffect(() => {
    api
      .biogeochemTer('TL:Daphnia_magna', dietCn, dietCp)
      .then(setData)
      .catch(() => {});
  }, [dietCn, dietCp]);

  return (
    <section className="panel" aria-label="Ecological Stoichiometry Threshold Elemental Ratios">
      <div className="panel-header">
        <div>
          <h2>Ecological Stoichiometry &amp; Nutrient Recycling (TER)</h2>
          <p className="muted">
            Sterner &amp; Elser Threshold Elemental Ratios governing growth limitation and consumer N:P excretion
          </p>
        </div>
        {data && (
          <span className={data.ter.limiting_element === 'carbon_energy_limited' ? 'badge-ok' : 'badge-warning'}>
            {data.ter.limiting_element}
          </span>
        )}
      </div>

      <div className="controls-row">
        <label className="control-group">
          Resource Diet C:N Molar ({dietCn.toFixed(1)})
          <input type="range" min={5} max={40} step={0.5} value={dietCn} onChange={(e) => setDietCn(Number(e.target.value))} />
        </label>
        <label className="control-group">
          Resource Diet C:P Molar ({dietCp.toFixed(0)})
          <input type="range" min={80} max={700} step={10} value={dietCp} onChange={(e) => setDietCp(Number(e.target.value))} />
        </label>
      </div>

      {data && (
        <div className="kpi-strip">
          <div className="kpi-pill">
            <span className="label">TER C:N Threshold</span>
            <span className="value">{data.ter.threshold_ter_c_n.toFixed(1)}</span>
          </div>
          <div className="kpi-pill">
            <span className="label">TER C:P Threshold</span>
            <span className="value">{data.ter.threshold_ter_c_p.toFixed(1)}</span>
          </div>
          <div className="kpi-pill">
            <span className="label">Efficiency Penalty</span>
            <span className="value">{(data.ter.expected_efficiency_penalty * 100).toFixed(1)}%</span>
          </div>
          <div className="kpi-pill">
            <span className="label">N Excreted (mmol/d)</span>
            <span className="value">{data.excretion.n_excreted_mmol_day.toFixed(3)}</span>
          </div>
          <div className="kpi-pill">
            <span className="label">P Excreted (mmol/d)</span>
            <span className="value">{data.excretion.p_excreted_mmol_day.toFixed(4)}</span>
          </div>
        </div>
      )}
    </section>
  );
};
