import React from 'react';
import type { EdgeAttributionPayload } from '../types';

interface Props {
  attribution: EdgeAttributionPayload | null;
  consumerId: string;
  resourceId: string;
  onInspectConflicting: () => void;
}

export const EdgeAttributionPanel: React.FC<Props> = ({
  attribution,
  consumerId,
  resourceId,
  onInspectConflicting,
}) => {
  if (!attribution) {
    return (
      <div className="panel">
        <h2>Edge Evidence Attribution</h2>
        <p style={{ color: '#8b9eb0' }}>
          Select a directed link on the food web or inspect the conflicting predator-prey pair.
        </p>
        <button className="primary" onClick={onInspectConflicting}>
          Inspect Vulpes vulpes -&gt; Odocoileus hemionus
        </button>
      </div>
    );
  }

  const { bundle, calibrated_probability, feature_attributions } = attribution;

  return (
    <div className="panel">
      <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: 8 }}>
        <h2 style={{ margin: 0 }}>Evidence Attribution</h2>
        <button className="secondary" onClick={onInspectConflicting}>
          Load Conflicting Edge
        </button>
      </div>
      <div className="mono" style={{ fontSize: '0.84rem', color: '#94a3b8', margin: '6px 0 12px' }}>
        {consumerId} -&gt; {resourceId}
      </div>

      <div style={{ display: 'flex', flexDirection: 'column', gap: 8, marginBottom: 14 }}>
        <div>
          <div style={{ display: 'flex', justifyContent: 'space-between', fontSize: '0.84rem' }}>
            <span>Direct Feeding ({bundle.feeding_evidence.length} records)</span>
            <span className="mono">{bundle.feeding_support_score.toFixed(3)}</span>
          </div>
          <div className="bar-track">
            <div className="bar-fill" style={{ width: `${bundle.feeding_support_score * 100}%`, background: '#22c55e' }} />
          </div>
        </div>

        <div>
          <div style={{ display: 'flex', justifyContent: 'space-between', fontSize: '0.84rem' }}>
            <span>Co-Occurrence ({bundle.co_occurrence_evidence.length} records)</span>
            <span className="mono">{bundle.co_occurrence_score.toFixed(3)}</span>
          </div>
          <div className="bar-track">
            <div className="bar-fill" style={{ width: `${bundle.co_occurrence_score * 100}%`, background: '#f59e0b' }} />
          </div>
        </div>

        <div>
          <div style={{ display: 'flex', justifyContent: 'space-between', fontSize: '0.84rem' }}>
            <span>Literature Citations ({bundle.literature_citations.length} records)</span>
            <span className="mono">{bundle.citation_score.toFixed(3)}</span>
          </div>
          <div className="bar-track">
            <div className="bar-fill" style={{ width: `${bundle.citation_score * 100}%`, background: '#a78bfa' }} />
          </div>
        </div>

        {calibrated_probability !== null && (
          <div>
            <div style={{ display: 'flex', justifyContent: 'space-between', fontSize: '0.84rem' }}>
              <span>Model Hypothesis (Calibrated P)</span>
              <span className="mono">{(calibrated_probability * 100).toFixed(1)}%</span>
            </div>
            <div className="bar-track">
              <div className="bar-fill" style={{ width: `${calibrated_probability * 100}%`, background: '#38bdf8' }} />
            </div>
          </div>
        )}
      </div>

      <h3>Feature Attributions (Top Predictors)</h3>
      <table className="data-table" style={{ marginBottom: 12 }}>
        <thead>
          <tr>
            <th>Feature</th>
            <th>Contribution</th>
          </tr>
        </thead>
        <tbody>
          {feature_attributions.slice(0, 6).map(([name, val]) => (
            <tr key={name}>
              <td className="mono">{name}</td>
              <td className="mono" style={{ color: val >= 0 ? '#22c55e' : '#f43f5e' }}>
                {val >= 0 ? '+' : ''}
                {val.toFixed(4)}
              </td>
            </tr>
          ))}
        </tbody>
      </table>

      <h3>Audit Log (Separated Sources)</h3>
      <div style={{ maxHeight: 190, overflowY: 'auto', fontSize: '0.8rem' }}>
        {[...bundle.feeding_evidence, ...bundle.co_occurrence_evidence, ...bundle.literature_citations]
          .slice(0, 12)
          .map((s) => (
            <div key={s.record_id} style={{ borderBottom: '1px solid #2c3b47', padding: '5px 0' }}>
              <span
                className={`badge ${
                  s.channel === 'direct_feeding'
                    ? 'feeding'
                    : s.channel === 'co_occurrence'
                      ? 'coocc'
                      : 'citation'
                }`}
              >
                {s.channel}
              </span>{' '}
              <span className="mono">{s.recorded_year ?? 'n/a'}</span>{' '}
              <span>{s.citation ?? s.source_id}</span>
            </div>
          ))}
      </div>
    </div>
  );
};
