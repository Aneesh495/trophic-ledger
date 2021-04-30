use crate::snapshot::TaxonSnapshot;
use std::collections::BTreeSet;
use tl_types::{TaxonId, TaxonNameRecord, TaxonNode, TaxonRank, TaxonStatus};

/// Default IUCN-threatened / CITES-protected taxa whose exact spatial coordinates
/// must always be generalized before storage or atlas export.
pub fn default_sensitive_taxa() -> BTreeSet<TaxonId> {
    [
        "TL:Ursus_arctos_horribilis",
        "TL:Canis_lupus",
        "TL:Puma_concolor",
        "TL:Lynx_canadensis",
        "TL:Gulo_gulo",
        "TL:Strix_occidentalis",
        "TL:Panthera_pardus",
        "TL:Acinonyx_jubatus",
        "TL:Enhydra_lutris",
        "TL:Phocoena_sinus",
        "TL:Acipenser_oxyrinchus",
        "TL:Dermochelys_coriacea",
        "TL:Balaenoptera_musculus",
        "TL:Falco_peregrinus",
    ]
    .into_iter()
    .map(|s| TaxonId(s.to_string()))
    .collect()
}

struct SeedTaxon<'a> {
    id: &'a str,
    name: &'a str,
    vernacular: &'a str,
    rank: TaxonRank,
    kingdom: &'a str,
    phylum: &'a str,
    class: &'a str,
    order: &'a str,
    family: &'a str,
    genus: &'a str,
    authority: &'a str,
    year: i32,
}

fn make_node(s: SeedTaxon<'_>, version: &str) -> TaxonNode {
    TaxonNode {
        taxon_id: TaxonId(s.id.to_string()),
        accepted_name: s.name.to_string(),
        rank: s.rank,
        status: TaxonStatus::Accepted,
        authority: s.authority.to_string(),
        authority_year: Some(s.year),
        kingdom: Some(s.kingdom.to_string()),
        phylum: Some(s.phylum.to_string()),
        class: Some(s.class.to_string()),
        order: Some(s.order.to_string()),
        family: Some(s.family.to_string()),
        genus: Some(s.genus.to_string()),
        species: if s.rank == TaxonRank::Species || s.rank == TaxonRank::Subspecies {
            Some(s.name.to_string())
        } else {
            None
        },
        vernacular_name: Some(s.vernacular.to_string()),
        valid_from_year: Some(s.year),
        valid_to_year: None,
        authority_source: "curated-backbone-v1".to_string(),
        resolver_version: version.to_string(),
    }
}

