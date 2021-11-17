use tl_graph::WebMetrics;

/// Formats a LaTeX `booktabs` summary table comparing structural metrics across food webs or layers.
pub fn format_biome_metrics_latex(rows: &[(&str, &str, &WebMetrics)]) -> String {
    let mut out = String::new();
    out.push_str("\\begin{tabular}{llrrrrr}\n\\toprule\n");
    out.push_str("Biome & Layer & Species & Links & Connectance & Max TL & Modularity $Q$ \\\\\n\\midrule\n");
    for (biome, layer, m) in rows {
        out.push_str(&format!(
            "{} & {} & {} & {} & {:.4} & {:.3} & {:.3} \\\\\n",
            biome.replace('_', "\\_"),
            layer.replace('_', "\\_"),
            m.species_count,
            m.link_count,
            m.directed_connectance,
            m.max_trophic_level,
            m.modularity_q,
        ));
    }
    out.push_str("\\bottomrule\n\\end{tabular}\n");
    out
}
