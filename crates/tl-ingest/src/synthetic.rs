use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use std::collections::BTreeMap;
use tl_taxonomy::{build_curated_backbone, TaxonResolver};
use tl_types::geo::{Biome, GeneralizedLocation, SensitivityTier, SpatialCoordinate};
use tl_types::provenance::{EvidenceChannel, FeedingMethod};
use tl_types::units::TimestampUtc;
use tl_types::{
    sha256_bytes, InteractionKind, InteractionRecord, LicenseKind, SourceMetadata, SurveyContext,
    SurveyMethod, SurveyObservation, TaxonId,
};

/// Parameters controlling deterministic multi-biome synthetic survey generation.
#[derive(Debug, Clone)]
pub struct SyntheticCorpusSpec {
    pub seed: u64,
    pub surveys_per_biome: usize,
    pub observations_per_survey: usize,
}

impl Default for SyntheticCorpusSpec {
    fn default() -> Self {
        Self {
            seed: 20261223,
            surveys_per_biome: 12,
            observations_per_survey: 18,
        }
    }
}

struct EdgeTemplate {
    pred: &'static str,
    prey: &'static str,
    kind: InteractionKind,
    channel: EvidenceChannel,
    method: Option<FeedingMethod>,
    biome: Biome,
    lat: f64,
    lon: f64,
    year: i32,
    weight_reps: usize,
    citation: &'static str,
}

