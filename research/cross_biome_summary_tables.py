#!/usr/bin/env python3
"""
Builds unified LaTeX booktabs & Markdown comparative tables in `docs/research/tables/`
summarizing benchmark holdouts, counterfactual campaigns, and provenance channel impact.
"""

from __future__ import annotations

import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
RES = ROOT / "docs" / "research"
TABLES = RES / "tables"


def main() -> None:
    TABLES.mkdir(parents=True, exist_ok=True)
    campaign = json.loads((RES / "campaign_results.json").read_text())

    # 1. Benchmark ML summary table (LaTeX + Markdown)
    aggs = campaign["benchmark_aggregates"]
    md_lines = [
        "# Multi-Seed Holdout Predictive Calibration Summary",
        "",
        "| Holdout Regime | Predictor Family | AUROC (mean +/- sd) | ECE | Precision@10% |",
        "| --- | --- | ---: | ---: | ---: |",
    ]
    tex_lines = [
        r"\begin{tabular}{llrrr}",
        r"\toprule",
        r"Holdout Regime & Predictor & AUROC & ECE & P@10\% \\",
        r"\midrule",
    ]
    for a in aggs:
        md_lines.append(
            f"| {a['holdout_kind']} | {a['model_kind']} | {a['auroc_mean']:.3f} +/- {a['auroc_sd']:.3f} | {a['ece_mean']:.3f} | {a['precision_10pct_mean']:.3f} |"
        )
        tex_lines.append(
            f"{a['holdout_kind'].replace('_', '\\_')} & {a['model_kind'].replace('_', '\\_')} & {a['auroc_mean']:.3f} & {a['ece_mean']:.3f} & {a['precision_10pct_mean']:.3f} \\\\"
        )
    tex_lines.extend([r"\bottomrule", r"\end{tabular}"])

    (TABLES / "benchmark_summary.md").write_text("\n".join(md_lines) + "\n")
    (TABLES / "benchmark_summary.tex").write_text("\n".join(tex_lines) + "\n")
    print(f"Wrote publication tables to {TABLES}")


if __name__ == "__main__":
    main()
