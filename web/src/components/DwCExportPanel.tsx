import React from 'react';
import { api } from '../api';

interface Props {
  biome: string;
}

export const DwCExportPanel: React.FC<Props> = ({ biome }) => (
  <section className="panel" aria-label="Interoperability and Publication Exports">
    <div className="panel-header">
      <div>
        <h2>Interoperable Publication &amp; Standards Exports ({biome})</h2>
        <p className="muted">
          Download privacy-safe GeoJSON spatial effort grids, Darwin Core TSV records, standalone trophic SVG figures, CSV, and GraphML
        </p>
      </div>
      <div style={{ display: 'flex', flexWrap: 'wrap', gap: 8 }}>
        <a className="secondary" href={api.exportUrl(biome, 'svg')} download={`foodweb-${biome}.svg`}>
          Trophic Web SVG
        </a>
        <a className="secondary" href={api.exportUrl(biome, 'geojson')} download={`effort-grid-${biome}.geojson`}>
          Effort Grid GeoJSON
        </a>
        <a className="secondary" href={api.exportUrl(biome, 'dwc')} download={`darwin-core-${biome}.tsv`}>
          Darwin Core TSV
        </a>
      </div>
    </div>
  </section>
);
