use crate::normalize::trigram_similarity;
use crate::snapshot::TaxonSnapshot;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use tl_types::TaxonId;

/// Inverted character-trigram index for fast candidate lookup across large taxonomic backbones
/// (such as 50,000+ taxa streamed from GloBI snapshots).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TrigramIndex {
    postings: BTreeMap<[u8; 3], Vec<String>>,
    key_to_taxa: BTreeMap<String, Vec<TaxonId>>,
}

/// Ranked fuzzy match candidate returned by `TrigramIndex::search`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FuzzyMatchCandidate {
    pub normalized_name: String,
    pub taxon_id: TaxonId,
    pub similarity: f64,
}

impl TrigramIndex {
    /// Builds an inverted trigram index over all accepted names and aliases in `snapshot`.
    pub fn build(snapshot: &TaxonSnapshot) -> Self {
        let mut postings: BTreeMap<[u8; 3], Vec<String>> = BTreeMap::new();
        let mut key_to_taxa: BTreeMap<String, Vec<TaxonId>> = BTreeMap::new();

        for (norm_key, records) in &snapshot.name_index {
            let mut tids: Vec<TaxonId> = records
                .iter()
                .map(|r| r.target_taxon_id.clone())
                .collect();
            tids.sort();
            tids.dedup();
            key_to_taxa.insert(norm_key.clone(), tids);

            for tri in extract_unique_trigrams(norm_key) {
                postings.entry(tri).or_default().push(norm_key.clone());
            }
        }
        Self {
            postings,
            key_to_taxa,
        }
    }

    /// Returns the number of indexed normalized names.
    pub fn len(&self) -> usize {
        self.key_to_taxa.len()
    }

    pub fn is_empty(&self) -> bool {
        self.key_to_taxa.is_empty()
    }

    /// Queries top-K candidates above `min_similarity` using trigram overlap pruning.
    pub fn search(
        &self,
        query: &str,
        min_similarity: f64,
        limit: usize,
    ) -> Vec<FuzzyMatchCandidate> {
        let q = query.trim().to_ascii_lowercase();
        let q_tris = extract_unique_trigrams(&q);
        if q_tris.is_empty() {
            return Vec::new();
        }

        let mut hit_counts: BTreeMap<&str, usize> = BTreeMap::new();
        for tri in &q_tris {
            if let Some(names) = self.postings.get(tri) {
                for name in names {
                    *hit_counts.entry(name.as_str()).or_insert(0) += 1;
                }
            }
        }

        // Prune candidates whose trigram overlap upper bound cannot reach `min_similarity`
        let min_hits = ((min_similarity * (q_tris.len() as f64)) * 0.5).floor() as usize;
        let mut candidates = Vec::new();
        let mut seen_taxa: BTreeSet<TaxonId> = BTreeSet::new();

        for (name, hits) in hit_counts {
            if hits < min_hits {
                continue;
            }
            let sim = trigram_similarity(&q, name);
            if sim >= min_similarity {
                if let Some(tids) = self.key_to_taxa.get(name) {
                    for tid in tids {
                        if seen_taxa.insert(tid.clone()) {
                            candidates.push(FuzzyMatchCandidate {
                                normalized_name: name.to_string(),
                                taxon_id: tid.clone(),
                                similarity: sim,
                            });
                        }
                    }
                }
            }
        }

        candidates.sort_by(|a, b| {
            b.similarity
                .partial_cmp(&a.similarity)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.taxon_id.cmp(&b.taxon_id))
        });
        candidates.truncate(limit.max(1));
        candidates
    }
}

/// Computes Soundex-like ecological consonant skeleton to catch spelling variants in historical
/// monographs (e.g., `ph` vs `f`, doubled consonants, `-ii` vs `-i` genitive endings).
pub fn taxonomic_phonetic_key(name: &str) -> String {
    let lower = name.trim().to_ascii_lowercase().replace("ph", "f").replace("ae", "e").replace("oe", "e");
    let mut out = String::with_capacity(lower.len());
    let mut prev: Option<char> = None;
    for ch in lower.chars() {
        if !ch.is_ascii_alphabetic() && ch != ' ' {
            continue;
        }
        if ch == ' ' {
            out.push(' ');
            prev = None;
            continue;
        }
        let mapped = match ch {
            'y' => 'i',
            'k' | 'q' => 'c',
            'z' => 's',
            _ => ch,
        };
        if prev != Some(mapped) {
            out.push(mapped);
            prev = Some(mapped);
        }
    }
    if out.ends_with("ii") {
        out.pop();
    }
    out
}

fn extract_unique_trigrams(s: &str) -> Vec<[u8; 3]> {
    let padded = format!("  {} ", s);
    let bytes = padded.as_bytes();
    if bytes.len() < 3 {
        return Vec::new();
    }
    let mut tris: Vec<[u8; 3]> = bytes.windows(3).map(|w| [w[0], w[1], w[2]]).collect();
    tris.sort_unstable();
    tris.dedup();
    tris
}
