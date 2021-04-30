use std::collections::HashMap;
use tl_taxonomy::{
    build_curated_backbone, build_taxon_tree, is_citation_or_url_noise, normalize_scientific_name,
    ResolverConfig, TaxonResolver, TaxonSnapshot,
};
use tl_types::{AmbiguityFlag, TaxonId, TaxonRank};

#[test]
fn citation_noise_is_rejected_and_names_normalize() {
    assert!(is_citation_or_url_noise(
        "https://academic.oup.com/ilarjournal/article/58/3/401/4959778"
    ));
    assert!(is_citation_or_url_noise(
        "Milholland, M., Castro-Arellano, I., Arellano, E., 2017"
    ));
    let (norm, rank) = normalize_scientific_name("Vulpes vulpes (Linnaeus, 1758)").unwrap();
    assert_eq!(norm, "Vulpes vulpes");
    assert_eq!(rank, TaxonRank::Species);

    let (norm2, rank2) = normalize_scientific_name("Salix cf. exigua").unwrap();
    assert_eq!(norm2, "Salix exigua");
    assert_eq!(rank2, TaxonRank::Species);
}

#[test]
fn resolves_synonyms_homonyms_and_temporal_validity() {
    let snap = build_curated_backbone("2026.12", "2026-12-23T00:00:00Z");
    let resolver = TaxonResolver::new(snap, ResolverConfig::default());

    // Historical synonym within validity window (1985)
    let out = resolver.resolve("Felis concolor", Some(1985), None);
    assert_eq!(out.resolved_taxon_id.as_ref().unwrap().as_str(), "TL:Puma_concolor");
    assert_eq!(out.accepted_name.as_deref(), Some("Puma concolor"));
    assert!(out.flags.contains(&AmbiguityFlag::SynonymMapped));

    // Homonym disambiguated by kingdom hint
    let plant = resolver.resolve("Morus", None, Some("Plantae"));
    assert_eq!(plant.resolved_taxon_id.as_ref().unwrap().as_str(), "TL:Morus_alba");
    assert!(plant.flags.contains(&AmbiguityFlag::HomonymConflict));
    assert_eq!(plant.candidate_ids.len(), 2);

    let bird = resolver.resolve("Morus", None, Some("Animalia"));
    assert_eq!(bird.resolved_taxon_id.as_ref().unwrap().as_str(), "TL:Morus_bassanus");
}

#[test]
fn snapshot_atomic_save_and_verified_load_roundtrip() {
    let mut snap = build_curated_backbone("2026.12", "2026-12-23T00:00:00Z");
    let tmp_dir = std::env::temp_dir().join("tl_taxonomy_test");
    let path = tmp_dir.join("snapshot.json");
    snap.save_atomic(&path).unwrap();

    let loaded = TaxonSnapshot::load_verified(&path).unwrap();
    assert_eq!(loaded.nodes.len(), snap.nodes.len());

    let mut counts = HashMap::new();
    counts.insert(TaxonId("TL:Canis_lupus".into()), 14);
    let tree = build_taxon_tree(&loaded, &counts);
    assert!(!tree.is_empty());

    let _ = std::fs::remove_dir_all(&tmp_dir);
}
