use crate::normalize::{normalize_scientific_name, trigram_similarity};
use crate::snapshot::TaxonSnapshot;
use serde::{Deserialize, Serialize};
use tl_types::{
    AmbiguityFlag, LedgerError, LedgerResult, ResolutionOutcome, TaxonId, TaxonNameRecord, TaxonNode,
    TaxonRank, TaxonStatus,
};

/// Tuning parameters for taxonomic name resolution and ambiguity reporting.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ResolverConfig {
    pub fuzzy_threshold: f64,
    pub allow_genus_fallback: bool,
    pub prefer_temporal_validity: bool,
}

impl Default for ResolverConfig {
    fn default() -> Self {
        Self {
            fuzzy_threshold: 0.78,
            allow_genus_fallback: true,
            prefer_temporal_validity: true,
        }
    }
}

/// Deterministic, versioned taxonomic resolver supporting historical synonyms,
/// homonym disambiguation, rank fallbacks, and taxonomic distance queries.
#[derive(Debug, Clone)]
pub struct TaxonResolver {
    snapshot: TaxonSnapshot,
    config: ResolverConfig,
}

impl TaxonResolver {
    pub fn new(snapshot: TaxonSnapshot, config: ResolverConfig) -> Self {
        Self { snapshot, config }
    }

    pub fn snapshot(&self) -> &TaxonSnapshot {
        &self.snapshot
    }

    pub fn snapshot_mut(&mut self) -> &mut TaxonSnapshot {
        &mut self.snapshot
    }

    /// Resolves a raw taxon name with optional observation year, rank hint, and kingdom hint.
    pub fn resolve(
        &self,
        raw_name: &str,
        year: Option<i32>,
        kingdom_hint: Option<&str>,
    ) -> ResolutionOutcome {
        let Some((normalized, inferred_rank)) = normalize_scientific_name(raw_name) else {
            return ResolutionOutcome {
                query_name: raw_name.to_string(),
                query_year: year,
                resolved_taxon_id: None,
                accepted_name: None,
                resolved_rank: TaxonRank::Unranked,
                confidence: 0.0,
                flags: vec![AmbiguityFlag::UnresolvedToken],
                candidate_ids: Vec::new(),
                resolver_version: self.snapshot.resolver_version.clone(),
            };
        };

        let key = normalized.to_ascii_lowercase();
        if let Some(records) = self.snapshot.name_index.get(&key) {
            return self.disambiguate_exact(raw_name, year, inferred_rank, kingdom_hint, records);
        }

        // Genus fallback if species binomial is absent
        if self.config.allow_genus_fallback {
            if let Some((genus, _)) = normalized.split_once(' ') {
                let genus_key = genus.to_ascii_lowercase();
                if let Some(records) = self.snapshot.name_index.get(&genus_key) {
                    let mut outcome = self.disambiguate_exact(
                        raw_name,
                        year,
                        TaxonRank::Genus,
                        kingdom_hint,
                        records,
                    );
                    outcome.confidence *= 0.72;
                    if !outcome.flags.contains(&AmbiguityFlag::RankMismatch) {
                        outcome.flags.push(AmbiguityFlag::RankMismatch);
                    }
                    return outcome;
                }
            }
        }

        // Fuzzy trigram search across known names
        let mut best: Option<(f64, &TaxonNameRecord)> = None;
        for (idx_name, recs) in &self.snapshot.name_index {
            let sim = trigram_similarity(&key, idx_name);
            if sim >= self.config.fuzzy_threshold {
                for r in recs {
                    if best.map(|(b, _)| sim > b).unwrap_or(true) {
                        best = Some((sim, r));
                    }
                }
            }
        }
        if let Some((sim, rec)) = best {
            let node = self.snapshot.nodes.get(&rec.target_taxon_id);
            return ResolutionOutcome {
                query_name: raw_name.to_string(),
                query_year: year,
                resolved_taxon_id: Some(rec.target_taxon_id.clone()),
                accepted_name: node.map(|n| n.accepted_name.clone()),
                resolved_rank: node.map(|n| n.rank).unwrap_or(rec.rank),
                confidence: (sim * rec.confidence).clamp(0.1, 0.92),
                flags: vec![AmbiguityFlag::FuzzyCandidate],
                candidate_ids: vec![rec.target_taxon_id.clone()],
                resolver_version: self.snapshot.resolver_version.clone(),
            };
        }

        ResolutionOutcome {
            query_name: raw_name.to_string(),
            query_year: year,
            resolved_taxon_id: None,
            accepted_name: None,
            resolved_rank: inferred_rank,
            confidence: 0.0,
            flags: vec![AmbiguityFlag::UnresolvedToken],
            candidate_ids: Vec::new(),
            resolver_version: self.snapshot.resolver_version.clone(),
        }
    }