/// Constructs a multi-biome versioned taxonomic snapshot with historical synonyms,
/// cross-kingdom homonym pairs, and sensitive-species flags.
pub fn build_curated_backbone(version: &str, created_utc: &str) -> TaxonSnapshot {
    let mut snap = TaxonSnapshot::new(version, created_utc);

    let seeds = vec![
        // Terrestrial North American Temperate Forest & Yellowstone
        SeedTaxon { id: "TL:Canis_lupus", name: "Canis lupus", vernacular: "Gray wolf", rank: TaxonRank::Species, kingdom: "Animalia", phylum: "Chordata", class: "Mammalia", order: "Carnivora", family: "Canidae", genus: "Canis", authority: "Linnaeus", year: 1758 },
        SeedTaxon { id: "TL:Puma_concolor", name: "Puma concolor", vernacular: "Cougar", rank: TaxonRank::Species, kingdom: "Animalia", phylum: "Chordata", class: "Mammalia", order: "Carnivora", family: "Felidae", genus: "Puma", authority: "Linnaeus", year: 1771 },
        SeedTaxon { id: "TL:Ursus_arctos_horribilis", name: "Ursus arctos horribilis", vernacular: "Grizzly bear", rank: TaxonRank::Subspecies, kingdom: "Animalia", phylum: "Chordata", class: "Mammalia", order: "Carnivora", family: "Ursidae", genus: "Ursus", authority: "Ord", year: 1815 },
        SeedTaxon { id: "TL:Vulpes_vulpes", name: "Vulpes vulpes", vernacular: "Red fox", rank: TaxonRank::Species, kingdom: "Animalia", phylum: "Chordata", class: "Mammalia", order: "Carnivora", family: "Canidae", genus: "Vulpes", authority: "Linnaeus", year: 1758 },
        SeedTaxon { id: "TL:Vulpes_lagopus", name: "Vulpes lagopus", vernacular: "Arctic fox", rank: TaxonRank::Species, kingdom: "Animalia", phylum: "Chordata", class: "Mammalia", order: "Carnivora", family: "Canidae", genus: "Vulpes", authority: "Linnaeus", year: 1758 },
        SeedTaxon { id: "TL:Cervus_canadensis", name: "Cervus canadensis", vernacular: "Elk", rank: TaxonRank::Species, kingdom: "Animalia", phylum: "Chordata", class: "Mammalia", order: "Artiodactyla", family: "Cervidae", genus: "Cervus", authority: "Erxleben", year: 1777 },
        SeedTaxon { id: "TL:Odocoileus_hemionus", name: "Odocoileus hemionus", vernacular: "Mule deer", rank: TaxonRank::Species, kingdom: "Animalia", phylum: "Chordata", class: "Mammalia", order: "Artiodactyla", family: "Cervidae", genus: "Odocoileus", authority: "Rafinesque", year: 1817 },
        SeedTaxon { id: "TL:Castor_canadensis", name: "Castor canadensis", vernacular: "American beaver", rank: TaxonRank::Species, kingdom: "Animalia", phylum: "Chordata", class: "Mammalia", order: "Rodentia", family: "Castoridae", genus: "Castor", authority: "Kuhl", year: 1820 },
        SeedTaxon { id: "TL:Lepus_americanus", name: "Lepus americanus", vernacular: "Snowshoe hare", rank: TaxonRank::Species, kingdom: "Animalia", phylum: "Chordata", class: "Mammalia", order: "Lagomorpha", family: "Leporidae", genus: "Lepus", authority: "Erxleben", year: 1777 },
        SeedTaxon { id: "TL:Lynx_canadensis", name: "Lynx canadensis", vernacular: "Canada lynx", rank: TaxonRank::Species, kingdom: "Animalia", phylum: "Chordata", class: "Mammalia", order: "Carnivora", family: "Felidae", genus: "Lynx", authority: "Kerr", year: 1792 },
        SeedTaxon { id: "TL:Populus_tremuloides", name: "Populus tremuloides", vernacular: "Quaking aspen", rank: TaxonRank::Species, kingdom: "Plantae", phylum: "Tracheophyta", class: "Magnoliopsida", order: "Malpighiales", family: "Salicaceae", genus: "Populus", authority: "Michx.", year: 1803 },
        SeedTaxon { id: "TL:Salix_exigua", name: "Salix exigua", vernacular: "Coyote willow", rank: TaxonRank::Species, kingdom: "Plantae", phylum: "Tracheophyta", class: "Magnoliopsida", order: "Malpighiales", family: "Salicaceae", genus: "Salix", authority: "Nutt.", year: 1842 },
        SeedTaxon { id: "TL:Strix_occidentalis", name: "Strix occidentalis", vernacular: "Spotted owl", rank: TaxonRank::Species, kingdom: "Animalia", phylum: "Chordata", class: "Aves", order: "Strigiformes", family: "Strigidae", genus: "Strix", authority: "Xantus", year: 1860 },
        SeedTaxon { id: "TL:Glaucomys_sabrinus", name: "Glaucomys sabrinus", vernacular: "Northern flying squirrel", rank: TaxonRank::Species, kingdom: "Animalia", phylum: "Chordata", class: "Mammalia", order: "Rodentia", family: "Sciuridae", genus: "Glaucomys", authority: "Shaw", year: 1801 },
        SeedTaxon { id: "TL:Amanita_muscaria", name: "Amanita muscaria", vernacular: "Fly agaric", rank: TaxonRank::Species, kingdom: "Fungi", phylum: "Basidiomycota", class: "Agaricomycetes", order: "Agaricales", family: "Amanitaceae", genus: "Amanita", authority: "Lam.", year: 1783 },
        SeedTaxon { id: "TL:Lumbricus_terrestris", name: "Lumbricus terrestris", vernacular: "Common earthworm", rank: TaxonRank::Species, kingdom: "Animalia", phylum: "Annelida", class: "Clitellata", order: "Crassiclitellata", family: "Lumbricidae", genus: "Lumbricus", authority: "Linnaeus", year: 1758 },
        // Freshwater River / Lake
        SeedTaxon { id: "TL:Oncorhynchus_mykiss", name: "Oncorhynchus mykiss", vernacular: "Rainbow trout", rank: TaxonRank::Species, kingdom: "Animalia", phylum: "Chordata", class: "Actinopterygii", order: "Salmoniformes", family: "Salmonidae", genus: "Oncorhynchus", authority: "Walbaum", year: 1792 },
        SeedTaxon { id: "TL:Salvelinus_namaycush", name: "Salvelinus namaycush", vernacular: "Lake trout", rank: TaxonRank::Species, kingdom: "Animalia", phylum: "Chordata", class: "Actinopterygii", order: "Salmoniformes", family: "Salmonidae", genus: "Salvelinus", authority: "Walbaum", year: 1792 },
        SeedTaxon { id: "TL:Alosa_pseudoharengus", name: "Alosa pseudoharengus", vernacular: "Alewife", rank: TaxonRank::Species, kingdom: "Animalia", phylum: "Chordata", class: "Actinopterygii", order: "Clupeiformes", family: "Alosidae", genus: "Alosa", authority: "Wilson", year: 1811 },
        SeedTaxon { id: "TL:Daphnia_pulex", name: "Daphnia pulex", vernacular: "Water flea", rank: TaxonRank::Species, kingdom: "Animalia", phylum: "Arthropoda", class: "Branchiopoda", order: "Diplostraca", family: "Daphniidae", genus: "Daphnia", authority: "Leydig", year: 1860 },
        SeedTaxon { id: "TL:Chlorella_vulgaris", name: "Chlorella vulgaris", vernacular: "Green microalga", rank: TaxonRank::Species, kingdom: "Plantae", phylum: "Chlorophyta", class: "Trebouxiophyceae", order: "Chlorellales", family: "Chlorellaceae", genus: "Chlorella", authority: "Beijerinck", year: 1890 },
        SeedTaxon { id: "TL:Baetis_rhodani", name: "Baetis rhodani", vernacular: "Large dark olive mayfly", rank: TaxonRank::Species, kingdom: "Animalia", phylum: "Arthropoda", class: "Insecta", order: "Ephemeroptera", family: "Baetidae", genus: "Baetis", authority: "Pictet", year: 1843 },
        // Marine Kelp / Pelagic / Estuary
        SeedTaxon { id: "TL:Enhydra_lutris", name: "Enhydra lutris", vernacular: "Sea otter", rank: TaxonRank::Species, kingdom: "Animalia", phylum: "Chordata", class: "Mammalia", order: "Carnivora", family: "Mustelidae", genus: "Enhydra", authority: "Linnaeus", year: 1758 },
        SeedTaxon { id: "TL:Strongylocentrotus_purpuratus", name: "Strongylocentrotus purpuratus", vernacular: "Purple sea urchin", rank: TaxonRank::Species, kingdom: "Animalia", phylum: "Echinodermata", class: "Echinoidea", order: "Camarodonta", family: "Strongylocentrotidae", genus: "Strongylocentrotus", authority: "Stimpson", year: 1857 },
        SeedTaxon { id: "TL:Macrocystis_pyrifera", name: "Macrocystis pyrifera", vernacular: "Giant kelp", rank: TaxonRank::Species, kingdom: "Chromista", phylum: "Ochrophyta", class: "Phaeophyceae", order: "Laminariales", family: "Laminariaceae", genus: "Macrocystis", authority: "C.Agardh", year: 1820 },
        SeedTaxon { id: "TL:Morone_saxatilis", name: "Morone saxatilis", vernacular: "Striped bass", rank: TaxonRank::Species, kingdom: "Animalia", phylum: "Chordata", class: "Actinopterygii", order: "Perciformes", family: "Moronidae", genus: "Morone", authority: "Walbaum", year: 1792 },
        SeedTaxon { id: "TL:Brevoortia_tyrannus", name: "Brevoortia tyrannus", vernacular: "Atlantic menhaden", rank: TaxonRank::Species, kingdom: "Animalia", phylum: "Chordata", class: "Actinopterygii", order: "Clupeiformes", family: "Dorosomatidae", genus: "Brevoortia", authority: "Latrobe", year: 1802 },
        SeedTaxon { id: "TL:Crassostrea_virginica", name: "Crassostrea virginica", vernacular: "Eastern oyster", rank: TaxonRank::Species, kingdom: "Animalia", phylum: "Mollusca", class: "Bivalvia", order: "Ostreida", family: "Ostreidae", genus: "Crassostrea", authority: "Gmelin", year: 1791 },
        SeedTaxon { id: "TL:Gadus_morhua", name: "Gadus morhua", vernacular: "Atlantic cod", rank: TaxonRank::Species, kingdom: "Animalia", phylum: "Chordata", class: "Actinopterygii", order: "Gadiformes", family: "Gadidae", genus: "Gadus", authority: "Linnaeus", year: 1758 },
        SeedTaxon { id: "TL:Calanus_finmarchicus", name: "Calanus finmarchicus", vernacular: "Marine copepod", rank: TaxonRank::Species, kingdom: "Animalia", phylum: "Arthropoda", class: "Copepoda", order: "Calanoida", family: "Calanidae", genus: "Calanus", authority: "Gunnerus", year: 1770 },
        // Homonym demonstration pair (Morus alba plant vs Morus bassanus seabird genus Morus)
        SeedTaxon { id: "TL:Morus_alba", name: "Morus alba", vernacular: "White mulberry", rank: TaxonRank::Species, kingdom: "Plantae", phylum: "Tracheophyta", class: "Magnoliopsida", order: "Rosales", family: "Moraceae", genus: "Morus", authority: "Linnaeus", year: 1753 },
        SeedTaxon { id: "TL:Morus_bassanus", name: "Morus bassanus", vernacular: "Northern gannet", rank: TaxonRank::Species, kingdom: "Animalia", phylum: "Chordata", class: "Aves", order: "Suliformes", family: "Sulidae", genus: "Morus", authority: "Vieillot", year: 1816 },
    ];

    for seed in seeds {
        snap.insert_node(make_node(seed, version));
    }

    // Historical & taxonomic synonyms preserving temporal validity intervals
    let aliases = vec![
        ("Felis concolor", "TL:Puma_concolor", TaxonStatus::Synonym, Some(1771), Some(1993), "Linnaeus 1771"),
        ("Salmo gairdneri", "TL:Oncorhynchus_mykiss", TaxonStatus::Synonym, Some(1836), Some(1989), "Richardson 1836"),
        ("Alopex lagopus", "TL:Vulpes_lagopus", TaxonStatus::Synonym, Some(1758), Some(2005), "Kaup 1829"),
        ("Cervus elaphus nelsoni", "TL:Cervus_canadensis", TaxonStatus::Historical, Some(1902), Some(2004), "Bailey 1935"),
        ("Sula bassana", "TL:Morus_bassanus", TaxonStatus::Synonym, Some(1758), Some(1995), "Linnaeus 1758"),
        // Genus homonym collision ("Morus" exists in Plantae and Animalia)
        ("Morus", "TL:Morus_alba", TaxonStatus::Homonym, Some(1753), None, "Linnaeus 1753"),
        ("Morus", "TL:Morus_bassanus", TaxonStatus::Homonym, Some(1816), None, "Vieillot 1816"),
    ];

    for (raw, tid, status, from_y, to_y, auth) in aliases {
        let _ = snap.insert_name_alias(TaxonNameRecord {
            raw_name: raw.to_string(),
            normalized_name: raw.to_ascii_lowercase(),
            target_taxon_id: TaxonId(tid.to_string()),
            status,
            rank: if raw.contains(' ') {
                TaxonRank::Species
            } else {
                TaxonRank::Genus
            },
            valid_from_year: from_y,
            valid_to_year: to_y,
            authority: auth.to_string(),
            confidence: 0.94,
        });
    }

    for tid in default_sensitive_taxa() {
        snap.mark_sensitive(tid);
    }

    snap
}
