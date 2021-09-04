#!/usr/bin/env python3
"""
Generates reproducible publication figures from verified Trophic Ledger outputs
into `docs/research/figures/`.
"""

from __future__ import annotations

import json
from pathlib import Path

import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
import numpy as np

ROOT = Path(__file__).resolve().parent.parent
CAMPAIGN_JSON = ROOT / "docs" / "research" / "campaign_results.json"
FIG_DIR = ROOT / "docs" / "research" / "figures"

plt.rcParams.update(
    {
        "figure.dpi": 160,
        "axes.spines.top": False,
        "axes.spines.right": False,
        "axes.grid": True,
        "grid.alpha": 0.25,
        "font.size": 10,
    }
)


def plot_corpus_provenance(data: dict) -> None:
    cs = data["corpus_summary"]
    fig, (ax1, ax2) = plt.subplots(1, 2, figsize=(11, 4.2))

    channels = cs["by_channel"]
    ch_names = list(channels.keys())
    ch_vals = [channels[k] for k in ch_names]
    colors = ["#22c55e" if "Direct" in k else "#a78bfa" if "Lit" in k else "#f59e0b" for k in ch_names]
    ax1.bar(ch_names, ch_vals, color=colors)
    ax1.set_yscale("log")
    ax1.set_title(f"Separated Evidence Channels (N={cs['total_interactions']:,})")
    ax1.set_ylabel("Interaction Records (log scale)")
    for i, v in enumerate(ch_vals):
        ax1.text(i, v * 1.15, f"{v:,}", ha="center", va="bottom", fontsize=8)

    kinds = sorted(cs["by_interaction_kind"].items(), key=lambda x: x[1], reverse=True)
    ax2.barh([k for k, _ in kinds][::-1], [v for _, v in kinds][::-1], color="#38bdf8")
    ax2.set_xscale("log")
    ax2.set_title("Interaction Kinds Across Licensed Sources")
    ax2.set_xlabel("Record Count (log scale)")

    fig.tight_layout()
    fig.savefig(FIG_DIR / "fig01_corpus_provenance.png")
    plt.close(fig)


def plot_calibration_and_holdouts(data: dict) -> None:
    aggs = data["benchmark_aggregates"]
    holdouts = sorted({a["holdout_kind"] for a in aggs})
    models = [
        "abundance_taxonomy_baseline",
        "bilinear_trait_model",
        "graph_trait_mlp",
        "gradient_boosted_trees",
    ]
    labels = ["Abundance+Tax", "Bilinear Trait", "Graph+Trait MLP", "GBDT"]

    fig, (ax1, ax2) = plt.subplots(1, 2, figsize=(12, 4.5))
    x = np.arange(len(holdouts))
    w = 0.19

    for idx, (m, lbl) in enumerate(zip(models, labels)):
        vals = []
        errs = []
        eces = []
        for h in holdouts:
            row = next((a for a in aggs if a["holdout_kind"] == h and a["model_kind"] == m), None)
            vals.append(row["auroc_mean"] if row else 0.5)
            errs.append(row["auroc_sd"] if row else 0.0)
            eces.append(row["ece_mean"] if row else 0.0)
        offset = (idx - 1.5) * w
        ax1.bar(x + offset, vals, w, yerr=errs, capsize=3, label=lbl)
        ax2.bar(x + offset, eces, w, label=lbl)

    ax1.axhline(0.5, color="#64748b", linestyle="--", linewidth=1)
    ax1.set_xticks(x)
    ax1.set_xticklabels([h.replace("_", "\n") for h in holdouts], fontsize=8)
    ax1.set_ylim(0.4, 1.05)
    ax1.set_ylabel("Held-Out AUROC (mean +/- SD, 3 seeds)")
    ax1.set_title("Relation Predictor Generalization Across Holdouts")
    ax1.legend(fontsize=8, loc="lower right")

    ax2.set_xticks(x)
    ax2.set_xticklabels([h.replace("_", "\n") for h in holdouts], fontsize=8)
    ax2.set_ylabel("Expected Calibration Error (ECE)")
    ax2.set_title("Platt-Calibrated Error Across Holdouts")
    ax2.legend(fontsize=8, loc="upper right")

    fig.tight_layout()
    fig.savefig(FIG_DIR / "fig02_calibration_holdouts.png")
    plt.close(fig)


