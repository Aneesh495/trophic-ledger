use tl_graph::{compute_trophic_levels_with_uncertainty, FoodWeb};
use tl_types::LedgerResult;

fn xml_escape(raw: &str) -> String {
    raw.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Renders a standalone vertical-trophic-level SVG food web diagram suitable for publication supplements.
pub fn render_food_web_svg(web: &FoodWeb, max_nodes: usize) -> LedgerResult<String> {
    let tls = compute_trophic_levels_with_uncertainty(web, 16, 42)?;
    let limit = max_nodes.clamp(4, 48).min(web.nodes.len());
    let width = 920.0_f64;
    let height = 560.0_f64;

    let mut level_buckets: std::collections::BTreeMap<usize, Vec<usize>> =
        std::collections::BTreeMap::new();
    for (idx, tl) in tls.iter().take(limit).enumerate() {
        let band = tl.point_tl.round().clamp(1.0, 5.0) as usize;
        level_buckets.entry(band).or_default().push(idx);
    }

    let mut coords = vec![(width * 0.5, height * 0.5); limit];
    for (band, members) in &level_buckets {
        let y = 490.0 - ((*band as f64 - 1.0) / 4.0) * 410.0;
        let m = members.len().max(1);
        for (pos, &idx) in members.iter().enumerate() {
            let x = 80.0 + ((pos as f64 + 0.5) / m as f64) * 760.0;
            coords[idx] = (x, y);
        }
    }

    let mut svg = String::new();
    svg.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {} {}\" width=\"{}\" height=\"{}\">\n",
        width, height, width, height
    ));
    svg.push_str("<rect width=\"100%\" height=\"100%\" fill=\"#0f1419\"/>\n");
    svg.push_str(&format!(
        "<text x=\"24\" y=\"32\" fill=\"#e6edf3\" font-family=\"sans-serif\" font-size=\"18\" font-weight=\"bold\">{} ({} nodes rendered)</text>\n",
        xml_escape(&web.label),
        limit
    ));

    // Edges
    for e in &web.edges {
        if e.consumer_idx < limit && e.resource_idx < limit {
            let (x1, y1) = coords[e.resource_idx];
            let (x2, y2) = coords[e.consumer_idx];
            let w = (0.7 + e.weight.ln_1p() * 0.6).clamp(0.7, 3.2);
            svg.push_str(&format!(
                "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"rgba(56,189,248,0.35)\" stroke-width=\"{:.2}\"/>\n",
                x1, y1, x2, y2, w
            ));
        }
    }

    // Nodes
    for i in 0..limit {
        let nd = &web.nodes[i];
        let (cx, cy) = coords[i];
        let color = if nd.sensitive {
            "#f43f5e"
        } else if tls[i].is_basal {
            "#22c55e"
        } else {
            "#38bdf8"
        };
        svg.push_str(&format!(
            "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"7\" fill=\"{}\" stroke=\"#0f1419\" stroke-width=\"1.5\"><title>{} (TL {:.2})</title></circle>\n",
            cx,
            cy,
            color,
            xml_escape(&nd.accepted_name),
            tls[i].point_tl
        ));
    }
    svg.push_str("</svg>\n");
    Ok(svg)
}