    fn disambiguate_exact(
        &self,
        raw_name: &str,
        year: Option<i32>,
        inferred_rank: TaxonRank,
        kingdom_hint: Option<&str>,
        records: &[TaxonNameRecord],
    ) -> ResolutionOutcome {
        let mut scored: Vec<(f64, &TaxonNameRecord, Vec<AmbiguityFlag>)> = Vec::new();
        let homonym_collision = records
            .iter()
            .map(|r| &r.target_taxon_id)
            .collect::<std::collections::BTreeSet<_>>()
            .len()
            > 1;

        for rec in records {
            let mut score = rec.confidence;
            let mut flags = Vec::new();
            match rec.status {
                TaxonStatus::Accepted => flags.push(AmbiguityFlag::ExactAccepted),
                TaxonStatus::Synonym => {
                    score *= 0.92;
                    flags.push(AmbiguityFlag::SynonymMapped);
                }
                TaxonStatus::Historical => {
                    score *= 0.88;
                    flags.push(AmbiguityFlag::HistoricalUsage);
                }
                TaxonStatus::Homonym => {
                    score *= 0.78;
                    flags.push(AmbiguityFlag::HomonymConflict);
                }
                TaxonStatus::Doubtful => {
                    score *= 0.65;
                    flags.push(AmbiguityFlag::HistoricalUsage);
                }
            }
            if homonym_collision && !flags.contains(&AmbiguityFlag::HomonymConflict) {
                flags.push(AmbiguityFlag::HomonymConflict);
                score *= 0.85;
            }
            if let (Some(kh), Some(node)) = (kingdom_hint, self.snapshot.nodes.get(&rec.target_taxon_id)) {
                if let Some(nk) = &node.kingdom {
                    if nk.eq_ignore_ascii_case(kh) {
                        score += 0.15;
                    } else {
                        score *= 0.35;
                    }
                }
            }
            if self.config.prefer_temporal_validity {
                if let Some(obs_y) = year {
                    let from_ok = rec.valid_from_year.map(|f| obs_y >= f).unwrap_or(true);
                    let to_ok = rec.valid_to_year.map(|t| obs_y <= t).unwrap_or(true);
                    if from_ok && to_ok {
                        score += 0.08;
                    } else {
                        score *= 0.82;
                        if !flags.contains(&AmbiguityFlag::HistoricalUsage) {
                            flags.push(AmbiguityFlag::HistoricalUsage);
                        }
                    }
                }
            }
            if rec.rank != inferred_rank && inferred_rank != TaxonRank::Unranked {
                flags.push(AmbiguityFlag::RankMismatch);
            }
            scored.push((score.clamp(0.05, 1.0), rec, flags));
        }

        scored.sort_by(|a, b| {
            b.0.partial_cmp(&a.0)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.1.target_taxon_id.cmp(&b.1.target_taxon_id))
        });

        let candidate_ids: Vec<TaxonId> = scored
            .iter()
            .map(|(_, r, _)| r.target_taxon_id.clone())
            .collect();
        let (best_score, best_rec, best_flags) = &scored[0];
        let node = self.snapshot.nodes.get(&best_rec.target_taxon_id);

