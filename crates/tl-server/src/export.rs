use serde::Serialize;
use tl_graph::{compute_trophic_levels_with_uncertainty, compute_web_metrics, FoodWeb, TrophicLevelEstimate, WebMetrics};
use tl_types::LedgerResult;

#[derive(Debug, Serialize)]
pub struct ExportedWebBundle<'a> {
    pub schema_version: &'static str,
    pub label: &'a str,
    pub metrics: WebMetrics,
    pub trophic_levels: Vec<TrophicLevelEstimate>,
    pub nodes: &'a [tl_graph::WebNode],
    pub edges: &'a [tl_graph::WebEdge],
}

/// Exports food web nodes, trophic levels with uncertainty, and channel-separated edge counts as JSON.
pub fn export_web_json(web: &FoodWeb) -> LedgerResult<String> {
    let metrics = compute_web_metrics(web)?;
    let trophic_levels = compute_trophic_levels_with_uncertainty(web, 32, 42)?;
    let payload = ExportedWebBundle {
        schema_version: "trophic-web-export/v1",
        label: &web.label,
        metrics,
        trophic_levels,
        nodes: &web.nodes,
        edges: &web.edges,
    };
    Ok(serde_json::to_string_pretty(&payload)?)
}

/// Exports edge list and channel provenance counts as CSV.
pub fn export_web_csv(web: &FoodWeb) -> String {
    let mut out = String::from(
        "consumer_id,consumer_name,resource_id,resource_name,weight,weight_sd,feeding_records,citation_records,co_occurrence_records\n",
    );
    for e in &web.edges {
        let cname = &web.nodes[e.consumer_idx].accepted_name;
        let rname = &web.nodes[e.resource_idx].accepted_name;
        out.push_str(&format!(
            "\"{}\",\"{}\",\"{}\",\"{}\",{:.4},{:.4},{},{},{}\n",
            e.consumer_id.as_str(),
            cname.replace('"', "'"),
            e.resource_id.as_str(),
            rname.replace('"', "'"),
            e.weight,
            e.weight_sd,
            e.feeding_records,
            e.citation_records,
            e.co_occurrence_records
        ));
    }
    out
}

/// Exports food web into standard GraphML XML preserving trophic attributes and evidence counts.
pub fn export_web_graphml(web: &FoodWeb) -> LedgerResult<String> {
    let tl = tl_graph::compute_trophic_levels(web)?;
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <graphml xmlns=\"http://graphml.graphdrawing.org/xmlns\">\n\
         <key id=\"name\" for=\"node\" attr.name=\"accepted_name\" attr.type=\"string\"/>\n\
         <key id=\"tl\" for=\"node\" attr.name=\"trophic_level\" attr.type=\"double\"/>\n\
         <key id=\"sensitive\" for=\"node\" attr.name=\"sensitive\" attr.type=\"boolean\"/>\n\
         <key id=\"weight\" for=\"edge\" attr.name=\"weight\" attr.type=\"double\"/>\n\
         <key id=\"feeding\" for=\"edge\" attr.name=\"feeding_records\" attr.type=\"int\"/>\n\
         <graph id=\"trophic_web\" edgedefault=\"directed\">\n",
    );
    for (i, n) in web.nodes.iter().enumerate() {
        xml.push_str(&format!(
            "  <node id=\"{}\"><data key=\"name\">{}</data><data key=\"tl\">{:.4}</data><data key=\"sensitive\">{}</data></node>\n",
            escape_xml(n.taxon_id.as_str()),
            escape_xml(&n.accepted_name),
            tl[i],
            n.sensitive
        ));
    }
    for (idx, e) in web.edges.iter().enumerate() {
        xml.push_str(&format!(
            "  <edge id=\"e{}\" source=\"{}\" target=\"{}\"><data key=\"weight\">{:.4}</data><data key=\"feeding\">{}</data></edge>\n",
            idx,
            escape_xml(e.consumer_id.as_str()),
            escape_xml(e.resource_id.as_str()),
            e.weight,
            e.feeding_records
        ));
    }
    xml.push_str("</graph>\n</graphml>\n");
    Ok(xml)
}

fn escape_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
