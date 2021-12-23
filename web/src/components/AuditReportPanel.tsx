import React, { useEffect, useState } from 'react';
import { api } from '../api';
import type { AuditReportPayload } from '../types';

export const AuditReportPanel: React.FC = () => {
  const [audit, setAudit] = useState<AuditReportPayload | null>(null);

  useEffect(() => {
    api
      .auditReport()
      .then((res) => setAudit(res))
      .catch(() => {});
  }, []);

  if (!audit) {
    return <section className="panel">Running completeness and provenance audit...</section>;
  }

  const c = audit.completeness;
  const p = audit.provenance;
  const pct = (v: number) => `${(v * 100).toFixed(1)}%`;

  return (
    <section className="panel" aria-label="Ledger Metadata Completeness and Provenance Audit">
      <div className="panel-header">
        <div>
          <h2>Ledger Completeness &amp; Governance Audit</h2>
          <p className="muted">
            Live verification of evidence-channel separation, timestamps, spatial bounds, and redaction invariants
          </p>
        </div>
        <span className={p.audit_passed ? 'badge-ok' : 'badge-warning'}>
          {p.audit_passed
            ? 'PROVENANCE AUDIT PASS'
            : `${p.unattributed_sources.length} UNATTRIBUTED SOURCES`}
        </span>
      </div>

      <div className="kpi-strip">
        <div className="kpi-pill">
          <span className="label">DirectFeeding Share</span>
          <span className="value">{pct(c.direct_feeding_share)}</span>
        </div>
        <div className="kpi-pill">
          <span className="label">Timestamp Coverage</span>
          <span className="value">{pct(c.timestamp_completeness)}</span>
        </div>
        <div className="kpi-pill">
          <span className="label">Generalized Coords</span>
          <span className="value">{pct(c.coordinate_completeness)}</span>
        </div>
        <div className="kpi-pill">
          <span className="label">Classified Biomes</span>
          <span className="value">{pct(c.classified_biome_share)}</span>
        </div>
        <div className="kpi-pill">
          <span className="label">Sensitive Redaction</span>
          <span className="value">{c.sensitive_records_properly_generalized ? 'PASS' : 'FAIL'}</span>
        </div>
      </div>

      <div style={{ marginTop: 12 }}>
        <h3>Channel Counts</h3>
        <div className="kpi-strip">
          {Object.entries(c.channel_counts).map(([ch, count]) => (
            <div className="kpi-pill" key={ch}>
              <span className="label">{ch}</span>
              <span className="value">{count.toLocaleString()}</span>
            </div>
          ))}
        </div>
      </div>
    </section>
  );
};
