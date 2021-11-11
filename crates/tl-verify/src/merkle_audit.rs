use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Cryptographic SHA-256 Merkle root summary proving artifact manifest integrity.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MerkleIntegrityTree {
    pub leaf_count: usize,
    pub tree_depth: usize,
    pub merkle_root_sha256: String,
    pub leaf_labels: Vec<String>,
}

fn sha256_pair_hex(left_hex: &str, right_hex: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(left_hex.as_bytes());
    hasher.update(b"|");
    hasher.update(right_hex.as_bytes());
    hex::encode(hasher.finalize())
}

/// Computes a deterministic binary SHA-256 Merkle tree root over sorted `(label, sha256)` leaf digests.
pub fn compute_bundle_merkle_root(leaves: &[(String, String)]) -> MerkleIntegrityTree {
    if leaves.is_empty() {
        return MerkleIntegrityTree {
            leaf_count: 0,
            tree_depth: 0,
            merkle_root_sha256: "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855".into(),
            leaf_labels: Vec::new(),
        };
    }

    let mut sorted = leaves.to_vec();
    sorted.sort_by(|a, b| a.0.cmp(&b.0));

    let labels: Vec<String> = sorted.iter().map(|(l, _)| l.clone()).collect();
    let mut layer: Vec<String> = sorted
        .into_iter()
        .map(|(l, h)| sha256_pair_hex(&l, &h))
        .collect();
    let mut depth = 0usize;

    while layer.len() > 1 {
        let mut next = Vec::with_capacity(layer.len().div_ceil(2));
        for pair in layer.chunks(2) {
            if pair.len() == 2 {
                next.push(sha256_pair_hex(&pair[0], &pair[1]));
            } else {
                next.push(sha256_pair_hex(&pair[0], &pair[0]));
            }
        }
        layer = next;
        depth += 1;
    }

    MerkleIntegrityTree {
        leaf_count: labels.len(),
        tree_depth: depth,
        merkle_root_sha256: layer.into_iter().next().unwrap_or_default(),
        leaf_labels: labels,
    }
}
