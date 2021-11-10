import React, { useEffect, useState } from 'react';

interface Props {
  onJumpTab: (index: number) => void;
}

const SHORTCUTS = [
  ['1 - 8', 'Switch between Atlas tabs (Web, Ledger, Taxa, Spatial, Eras, ENA/Flux, Scenarios, Benchmarks)'],
  ['?', 'Toggle scientific definitions and keyboard shortcuts dialog'],
  ['Esc', 'Close overlay dialog'],
];

export const KeyboardHelpBar: React.FC<Props> = ({ onJumpTab }) => {
  const [open, setOpen] = useState(false);

  useEffect(() => {
    const onKeyDown = (ev: KeyboardEvent) => {
      const target = ev.target as HTMLElement | null;
      if (target && ['INPUT', 'TEXTAREA', 'SELECT'].includes(target.tagName)) {
        return;
      }
      if (ev.key === '?') {
        ev.preventDefault();
        setOpen((prev) => !prev);
      } else if (ev.key === 'Escape') {
        setOpen(false);
      } else if (ev.key >= '1' && ev.key <= '8') {
        onJumpTab(Number(ev.key) - 1);
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [onJumpTab]);

  return (
    <>
      <button
        type="button"
        className="secondary"
        onClick={() => setOpen(true)}
        aria-label="Open scientific invariants and keyboard shortcuts help"
      >
        Shortcuts &amp; Glossary (?)
      </button>

      {open && (
        <div className="modal-backdrop" role="dialog" aria-modal="true" aria-label="Atlas Glossary and Shortcuts">
          <div className="modal-card">
            <div className="panel-header">
              <h2>Trophic Ledger Invariants &amp; Keyboard Navigation</h2>
              <button type="button" onClick={() => setOpen(false)}>
                Close (Esc)
              </button>
            </div>
            <ul>
              <li>
                <strong>Evidence Channel Isolation</strong>: <code>DirectFeeding</code>, <code>CoOccurrence</code>,{' '}
                <code>LiteratureCitation</code>, and <code>ModelHypothesis</code> remain mathematically disjoint buckets.
              </li>
              <li>
                <strong>Sensitive Species Privacy</strong>: IUCN/CITES sensitive locations are quantized to ≥1.0° (or ≥2.0° critically protected) grid cells with raw point coordinates stripped before serialization.
              </li>
              <li>
                <strong>Effort Propensity Separation</strong>: Sampling effort and citation frequency never override biological trophic identity as feeding certainty.
              </li>
            </ul>
            <h3>Keyboard Shortcuts</h3>
            <table className="data-table">
              <tbody>
                {SHORTCUTS.map(([k, desc]) => (
                  <tr key={k}>
                    <td className="mono">{k}</td>
                    <td>{desc}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </div>
      )}
    </>
  );
};