/// Generates a deterministic, multi-biome synthetic corpus covering terrestrial,
/// freshwater, and marine ecosystems with conflicting literature vs direct feeding,
/// sensitive-species spatial aggregation, and survey sampling effort gradients.
pub fn build_multi_biome_synthetic_corpus(
    spec: &SyntheticCorpusSpec,
) -> (
    TaxonResolver,
    Vec<InteractionRecord>,
    Vec<SurveyObservation>,
    BTreeMap<String, SourceMetadata>,
) {
    let snap = build_curated_backbone("2026.12-synth", "2026-12-23T00:00:00Z");
    let resolver = TaxonResolver::new(snap, Default::default());
    let mut rng = ChaCha8Rng::seed_from_u64(spec.seed);

    let templates = vec![
        // Terrestrial Yellowstone / Boreal Forest
        EdgeTemplate { pred: "TL:Canis_lupus", prey: "TL:Cervus_canadensis", kind: InteractionKind::PreysOn, channel: EvidenceChannel::DirectFeeding, method: Some(FeedingMethod::DirectObservation), biome: Biome::TerrestrialForest, lat: 44.62, lon: -110.50, year: 2019, weight_reps: 8, citation: "Synthetic Yellowstone Wolf Project 2019" },
        EdgeTemplate { pred: "TL:Canis_lupus", prey: "TL:Odocoileus_hemionus", kind: InteractionKind::PreysOn, channel: EvidenceChannel::DirectFeeding, method: Some(FeedingMethod::ScatOrPellet), biome: Biome::TerrestrialForest, lat: 44.58, lon: -110.42, year: 2021, weight_reps: 5, citation: "Synthetic Northern Range Scat Survey 2021" },
        EdgeTemplate { pred: "TL:Puma_concolor", prey: "TL:Odocoileus_hemionus", kind: InteractionKind::PreysOn, channel: EvidenceChannel::DirectFeeding, method: Some(FeedingMethod::DirectObservation), biome: Biome::TerrestrialForest, lat: 44.71, lon: -110.65, year: 2018, weight_reps: 6, citation: "Synthetic Cougar Kill-Site Ledger 2018" },
        EdgeTemplate { pred: "TL:Ursus_arctos_horribilis", prey: "TL:Cervus_canadensis", kind: InteractionKind::PreysOn, channel: EvidenceChannel::DirectFeeding, method: Some(FeedingMethod::DirectObservation), biome: Biome::TerrestrialForest, lat: 44.45, lon: -110.30, year: 2020, weight_reps: 4, citation: "Synthetic Grizzly Neonatal Survey 2020" },
        EdgeTemplate { pred: "TL:Lynx_canadensis", prey: "TL:Lepus_americanus", kind: InteractionKind::PreysOn, channel: EvidenceChannel::DirectFeeding, method: Some(FeedingMethod::ScatOrPellet), biome: Biome::TerrestrialForest, lat: 60.85, lon: -135.20, year: 2017, weight_reps: 7, citation: "Synthetic Kluane Hare-Lynx Cycle 2017" },
        EdgeTemplate { pred: "TL:Strix_occidentalis", prey: "TL:Glaucomys_sabrinus", kind: InteractionKind::PreysOn, channel: EvidenceChannel::DirectFeeding, method: Some(FeedingMethod::ScatOrPellet), biome: Biome::TerrestrialForest, lat: 44.20, lon: -122.15, year: 2016, weight_reps: 5, citation: "Synthetic Cascade Owl Pellet Assay 2016" },
        EdgeTemplate { pred: "TL:Cervus_canadensis", prey: "TL:Populus_tremuloides", kind: InteractionKind::Eats, channel: EvidenceChannel::DirectFeeding, method: Some(FeedingMethod::DirectObservation), biome: Biome::TerrestrialForest, lat: 44.65, lon: -110.48, year: 2015, weight_reps: 7, citation: "Synthetic Aspen Browse Transect 2015" },
        EdgeTemplate { pred: "TL:Cervus_canadensis", prey: "TL:Salix_exigua", kind: InteractionKind::Eats, channel: EvidenceChannel::DirectFeeding, method: Some(FeedingMethod::DirectObservation), biome: Biome::TerrestrialForest, lat: 44.60, lon: -110.52, year: 2014, weight_reps: 6, citation: "Synthetic Riparian Willow Survey 2014" },
        EdgeTemplate { pred: "TL:Castor_canadensis", prey: "TL:Salix_exigua", kind: InteractionKind::Eats, channel: EvidenceChannel::DirectFeeding, method: Some(FeedingMethod::DirectObservation), biome: Biome::FreshwaterRiver, lat: 44.55, lon: -110.40, year: 2022, weight_reps: 5, citation: "Synthetic Beaver Forage Audit 2022" },
        EdgeTemplate { pred: "TL:Lepus_americanus", prey: "TL:Salix_exigua", kind: InteractionKind::Eats, channel: EvidenceChannel::DirectFeeding, method: Some(FeedingMethod::DirectObservation), biome: Biome::TerrestrialForest, lat: 60.82, lon: -135.18, year: 2018, weight_reps: 4, citation: "Synthetic Boreal Browse Survey 2018" },
        EdgeTemplate { pred: "TL:Amanita_muscaria", prey: "TL:Populus_tremuloides", kind: InteractionKind::Decomposes, channel: EvidenceChannel::DirectFeeding, method: Some(FeedingMethod::DnaMetabarcoding), biome: Biome::TerrestrialForest, lat: 44.61, lon: -110.45, year: 2021, weight_reps: 4, citation: "Synthetic Mycorrhizal Metabarcoding 2021" },
        EdgeTemplate { pred: "TL:Lumbricus_terrestris", prey: "TL:Populus_tremuloides", kind: InteractionKind::Decomposes, channel: EvidenceChannel::DirectFeeding, method: Some(FeedingMethod::StableIsotope), biome: Biome::TerrestrialForest, lat: 44.59, lon: -110.44, year: 2020, weight_reps: 4, citation: "Synthetic Detrital Isotope Assay 2020" },
        // Conflicting predator-prey edge for required portfolio demonstration:
        // Vulpes vulpes -> Odocoileus hemionus has old 1982 literature citation + high co-occurrence
        // + minor scavenging/neonatal feeding debate in 2021 gut-content studies.
        EdgeTemplate { pred: "TL:Vulpes_vulpes", prey: "TL:Lepus_americanus", kind: InteractionKind::PreysOn, channel: EvidenceChannel::DirectFeeding, method: Some(FeedingMethod::GutContent), biome: Biome::TerrestrialForest, lat: 44.63, lon: -110.55, year: 2019, weight_reps: 5, citation: "Synthetic Fox Diet Gut Study 2019" },
        EdgeTemplate { pred: "TL:Vulpes_vulpes", prey: "TL:Odocoileus_hemionus", kind: InteractionKind::CitesAssociation, channel: EvidenceChannel::LiteratureCitation, method: None, biome: Biome::TerrestrialForest, lat: 44.63, lon: -110.55, year: 1982, weight_reps: 4, citation: "Legacy Regional Monograph 1982 (unverified predation claim)" },
        EdgeTemplate { pred: "TL:Vulpes_vulpes", prey: "TL:Odocoileus_hemionus", kind: InteractionKind::CoOccursWith, channel: EvidenceChannel::CoOccurrence, method: None, biome: Biome::TerrestrialForest, lat: 44.64, lon: -110.54, year: 2022, weight_reps: 6, citation: "Synthetic Camera Trap Co-detection 2022" },
        EdgeTemplate { pred: "TL:Vulpes_vulpes", prey: "TL:Odocoileus_hemionus", kind: InteractionKind::PreysOn, channel: EvidenceChannel::DirectFeeding, method: Some(FeedingMethod::GutContent), biome: Biome::TerrestrialForest, lat: 44.64, lon: -110.54, year: 2023, weight_reps: 1, citation: "Synthetic Neonatal Scat DNA Trace 2023 (low support)" },
        // Citation-only assertions with zero direct feeding observations (must stay separate!)
        EdgeTemplate { pred: "TL:Vulpes_vulpes", prey: "TL:Castor_canadensis", kind: InteractionKind::CitesAssociation, channel: EvidenceChannel::LiteratureCitation, method: None, biome: Biome::TerrestrialForest, lat: 44.61, lon: -110.48, year: 1984, weight_reps: 3, citation: "Legacy Fur-Bearer Anecdote 1984 (unverified citation)" },
        EdgeTemplate { pred: "TL:Ursus_arctos_horribilis", prey: "TL:Puma_concolor", kind: InteractionKind::CitesAssociation, channel: EvidenceChannel::LiteratureCitation, method: None, biome: Biome::TerrestrialForest, lat: 44.52, lon: -110.38, year: 1988, weight_reps: 2, citation: "Secondary Carcass Kleptoparasitism Note 1988" },
        // Tundra
        EdgeTemplate { pred: "TL:Vulpes_lagopus", prey: "TL:Lepus_americanus", kind: InteractionKind::PreysOn, channel: EvidenceChannel::DirectFeeding, method: Some(FeedingMethod::StableIsotope), biome: Biome::TerrestrialTundra, lat: 68.62, lon: -149.60, year: 2019, weight_reps: 4, citation: "Synthetic Arctic Tundra Isotope 2019" },
        // Freshwater Lake & River
        EdgeTemplate { pred: "TL:Salvelinus_namaycush", prey: "TL:Alosa_pseudoharengus", kind: InteractionKind::PreysOn, channel: EvidenceChannel::DirectFeeding, method: Some(FeedingMethod::GutContent), biome: Biome::FreshwaterLake, lat: 44.75, lon: -86.25, year: 2018, weight_reps: 6, citation: "Synthetic Great Lakes Trawl Gut Survey 2018" },
        EdgeTemplate { pred: "TL:Oncorhynchus_mykiss", prey: "TL:Baetis_rhodani", kind: InteractionKind::PreysOn, channel: EvidenceChannel::DirectFeeding, method: Some(FeedingMethod::GutContent), biome: Biome::FreshwaterRiver, lat: 44.50, lon: -110.35, year: 2020, weight_reps: 6, citation: "Synthetic Trout Drift Gut Assay 2020" },
        EdgeTemplate { pred: "TL:Alosa_pseudoharengus", prey: "TL:Daphnia_pulex", kind: InteractionKind::PreysOn, channel: EvidenceChannel::DirectFeeding, method: Some(FeedingMethod::GutContent), biome: Biome::FreshwaterLake, lat: 44.72, lon: -86.20, year: 2019, weight_reps: 6, citation: "Synthetic Pelagic Planktivory 2019" },
        EdgeTemplate { pred: "TL:Daphnia_pulex", prey: "TL:Chlorella_vulgaris", kind: InteractionKind::Eats, channel: EvidenceChannel::DirectFeeding, method: Some(FeedingMethod::ControlledExperiment), biome: Biome::FreshwaterLake, lat: 44.72, lon: -86.20, year: 2021, weight_reps: 5, citation: "Synthetic Mesocosm Grazing 2021" },
        EdgeTemplate { pred: "TL:Baetis_rhodani", prey: "TL:Chlorella_vulgaris", kind: InteractionKind::Eats, channel: EvidenceChannel::DirectFeeding, method: Some(FeedingMethod::StableIsotope), biome: Biome::FreshwaterRiver, lat: 44.50, lon: -110.35, year: 2020, weight_reps: 4, citation: "Synthetic Stream Periphyton Isotope 2020" },
        // Marine Kelp, Estuary, Pelagic
        EdgeTemplate { pred: "TL:Enhydra_lutris", prey: "TL:Strongylocentrotus_purpuratus", kind: InteractionKind::PreysOn, channel: EvidenceChannel::DirectFeeding, method: Some(FeedingMethod::DirectObservation), biome: Biome::MarineBenthic, lat: 36.62, lon: -121.90, year: 2020, weight_reps: 7, citation: "Synthetic Monterey Kelp Foraging 2020" },
        EdgeTemplate { pred: "TL:Strongylocentrotus_purpuratus", prey: "TL:Macrocystis_pyrifera", kind: InteractionKind::Eats, channel: EvidenceChannel::DirectFeeding, method: Some(FeedingMethod::DirectObservation), biome: Biome::MarineBenthic, lat: 36.60, lon: -121.92, year: 2020, weight_reps: 6, citation: "Synthetic Urchin Grazing Transect 2020" },
        EdgeTemplate { pred: "TL:Morone_saxatilis", prey: "TL:Brevoortia_tyrannus", kind: InteractionKind::PreysOn, channel: EvidenceChannel::DirectFeeding, method: Some(FeedingMethod::GutContent), biome: Biome::CoastalEstuary, lat: 38.30, lon: -76.35, year: 2019, weight_reps: 6, citation: "Synthetic Chesapeake Bass Diet 2019" },
        EdgeTemplate { pred: "TL:Brevoortia_tyrannus", prey: "TL:Calanus_finmarchicus", kind: InteractionKind::PreysOn, channel: EvidenceChannel::DirectFeeding, method: Some(FeedingMethod::GutContent), biome: Biome::CoastalEstuary, lat: 38.32, lon: -76.32, year: 2019, weight_reps: 5, citation: "Synthetic Filter Feeding Survey 2019" },
        EdgeTemplate { pred: "TL:Crassostrea_virginica", prey: "TL:Chlorella_vulgaris", kind: InteractionKind::Eats, channel: EvidenceChannel::DirectFeeding, method: Some(FeedingMethod::ControlledExperiment), biome: Biome::CoastalEstuary, lat: 38.28, lon: -76.38, year: 2021, weight_reps: 5, citation: "Synthetic Oyster Filtration 2021" },
        EdgeTemplate { pred: "TL:Gadus_morhua", prey: "TL:Brevoortia_tyrannus", kind: InteractionKind::PreysOn, channel: EvidenceChannel::DirectFeeding, method: Some(FeedingMethod::GutContent), biome: Biome::MarinePelagic, lat: 43.20, lon: -66.50, year: 2018, weight_reps: 5, citation: "Synthetic North Atlantic Cod Survey 2018" },
        EdgeTemplate { pred: "TL:Gadus_morhua", prey: "TL:Calanus_finmarchicus", kind: InteractionKind::PreysOn, channel: EvidenceChannel::DirectFeeding, method: Some(FeedingMethod::GutContent), biome: Biome::MarinePelagic, lat: 43.25, lon: -66.45, year: 2018, weight_reps: 4, citation: "Synthetic Juvenile Cod Diet 2018" },
        EdgeTemplate { pred: "TL:Morus_bassanus", prey: "TL:Brevoortia_tyrannus", kind: InteractionKind::PreysOn, channel: EvidenceChannel::DirectFeeding, method: Some(FeedingMethod::DirectObservation), biome: Biome::MarinePelagic, lat: 43.30, lon: -66.40, year: 2021, weight_reps: 4, citation: "Synthetic Gannet Plunge-Dive Log 2021" },
    ];

    let mut sources = BTreeMap::new();
    sources.insert(
        "synthetic:multi-biome-2026".to_string(),
        SourceMetadata {
            source_id: "synthetic:multi-biome-2026".to_string(),
            dataset_name: "Trophic Ledger Synthetic Multi-Biome Benchmark".to_string(),
            source_url: "https://github.com/Aneesh495/trophic-ledger".to_string(),
            doi: None,
            license: LicenseKind::Cc0,
            retrieved_utc: "2026-12-23T00:00:00Z".to_string(),
            source_revision: "synth-v1".to_string(),
            payload_sha256: None,
        },
    );

    let mut interactions = Vec::new();
    for (t_idx, tpl) in templates.iter().enumerate() {
        for rep in 0..tpl.weight_reps {
            let pred_id = TaxonId(tpl.pred.to_string());
            let prey_id = TaxonId(tpl.prey.to_string());
            let sensitive = resolver.snapshot().is_sensitive(&pred_id)
                || resolver.snapshot().is_sensitive(&prey_id);
            let tier = if sensitive {
                SensitivityTier::Sensitive
            } else {
                SensitivityTier::Public
            };
            let jitter_lat = tpl.lat + rng.gen_range(-0.12..0.12);
            let jitter_lon = tpl.lon + rng.gen_range(-0.12..0.12);
            let coord = SpatialCoordinate::new(jitter_lat, jitter_lon, Some(25.0)).unwrap();
            let loc = GeneralizedLocation::from_coordinate(
                coord,
                tier,
                0.25,
                Some(format!("{:?}", tpl.biome)),
            )
            .unwrap();
            let obs_year = (tpl.year - (rep as i32 % 4)).max(1975);
            let month = (rep % 12) + 1;
            let ts = TimestampUtc::parse_flexible(&format!("{:04}-{:02}-15", obs_year, month)).unwrap();
            let seed_str = format!("SYNTH|{}|{}|{}|{}", t_idx, rep, tpl.pred, tpl.prey);
            let record_id = format!("SYN-{}", &sha256_bytes(seed_str.as_bytes()).as_str()[..16]);

            interactions.push(InteractionRecord {
                record_id,
                source_id: "synthetic:multi-biome-2026".to_string(),
                license: LicenseKind::Cc0,
                source_taxon_raw: tpl.pred.strip_prefix("TL:").unwrap_or(tpl.pred).replace('_', " "),
                target_taxon_raw: tpl.prey.strip_prefix("TL:").unwrap_or(tpl.prey).replace('_', " "),
                source_taxon_id: pred_id,
                target_taxon_id: prey_id,
                interaction_kind: tpl.kind,
                channel: tpl.channel,
                feeding_method: tpl.method,
                observed_count: rng.gen_range(1..=4),
                timestamp: Some(ts),
                survey: SurveyContext {
                    survey_id: format!("synth-{:?}-{}", tpl.biome, rep % 3),
                    survey_fold: format!("synth:{}:{}:{}", tpl.biome.realm(), obs_year / 10 * 10, rep % 3),
                    method: match tpl.method {
                        Some(FeedingMethod::GutContent) => SurveyMethod::GutDissection,
                        Some(FeedingMethod::StableIsotope) => SurveyMethod::StableIsotopeSurvey,
                        Some(FeedingMethod::DnaMetabarcoding) => SurveyMethod::EdnaMetabarcoding,
                        _ => SurveyMethod::VisualTransect,
                    },
                    effort_hours: rng.gen_range(6.0..48.0),
                    season: match month {
                        12 | 1 | 2 => "winter",
                        3 | 4 | 5 => "spring",
                        6 | 7 | 8 => "summer",
                        _ => "autumn",
                    }
                    .to_string(),
                    biome: tpl.biome,
                    location: Some(loc),
                },
                citation: Some(tpl.citation.to_string()),
                doi: None,
                is_hypothesis: false,
            });
        }
    }

    // Generate survey abundance observations across terrestrial, freshwater, marine biomes
    let survey_sites = vec![
        (Biome::TerrestrialForest, 44.62, -110.50, vec!["TL:Canis_lupus", "TL:Puma_concolor", "TL:Vulpes_vulpes", "TL:Cervus_canadensis", "TL:Odocoileus_hemionus", "TL:Lepus_americanus", "TL:Populus_tremuloides", "TL:Salix_exigua", "TL:Amanita_muscaria"]),
        (Biome::FreshwaterLake, 44.73, -86.22, vec!["TL:Salvelinus_namaycush", "TL:Oncorhynchus_mykiss", "TL:Alosa_pseudoharengus", "TL:Daphnia_pulex", "TL:Chlorella_vulgaris", "TL:Baetis_rhodani"]),
        (Biome::MarineBenthic, 36.61, -121.91, vec!["TL:Enhydra_lutris", "TL:Strongylocentrotus_purpuratus", "TL:Macrocystis_pyrifera"]),
        (Biome::CoastalEstuary, 38.30, -76.35, vec!["TL:Morone_saxatilis", "TL:Brevoortia_tyrannus", "TL:Crassostrea_virginica", "TL:Calanus_finmarchicus", "TL:Chlorella_vulgaris"]),
    ];

    let mut observations = Vec::new();
    for (biome, lat, lon, taxa) in &survey_sites {
        for s_idx in 0..spec.surveys_per_biome {
            let year = 1985 + ((s_idx * 3) as i32 % 40);
            let month = (s_idx % 12) + 1;
            let ts = TimestampUtc::parse_flexible(&format!("{:04}-{:02}-10", year, month)).unwrap();
            let effort = rng.gen_range(4.0..60.0);
            for o_idx in 0..spec.observations_per_survey {
                let tid_str = taxa[(s_idx + o_idx) % taxa.len()];
                let tid = TaxonId(tid_str.to_string());
                let tier = if resolver.snapshot().is_sensitive(&tid) {
                    SensitivityTier::Sensitive
                } else {
                    SensitivityTier::Public
                };
                let coord = SpatialCoordinate::new(
                    lat + rng.gen_range(-0.25..0.25),
                    lon + rng.gen_range(-0.25..0.25),
                    Some(50.0),
                )
                .unwrap();
                let loc = GeneralizedLocation::from_coordinate(
                    coord,
                    tier,
                    0.25,
                    Some(format!("{:?}", biome)),
                )
                .unwrap();
                let count = rng.gen_range(1..=65);
                let obs_seed = format!("OBS|{:?}|{}|{}|{}", biome, s_idx, o_idx, tid_str);
                observations.push(SurveyObservation {
                    observation_id: format!("OBS-{}", &sha256_bytes(obs_seed.as_bytes()).as_str()[..14]),
                    source_id: "synthetic:multi-biome-2026".to_string(),
                    license: LicenseKind::Cc0,
                    taxon_id: tid,
                    taxon_raw: tid_str.strip_prefix("TL:").unwrap_or(tid_str).replace('_', " "),
                    individual_count: count,
                    biomass_g_m2: Some((count as f64) * rng.gen_range(0.4..5.5)),
                    timestamp: ts.clone(),
                    survey: SurveyContext {
                        survey_id: format!("survey-{:?}-{}", biome, s_idx),
                        survey_fold: format!("synth:{}:{}:{}", biome.realm(), ts.decade(), s_idx % 3),
                        method: SurveyMethod::VisualTransect,
                        effort_hours: effort,
                        season: match month {
                            12 | 1 | 2 => "winter",
                            3 | 4 | 5 => "spring",
                            6 | 7 | 8 => "summer",
                            _ => "autumn",
                        }
                        .to_string(),
                        biome: *biome,
                        location: Some(loc),
                    },
                });
            }
        }
    }

    (resolver, interactions, observations, sources)
}
