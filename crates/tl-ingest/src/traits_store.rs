use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use tl_taxonomy::TaxonSnapshot;
use tl_types::geo::Biome;
use tl_types::traits::{FunctionalTraits, MetabolicGroup, TrophicGuild};
use tl_types::units::{MassGrams, MassUnit};
use tl_types::TaxonId;

/// Catalog of measured and lineage-imputed functional traits indexed by canonical TaxonId.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct TraitCatalog {
    pub schema_version: String,
    pub traits: BTreeMap<TaxonId, FunctionalTraits>,
}

impl TraitCatalog {
    /// Looks up measured traits or imputes conservative allometric priors from taxonomic lineage.
    pub fn get_or_impute(&self, taxon_id: &TaxonId, snapshot: &TaxonSnapshot) -> FunctionalTraits {
        if let Some(t) = self.traits.get(taxon_id) {
            return t.clone();
        }
        let node = snapshot.nodes.get(taxon_id);
        let kingdom = node
            .and_then(|n| n.kingdom.as_deref())
            .unwrap_or("")
            .to_ascii_lowercase();
        let class = node
            .and_then(|n| n.class.as_deref())
            .unwrap_or("")
            .to_ascii_lowercase();

        let (mass_g, guild, metabolic) = if kingdom.contains("plant") || kingdom.contains("chromista") {
            (120.0, TrophicGuild::PrimaryProducer, MetabolicGroup::PrimaryProducer)
        } else if kingdom.contains("fungi") {
            (5.0, TrophicGuild::Decomposer, MetabolicGroup::Microbe)
        } else if class.contains("mammalia") {
            (2500.0, TrophicGuild::Omnivore, MetabolicGroup::Endotherm)
        } else if class.contains("aves") {
            (280.0, TrophicGuild::Omnivore, MetabolicGroup::Endotherm)
        } else if class.contains("actinopterygii") || class.contains("chondrichthyes") {
            (420.0, TrophicGuild::Carnivore, MetabolicGroup::EctothermVertebrate)
        } else if class.contains("insecta") || class.contains("arachnida") {
            (0.25, TrophicGuild::Herbivore, MetabolicGroup::Invertebrate)
        } else {
            (12.0, TrophicGuild::Omnivore, MetabolicGroup::Invertebrate)
        };

        FunctionalTraits {
            taxon_id: taxon_id.clone(),
            body_mass: MassGrams::from_unit(mass_g, MassUnit::Gram).unwrap(),
            body_mass_log10_sd: 0.65,
            guild,
            metabolic_group: metabolic,
            primary_biome: Biome::Unknown,
            dispersal_km: if metabolic == MetabolicGroup::Endotherm { 25.0 } else { 3.0 },
            optimal_prey_mass_ratio_log10: 1.6,
            trait_source: "lineage-allometric-imputation".to_string(),
            imputed: true,
        }
    }
}

struct SeedTrait<'a> {
    id: &'a str,
    mass_g: f64,
    sd_log10: f64,
    guild: TrophicGuild,
    metabolic: MetabolicGroup,
    biome: Biome,
    dispersal_km: f64,
    opt_ratio_log10: f64,
}