        ResolutionOutcome {
            query_name: raw_name.to_string(),
            query_year: year,
            resolved_taxon_id: Some(best_rec.target_taxon_id.clone()),
            accepted_name: node.map(|n| n.accepted_name.clone()),
            resolved_rank: node.map(|n| n.rank).unwrap_or(best_rec.rank),
            confidence: *best_score,
            flags: best_flags.clone(),
            candidate_ids,
            resolver_version: self.snapshot.resolver_version.clone(),
        }
    }

    /// Registers a newly observed external taxon dynamically if not already present,
    /// preserving full lineage parsed from GloBI/GBIF pipe-delimited taxonomy paths.
    pub fn ensure_taxon_from_path(
        &mut self,
        raw_name: &str,
        external_id: Option<&str>,
        path_names: Option<&str>,
        rank_hint: Option<&str>,
    ) -> LedgerResult<TaxonId> {
        let outcome = self.resolve(raw_name, None, None);
        if let Some(tid) = outcome.resolved_taxon_id {
            if outcome.confidence >= 0.75 && !outcome.flags.contains(&AmbiguityFlag::RankMismatch) {
                return Ok(tid);
            }
        }
        let (norm_name, inferred_rank) = normalize_scientific_name(raw_name).ok_or_else(|| {
            LedgerError::TaxonomyResolutionError {
                query: raw_name.to_string(),
                reason: "unparseable or citation-noise taxon token".into(),
            }
        })?;
        let rank = rank_hint
            .map(TaxonRank::parse)
            .filter(|r| *r != TaxonRank::Unranked)
            .unwrap_or(inferred_rank);

        let slug = norm_name.replace(' ', "_");
        let taxon_id = if let Some(ext) = external_id.filter(|s| !s.trim().is_empty() && !s.contains("no:match")) {
            TaxonId(ext.trim().to_string())
        } else {
            TaxonId(format!("TL:{}", slug))
        };

        if self.snapshot.nodes.contains_key(&taxon_id) {
            return Ok(taxon_id);
        }

        let lineage: Vec<String> = path_names
            .unwrap_or("")
            .split('|')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty() && s != "None")
            .collect();

        let node = TaxonNode {
            taxon_id: taxon_id.clone(),
            accepted_name: norm_name.clone(),
            rank,
            status: TaxonStatus::Accepted,
            authority: "GloBI/GBIF Dynamic Ingest".to_string(),
            authority_year: None,
            kingdom: lineage.get(1).cloned().or_else(|| lineage.first().cloned()),
            phylum: lineage.get(2).cloned(),
            class: lineage.get(3).cloned(),
            order: lineage.get(4).cloned(),
            family: lineage.get(5).cloned(),
            genus: norm_name.split_whitespace().next().map(|s| s.to_string()),
            species: if rank == TaxonRank::Species || rank == TaxonRank::Subspecies {
                Some(norm_name.clone())
            } else {
                None
            },
            vernacular_name: None,
            valid_from_year: None,
            valid_to_year: None,
            authority_source: "dynamic-ingest".to_string(),
            resolver_version: self.snapshot.resolver_version.clone(),
        };
        self.snapshot.insert_node(node);
        Ok(taxon_id)
    }

    /// Computes normalized taxonomic distance in `[0.0, 1.0]` where `0.0` is identical taxon
    /// and `1.0` indicates different kingdoms or unresolved lineages.
    pub fn taxonomic_distance(&self, a: &TaxonId, b: &TaxonId) -> f64 {
        if a == b {
            return 0.0;
        }
        let (Some(na), Some(nb)) = (self.snapshot.nodes.get(a), self.snapshot.nodes.get(b)) else {
            return 1.0;
        };
        let pairs = [
            (&na.genus, &nb.genus, 0.15),
            (&na.family, &nb.family, 0.30),
            (&na.order, &nb.order, 0.45),
            (&na.class, &nb.class, 0.60),
            (&na.phylum, &nb.phylum, 0.78),
            (&na.kingdom, &nb.kingdom, 0.90),
        ];
        for (va, vb, dist) in pairs {
            if let (Some(sa), Some(sb)) = (va, vb) {
                if sa.eq_ignore_ascii_case(sb) {
                    return dist;
                }
            }
        }
        1.0
    }

    /// Rolls a taxon ID up to a coarser rank (e.g. `TaxonRank::Genus` or `TaxonRank::Family`)
    /// to evaluate structural sensitivity under unresolved taxonomy.
    pub fn lump_to_rank(&self, taxon_id: &TaxonId, target_rank: TaxonRank) -> String {
        let Some(node) = self.snapshot.nodes.get(taxon_id) else {
            return taxon_id.as_str().to_string();
        };
        match target_rank {
            TaxonRank::Kingdom => node.kingdom.clone().unwrap_or_else(|| node.accepted_name.clone()),
            TaxonRank::Phylum => node.phylum.clone().unwrap_or_else(|| node.accepted_name.clone()),
            TaxonRank::Class => node.class.clone().unwrap_or_else(|| node.accepted_name.clone()),
            TaxonRank::Order => node.order.clone().unwrap_or_else(|| node.accepted_name.clone()),
            TaxonRank::Family => node.family.clone().unwrap_or_else(|| node.accepted_name.clone()),
            TaxonRank::Genus => node.genus.clone().unwrap_or_else(|| node.accepted_name.clone()),
            TaxonRank::Species | TaxonRank::Subspecies | TaxonRank::Unranked => node.accepted_name.clone(),
        }
    }
}
