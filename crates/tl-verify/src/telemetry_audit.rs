use crate::acceptance::AcceptanceBundle;
use crate::merkle_audit::{compute_bundle_merkle_root, MerkleIntegrityTree};
use serde::{Deserialize, Serialize};
use tl_types::sha256_canonical_json;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BundleMerkleReceipt {
    pub bundle_run_id: String,
    pub merkle_tree: MerkleIntegrityTree,
    pub gate_pass_count: usize,
    pub gate_total_count: usize,
}

/// Generates a deterministic SHA-256 Merkle tree digest covering every major sub-report
/// inside an `AcceptanceBundle` (gates, oracles, ML benchmarks, counterfactuals, demonstration).
pub fn build_acceptance_merkle_receipt(bundle: &AcceptanceBundle) -> BundleMerkleReceipt {
    let mut leaves = Vec::new();
    let push_leaf = |vec: &mut Vec<(String, String)>, label: &str, val: serde_json::Value| {
        if let Ok(d) = sha256_canonical_json(&val) {
            vec.push((label.to_string(), d.0));
        }
    };
    push_leaf(&mut leaves, "corpus_summary", serde_json::json!(bundle.corpus_summary));
    push_leaf(&mut leaves, "gates", serde_json::json!(bundle.gates));
    push_leaf(&mut leaves, "g02_graph_oracles", serde_json::json!(bundle.g02_graph_oracles));
    push_leaf(&mut leaves, "g02_stability_oracles", serde_json::json!(bundle.g02_stability_oracles));
    push_leaf(&mut leaves, "g03_benchmarks", serde_json::json!(bundle.benchmark_report));
    push_leaf(&mut leaves, "g04_counterfactuals", serde_json::json!(bundle.counterfactual_report));
    push_leaf(&mut leaves, "demonstration", serde_json::json!(bundle.demonstration_receipt));

    let merkle_tree = compute_bundle_merkle_root(&leaves);
    let pass_cnt = bundle.gates.iter().filter(|g| g.passed).count();

    BundleMerkleReceipt {
        bundle_run_id: bundle.source_revision.clone(),
        merkle_tree,
        gate_pass_count: pass_cnt,
        gate_total_count: bundle.gates.len(),
    }
}