def plot_counterfactual_cascades(data: dict) -> None:
    outcomes = data["h2_transfer_cascades"]["outcomes"]
    fig, ax = plt.subplots(figsize=(10, 4.6))

    interventions = []
    for o in outcomes:
        if o["intervention_name"] not in interventions:
            interventions.append(o["intervention_name"])

    x = np.arange(len(interventions))
    atn_vals = []
    glv_vals = []
    for inv in interventions:
        r_atn = next((o for o in outcomes if o["intervention_name"] == inv and "ATN" in o["parameter_family"]), None)
        r_glv = next((o for o in outcomes if o["intervention_name"] == inv and "GLV" in o["parameter_family"]), None)
        atn_vals.append((r_atn["relative_total_biomass_change"] * 100) if r_atn else 0.0)
        glv_vals.append((r_glv["relative_total_biomass_change"] * 100) if r_glv else 0.0)

    ax.bar(x - 0.18, atn_vals, 0.35, label="ATN Bioenergetic", color="#38bdf8")
    ax.bar(x + 0.18, glv_vals, 0.35, label="GLV Reference", color="#f59e0b")
    ax.axhline(0.0, color="#475569", linewidth=1)
    ax.set_xticks(x)
    ax.set_xticklabels(interventions, rotation=15, ha="right", fontsize=8)
    ax.set_ylabel("Net Ecosystem Biomass Change (%)")
    ax.set_title("Counterfactual Projections Across Two Dynamical Families")
    ax.legend()

    fig.tight_layout()
    fig.savefig(FIG_DIR / "fig03_transfer_efficiency_cascades.png")
    plt.close(fig)


def plot_biome_structural_comparison(data: dict) -> None:
    biomes = data["biomes"]
    names = list(biomes.keys())
    conn = [biomes[k]["metrics"]["directed_connectance"] for k in names]
    mod = [biomes[k]["metrics"]["modularity_q"] for k in names]
    max_tl = [biomes[k]["metrics"]["max_trophic_level"] for k in names]

    fig, (ax1, ax2) = plt.subplots(1, 2, figsize=(10.5, 4.2))
    x = np.arange(len(names))
    ax1.bar(x - 0.18, conn, 0.35, label="Directed Connectance", color="#22c55e")
    ax1.bar(x + 0.18, mod, 0.35, label="Modularity Q", color="#a78bfa")
    ax1.set_xticks(x)
    ax1.set_xticklabels([n.title() for n in names])
    ax1.set_title("Cross-Biome Food Web Topology")
    ax1.legend()

    ax2.bar(names, max_tl, color="#0ea5e9")
    ax2.set_title("Maximum Fractional Trophic Level by Biome")
    ax2.set_ylabel("Trophic Level")
    ax2.set_xticklabels([n.title() for n in names])

    fig.tight_layout()
    fig.savefig(FIG_DIR / "fig04_biome_topology.png")
    plt.close(fig)


def plot_provenance_demonstration(data: dict) -> None:
    demo = data["demonstration_receipt"]
    sweep = demo["effort_sweep"]
    efforts = [s["effort_multiplier"] for s in sweep]
    probs = [s["calibrated_probability"] * 100 for s in sweep]

    fig, (ax1, ax2) = plt.subplots(1, 2, figsize=(11, 4.2))
    channels = ["Direct Feeding", "Co-Occurrence", "Lit. Citations"]
    scores = [demo["feeding_support_score"], demo["co_occurrence_score"], demo["citation_score"]]
    ax1.bar(channels, scores, color=["#22c55e", "#f59e0b", "#a78bfa"])
    ax1.set_ylim(0, 1.05)
    ax1.set_ylabel("Separated Support Score")
    ax1.set_title(f"Channel Separation on {demo['edge_id']}")

    ax2.plot(efforts, probs, marker="o", linewidth=2.2, color="#38bdf8")
    ax2.set_xscale("log")
    ax2.set_xlabel("Survey Effort Multiplier (log scale)")
    ax2.set_ylabel("Calibrated Hypothesis Probability (%)")
    ax2.set_title("Sampling Effort Sensitivity Without Confidence Laundering")

    fig.tight_layout()
    fig.savefig(FIG_DIR / "fig05_provenance_conclusion_shift.png")
    plt.close(fig)


def main() -> None:
    FIG_DIR.mkdir(parents=True, exist_ok=True)
    data = json.loads(CAMPAIGN_JSON.read_text())
    plot_corpus_provenance(data)
    plot_calibration_and_holdouts(data)
    plot_counterfactual_cascades(data)
    plot_biome_structural_comparison(data)
    plot_provenance_demonstration(data)
    print(f"Generated 5 publication figures in {FIG_DIR}")


if __name__ == "__main__":
    main()
