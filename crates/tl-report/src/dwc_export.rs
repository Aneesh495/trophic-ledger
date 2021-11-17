use tl_types::geo::SensitivityTier;
use tl_types::InteractionRecord;

fn sanitize_tsv_cell(s: &str) -> String {
    s.replace(['\t', '\n', '\r'], " ")
}

/// Exports verified interactions into a Darwin Core (`DwC`) Occurrence/ResourceRelationship TSV table
/// strictly preserving license metadata and spatial grid redaction on sensitive taxa.
pub fn export_darwin_core_occurrences_tsv(records: &[InteractionRecord], max_rows: usize) -> String {
    let mut out = String::from(
        "occurrenceID\tlicense\teventDate\tscientificName\ttargetTaxonName\tinteractionChannel\tdatasetID\tdecimalLatitude\tdecimalLongitude\tcoordinateUncertaintyInMeters\tinformationWithheld\n",
    );
    for rec in records.iter().take(max_rows.max(1)) {
        let date = rec
            .timestamp
            .as_ref()
            .map(|t| t.iso_utc.as_str())
            .unwrap_or("");
        let (lat, lon, unc_m, withheld) = match &rec.survey.location {
            Some(loc) => {
                let sensitive = matches!(
                    loc.sensitivity_tier,
                    SensitivityTier::Sensitive | SensitivityTier::CriticallyProtected
                );
                (
                    format!("{:.2}", loc.cell_center_lat),
                    format!("{:.2}", loc.cell_center_lon),
                    format!("{:.0}", loc.resolution_deg * 111_000.0),
                    if sensitive {
                        format!(
                            "Coordinates generalized to {:.1} deg grid due to {:?}",
                            loc.resolution_deg, loc.sensitivity_tier
                        )
                    } else {
                        String::new()
                    },
                )
            }
            None => (String::new(), String::new(), String::new(), String::new()),
        };

        out.push_str(&format!(
            "{}\t{:?}\t{}\t{}\t{}\t{:?}\t{}\t{}\t{}\t{}\t{}\n",
            sanitize_tsv_cell(&rec.record_id),
            rec.license,
            sanitize_tsv_cell(date),
            sanitize_tsv_cell(&rec.source_taxon_raw),
            sanitize_tsv_cell(&rec.target_taxon_raw),
            rec.channel,
            sanitize_tsv_cell(&rec.source_id),
            lat,
            lon,
            unc_m,
            sanitize_tsv_cell(&withheld),
        ));
    }
    out
}

/// Generates an EML 2.2 metadata manifest describing the Trophic Ledger DwC-A snapshot.
pub fn export_darwin_core_eml_xml(title: &str, record_count: usize, taxon_count: usize) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<eml:eml xmlns:eml="https://eml.ecoinformatics.org/eml-2.2.0">
  <dataset>
    <title>{}</title>
    <abstract>
      <para>Trophic Ledger provenance-separated ecological interaction export ({} records, {} taxa). Sensitive taxa coordinates are grid-generalized.</para>
    </abstract>
    <intellectualRights>
      <para>Individual records preserve upstream CC0, CC-BY, or CC-BY-NC licenses; restricted datasets are excluded.</para>
    </intellectualRights>
  </dataset>
</eml:eml>
"#,
        title.replace('&', "&amp;").replace('<', "&lt;"),
        record_count,
        taxon_count
    )
}