/// Builds measured trait profiles (PanTHERIA / FishBase / EltonTraits inspired allometry)
/// for all curated multi-biome taxa.
pub fn build_default_trait_catalog() -> TraitCatalog {
    let entries = vec![
        SeedTrait { id: "TL:Canis_lupus", mass_g: 38_000.0, sd_log10: 0.12, guild: TrophicGuild::Carnivore, metabolic: MetabolicGroup::Endotherm, biome: Biome::TerrestrialForest, dispersal_km: 85.0, opt_ratio_log10: 0.35 },
        SeedTrait { id: "TL:Puma_concolor", mass_g: 56_000.0, sd_log10: 0.14, guild: TrophicGuild::Carnivore, metabolic: MetabolicGroup::Endotherm, biome: Biome::TerrestrialForest, dispersal_km: 75.0, opt_ratio_log10: 0.45 },
        SeedTrait { id: "TL:Ursus_arctos_horribilis", mass_g: 210_000.0, sd_log10: 0.18, guild: TrophicGuild::Omnivore, metabolic: MetabolicGroup::Endotherm, biome: Biome::TerrestrialForest, dispersal_km: 90.0, opt_ratio_log10: 1.2 },
        SeedTrait { id: "TL:Vulpes_vulpes", mass_g: 6_200.0, sd_log10: 0.11, guild: TrophicGuild::Omnivore, metabolic: MetabolicGroup::Endotherm, biome: Biome::TerrestrialForest, dispersal_km: 30.0, opt_ratio_log10: 1.1 },
        SeedTrait { id: "TL:Vulpes_lagopus", mass_g: 3_600.0, sd_log10: 0.12, guild: TrophicGuild::Carnivore, metabolic: MetabolicGroup::Endotherm, biome: Biome::TerrestrialTundra, dispersal_km: 45.0, opt_ratio_log10: 1.3 },
        SeedTrait { id: "TL:Cervus_canadensis", mass_g: 240_000.0, sd_log10: 0.10, guild: TrophicGuild::Herbivore, metabolic: MetabolicGroup::Endotherm, biome: Biome::TerrestrialForest, dispersal_km: 35.0, opt_ratio_log10: 2.0 },
        SeedTrait { id: "TL:Odocoileus_hemionus", mass_g: 75_000.0, sd_log10: 0.10, guild: TrophicGuild::Herbivore, metabolic: MetabolicGroup::Endotherm, biome: Biome::TerrestrialForest, dispersal_km: 25.0, opt_ratio_log10: 1.8 },
        SeedTrait { id: "TL:Castor_canadensis", mass_g: 20_000.0, sd_log10: 0.12, guild: TrophicGuild::Herbivore, metabolic: MetabolicGroup::Endotherm, biome: Biome::FreshwaterRiver, dispersal_km: 12.0, opt_ratio_log10: 1.5 },
        SeedTrait { id: "TL:Lepus_americanus", mass_g: 1_500.0, sd_log10: 0.09, guild: TrophicGuild::Herbivore, metabolic: MetabolicGroup::Endotherm, biome: Biome::TerrestrialForest, dispersal_km: 6.0, opt_ratio_log10: 1.4 },
        SeedTrait { id: "TL:Lynx_canadensis", mass_g: 10_500.0, sd_log10: 0.10, guild: TrophicGuild::Carnivore, metabolic: MetabolicGroup::Endotherm, biome: Biome::TerrestrialForest, dispersal_km: 40.0, opt_ratio_log10: 0.85 },
        SeedTrait { id: "TL:Populus_tremuloides", mass_g: 150_000.0, sd_log10: 0.35, guild: TrophicGuild::PrimaryProducer, metabolic: MetabolicGroup::PrimaryProducer, biome: Biome::TerrestrialForest, dispersal_km: 0.5, opt_ratio_log10: 0.0 },
        SeedTrait { id: "TL:Salix_exigua", mass_g: 40_000.0, sd_log10: 0.30, guild: TrophicGuild::PrimaryProducer, metabolic: MetabolicGroup::PrimaryProducer, biome: Biome::FreshwaterRiver, dispersal_km: 0.5, opt_ratio_log10: 0.0 },
        SeedTrait { id: "TL:Strix_occidentalis", mass_g: 620.0, sd_log10: 0.08, guild: TrophicGuild::Carnivore, metabolic: MetabolicGroup::Endotherm, biome: Biome::TerrestrialForest, dispersal_km: 22.0, opt_ratio_log10: 0.75 },
        SeedTrait { id: "TL:Glaucomys_sabrinus", mass_g: 145.0, sd_log10: 0.08, guild: TrophicGuild::Herbivore, metabolic: MetabolicGroup::Endotherm, biome: Biome::TerrestrialForest, dispersal_km: 2.5, opt_ratio_log10: 1.2 },
        SeedTrait { id: "TL:Amanita_muscaria", mass_g: 45.0, sd_log10: 0.25, guild: TrophicGuild::Decomposer, metabolic: MetabolicGroup::Microbe, biome: Biome::TerrestrialForest, dispersal_km: 0.2, opt_ratio_log10: 0.0 },
        SeedTrait { id: "TL:Lumbricus_terrestris", mass_g: 4.5, sd_log10: 0.15, guild: TrophicGuild::Detritivore, metabolic: MetabolicGroup::Invertebrate, biome: Biome::TerrestrialForest, dispersal_km: 0.1, opt_ratio_log10: 0.5 },
        // Freshwater
        SeedTrait { id: "TL:Oncorhynchus_mykiss", mass_g: 1_200.0, sd_log10: 0.20, guild: TrophicGuild::Carnivore, metabolic: MetabolicGroup::EctothermVertebrate, biome: Biome::FreshwaterRiver, dispersal_km: 18.0, opt_ratio_log10: 2.1 },
        SeedTrait { id: "TL:Salvelinus_namaycush", mass_g: 3_400.0, sd_log10: 0.22, guild: TrophicGuild::Carnivore, metabolic: MetabolicGroup::EctothermVertebrate, biome: Biome::FreshwaterLake, dispersal_km: 25.0, opt_ratio_log10: 1.6 },
        SeedTrait { id: "TL:Alosa_pseudoharengus", mass_g: 110.0, sd_log10: 0.15, guild: TrophicGuild::Omnivore, metabolic: MetabolicGroup::EctothermVertebrate, biome: Biome::FreshwaterLake, dispersal_km: 20.0, opt_ratio_log10: 2.8 },
        SeedTrait { id: "TL:Daphnia_pulex", mass_g: 0.0004, sd_log10: 0.18, guild: TrophicGuild::Herbivore, metabolic: MetabolicGroup::Invertebrate, biome: Biome::FreshwaterLake, dispersal_km: 0.2, opt_ratio_log10: 2.0 },
        SeedTrait { id: "TL:Chlorella_vulgaris", mass_g: 0.000001, sd_log10: 0.25, guild: TrophicGuild::PrimaryProducer, metabolic: MetabolicGroup::PrimaryProducer, biome: Biome::FreshwaterLake, dispersal_km: 0.1, opt_ratio_log10: 0.0 },
        SeedTrait { id: "TL:Baetis_rhodani", mass_g: 0.015, sd_log10: 0.15, guild: TrophicGuild::Herbivore, metabolic: MetabolicGroup::Invertebrate, biome: Biome::FreshwaterRiver, dispersal_km: 1.5, opt_ratio_log10: 2.2 },
        // Marine
        SeedTrait { id: "TL:Enhydra_lutris", mass_g: 28_000.0, sd_log10: 0.11, guild: TrophicGuild::Carnivore, metabolic: MetabolicGroup::Endotherm, biome: Biome::MarineBenthic, dispersal_km: 30.0, opt_ratio_log10: 2.0 },
        SeedTrait { id: "TL:Strongylocentrotus_purpuratus", mass_g: 180.0, sd_log10: 0.16, guild: TrophicGuild::Herbivore, metabolic: MetabolicGroup::Invertebrate, biome: Biome::MarineBenthic, dispersal_km: 2.0, opt_ratio_log10: 1.5 },
        SeedTrait { id: "TL:Macrocystis_pyrifera", mass_g: 12_000.0, sd_log10: 0.30, guild: TrophicGuild::PrimaryProducer, metabolic: MetabolicGroup::PrimaryProducer, biome: Biome::MarineBenthic, dispersal_km: 0.5, opt_ratio_log10: 0.0 },
        SeedTrait { id: "TL:Morone_saxatilis", mass_g: 4_800.0, sd_log10: 0.18, guild: TrophicGuild::Carnivore, metabolic: MetabolicGroup::EctothermVertebrate, biome: Biome::CoastalEstuary, dispersal_km: 50.0, opt_ratio_log10: 1.5 },
        SeedTrait { id: "TL:Brevoortia_tyrannus", mass_g: 220.0, sd_log10: 0.14, guild: TrophicGuild::Herbivore, metabolic: MetabolicGroup::EctothermVertebrate, biome: Biome::CoastalEstuary, dispersal_km: 40.0, opt_ratio_log10: 2.5 },
        SeedTrait { id: "TL:Crassostrea_virginica", mass_g: 75.0, sd_log10: 0.18, guild: TrophicGuild::Herbivore, metabolic: MetabolicGroup::Invertebrate, biome: Biome::CoastalEstuary, dispersal_km: 0.4, opt_ratio_log10: 3.0 },
        SeedTrait { id: "TL:Gadus_morhua", mass_g: 6_500.0, sd_log10: 0.20, guild: TrophicGuild::Carnivore, metabolic: MetabolicGroup::EctothermVertebrate, biome: Biome::MarinePelagic, dispersal_km: 80.0, opt_ratio_log10: 2.2 },
        SeedTrait { id: "TL:Calanus_finmarchicus", mass_g: 0.0012, sd_log10: 0.16, guild: TrophicGuild::Herbivore, metabolic: MetabolicGroup::Invertebrate, biome: Biome::MarinePelagic, dispersal_km: 1.0, opt_ratio_log10: 2.5 },
        SeedTrait { id: "TL:Morus_alba", mass_g: 80_000.0, sd_log10: 0.30, guild: TrophicGuild::PrimaryProducer, metabolic: MetabolicGroup::PrimaryProducer, biome: Biome::TerrestrialForest, dispersal_km: 0.3, opt_ratio_log10: 0.0 },
        SeedTrait { id: "TL:Morus_bassanus", mass_g: 3_000.0, sd_log10: 0.09, guild: TrophicGuild::Carnivore, metabolic: MetabolicGroup::Endotherm, biome: Biome::MarinePelagic, dispersal_km: 120.0, opt_ratio_log10: 1.4 },
    ];

    let mut map = BTreeMap::new();
    for e in entries {
        let tid = TaxonId(e.id.to_string());
        map.insert(
            tid.clone(),
            FunctionalTraits {
                taxon_id: tid,
                body_mass: MassGrams::from_unit(e.mass_g, MassUnit::Gram).unwrap(),
                body_mass_log10_sd: e.sd_log10,
                guild: e.guild,
                metabolic_group: e.metabolic,
                primary_biome: e.biome,
                dispersal_km: e.dispersal_km,
                optimal_prey_mass_ratio_log10: e.opt_ratio_log10,
                trait_source: "curated-allometric-traits-v1".to_string(),
                imputed: false,
            },
        );
    }

    TraitCatalog {
        schema_version: "trophic-traits/v1".to_string(),
        traits: map,
    }
}
