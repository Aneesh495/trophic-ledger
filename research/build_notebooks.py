#!/usr/bin/env python3
"""
Programmatically constructs and executes Trophic Ledger's 4 reproducible
research notebooks from script definitions (`notebooks/*.ipynb`).
"""

from __future__ import annotations

import argparse
import subprocess
import sys
from pathlib import Path
from typing import List

import nbformat as nbf

ROOT = Path(__file__).resolve().parent.parent
NB_DIR = ROOT / "notebooks"


def make_nb(title: str, intro_md: str, code_blocks: List[str]) -> nbf.NotebookNode:
    nb = nbf.v4.new_notebook()
    cells = [nbf.v4.new_markdown_cell(f"# {title}\n\n{intro_md}")]
    for code in code_blocks:
        cells.append(nbf.v4.new_code_cell(code.strip()))
    nb["cells"] = cells
    nb["metadata"] = {
        "kernelspec": {
            "display_name": "Python 3",
            "language": "python",
            "name": "python3",
        },
        "language_info": {"name": "python", "version": "3.14"},
    }
    return nb


def build_all() -> List[Path]:
    NB_DIR.mkdir(parents=True, exist_ok=True)
    paths: List[Path] = []

    nb1 = make_nb(
        "01. Corpus Provenance, Licensing, and Channel Separation",
        "Audits the verified Trophic Ledger corpus across GloBI, GBIF, and synthetic multi-biome surveys.",
        [
            """
import json
from pathlib import Path
data = json.loads(Path("../docs/research/campaign_results.json").read_text())
cs = data["corpus_summary"]
print("Total interactions:", cs["total_interactions"])
print("Distinct taxa:", cs["distinct_taxa"])
print("By channel:", cs["by_channel"])
print("By license:", cs["by_license"])
""",
            """
import pandas as pd
df_kind = pd.DataFrame(
    sorted(cs["by_interaction_kind"].items(), key=lambda x: x[1], reverse=True),
    columns=["interaction_kind", "count"],
)
df_kind
""",
        ],
    )
    p1 = NB_DIR / "01_corpus_and_provenance.ipynb"
    nbf.write(nb1, p1)
    paths.append(p1)

    nb2 = make_nb(
        "02. Taxon Resolution, Sampling Effort, and Provenance Shift",
        "Examines how historical synonyms, homonyms, and separating citations from direct feeding alter ecological conclusions.",
        [
            """
import json
from pathlib import Path
impact = json.loads(Path("../docs/research/provenance_impact.json").read_text())
for k, v in impact.items():
    print(f"{k}: {v}")
""",
            """
data = json.loads(Path("../docs/research/campaign_results.json").read_text())
demo = data["demonstration_receipt"]
import pandas as pd
pd.DataFrame(demo["effort_sweep"])[["effort_multiplier", "calibrated_probability", "logit"]]
""",
        ],
    )
    p2 = NB_DIR / "02_taxon_and_sampling_bias.ipynb"
    nbf.write(nb2, p2)
    paths.append(p2)

    nb3 = make_nb(
        "03. Relation Predictor Benchmarks and Calibration",
        "Evaluates Abundance+Taxonomy baselines against Bilinear, Graph+Trait MLP, and GBDT across 3 seeds and geographic/taxon holdouts.",
        [
            """
import json, pandas as pd
from pathlib import Path
data = json.loads(Path("../docs/research/campaign_results.json").read_text())
df = pd.DataFrame(data["benchmark_aggregates"])
df[["holdout_kind", "model_kind", "auroc_mean", "auroc_sd", "ece_mean", "brier_mean", "precision_10pct_mean"]]
""",
            """
print("Unfavorable / null generalization notes:")
for note in data.get("unfavorable_and_null_results", []):
    print("-", note)
""",
        ],
    )
    p3 = NB_DIR / "03_model_benchmarks_and_calibration.ipynb"
    nbf.write(nb3, p3)
    paths.append(p3)

    nb4 = make_nb(
        "04. Counterfactual Cascades, Stability Oracles, and Hypotheses",
        "Inspects ATN vs GLV counterfactual scenarios, bootstrap intervals, and Graph/Stability oracle checks.",
        [
            """
import json, pandas as pd
from pathlib import Path
data = json.loads(Path("../docs/research/campaign_results.json").read_text())
outcomes = data["h2_transfer_cascades"]["outcomes"]
df = pd.DataFrame([
    {
        "intervention": o["intervention_name"],
        "family": o["parameter_family"],
        "surviving": f"{o['scenario_surviving']}/{o['baseline_surviving']}",
        "rel_biomass_pct": round(o["relative_total_biomass_change"] * 100, 2),
        "spectral_abscissa": round(o["stability"]["spectral_abscissa"], 4),
        "contrary_or_null": o["contrary_or_null_outcome"],
    }
    for o in outcomes
])
df
""",
            """
print("Graph oracles verified:", all(o["passed"] for o in data["g02_graph_oracles"]))
print("Stability oracles verified:", all(o["passed"] for o in data["g02_stability_oracles"]))
""",
        ],
    )
    p4 = NB_DIR / "04_cascades_and_hypotheses.ipynb"
    nbf.write(nb4, p4)
    paths.append(p4)

    return paths


def execute_notebooks(paths: List[Path]) -> None:
    for p in paths:
        subprocess.run(
            [
                sys.executable,
                "-m",
                "nbconvert",
                "--to",
                "notebook",
                "--execute",
                "--inplace",
                str(p),
            ],
            cwd=str(NB_DIR),
            check=True,
        )
        print(f"Executed {p}")


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--execute", action="store_true")
    args = parser.parse_args()
    paths = build_all()
    if args.execute:
        execute_notebooks(paths)
    else:
        print(f"Built {len(paths)} notebooks in {NB_DIR} (pass --execute to run cells)")


if __name__ == "__main__":
    main()
