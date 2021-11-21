use serde::{Deserialize, Serialize};
use tl_graph::FoodWeb;
use tl_types::taxonomy::TaxonId;
use tl_types::traits::TrophicGuild;

/// Historical/Quaternary reference taxon profile illustrating trophic downsizing baselines.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QuaternaryTaxonProfile {
    pub taxon_id: TaxonId,
    pub binomial: String,
    pub guild: TrophicGuild,
    pub body_mass_g: f64,
    pub extant_holocene: bool,
}

/// Summary contrasting contemporary observed body-mass spectra against Quaternary baselines.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DownsizingComparisonReport {
    pub web_label: String,
    pub modern_mean_log10_mass_g: f64,
    pub modern_max_mass_g: f64,
    pub quaternary_mean_log10_mass_g: f64,
    pub quaternary_max_mass_g: f64,
    pub apex_truncation_orders_of_magnitude: f64,
    pub megafauna_pct_extirpated: f64,
}

/// Reference Quaternary North American / Eurasian terrestrial & coastal vertebrate baseline
/// (Estes et al. 2011; Smith et al. 2018 body-size truncation benchmark).
pub fn megafauna_reference_taxa() -> Vec<QuaternaryTaxonProfile> {
    vec![
        QuaternaryTaxonProfile {
            taxon_id: TaxonId("TL:Mammuthus_primigenius".into()),
            binomial: "Mammuthus primigenius".into(),
            guild: TrophicGuild::Herbivore,
            body_mass_g: 5_500_000.0,
            extant_holocene: false,
        },
        QuaternaryTaxonProfile {
            taxon_id: TaxonId("TL:Smilodon_fatalis".into()),
            binomial: "Smilodon fatalis".into(),
            guild: TrophicGuild::Carnivore,
            body_mass_g: 220_000.0,
            extant_holocene: false,
        },
        QuaternaryTaxonProfile {
            taxon_id: TaxonId("TL:Bison_antiquus".into()),
            binomial: "Bison antiquus".into(),
            guild: TrophicGuild::Herbivore,
            body_mass_g: 1_200_000.0,
            extant_holocene: false,
        },
        QuaternaryTaxonProfile {
            taxon_id: TaxonId("TL:Arctodus_simus".into()),
            binomial: "Arctodus simus".into(),
            guild: TrophicGuild::Omnivore,
            body_mass_g: 750_000.0,
            extant_holocene: false,
        },
        QuaternaryTaxonProfile {
            taxon_id: TaxonId("TL:Canis_lupus".into()),
            binomial: "Canis lupus".into(),
            guild: TrophicGuild::Carnivore,
            body_mass_g: 42_000.0,
            extant_holocene: true,
        },
        QuaternaryTaxonProfile {
            taxon_id: TaxonId("TL:Cervus_canadensis".into()),
            binomial: "Cervus canadensis".into(),
            guild: TrophicGuild::Herbivore,
            body_mass_g: 280_000.0,
            extant_holocene: true,
        },
        QuaternaryTaxonProfile {
            taxon_id: TaxonId("TL:Odocoileus_hemionus".into()),
            binomial: "Odocoileus hemionus".into(),
            guild: TrophicGuild::Herbivore,
            body_mass_g: 72_000.0,
            extant_holocene: true,
        },
        QuaternaryTaxonProfile {
            taxon_id: TaxonId("TL:Vulpes_vulpes".into()),
            binomial: "Vulpes vulpes".into(),
            guild: TrophicGuild::Omnivore,
            body_mass_g: 6_500.0,
            extant_holocene: true,
        },
    ]
}

/// Evaluates consumer body-mass spectrum truncation between an active `FoodWeb` and
/// Quaternary megafaunal baselines (Smith et al. 2018 trophic downsizing metric).
pub fn compare_modern_vs_quaternary_mass(web: &FoodWeb) -> DownsizingComparisonReport {
    let modern_masses: Vec<f64> = web
        .nodes
        .iter()
        .filter(|n| !matches!(n.guild, TrophicGuild::PrimaryProducer))
        .map(|n| n.body_mass_g.max(1e-3))
        .collect();
    let mod_mean = if modern_masses.is_empty() {
        0.0
    } else {
        modern_masses.iter().map(|m| m.log10()).sum::<f64>() / modern_masses.len() as f64
    };
    let mod_max = modern_masses.iter().copied().fold(1e-3_f64, f64::max);

    let ref_taxa = megafauna_reference_taxa();
    let q_mean = ref_taxa
        .iter()
        .map(|t| t.body_mass_g.max(1e-3).log10())
        .sum::<f64>()
        / ref_taxa.len() as f64;
    let q_max = ref_taxa
        .iter()
        .map(|t| t.body_mass_g)
        .fold(1e-3_f64, f64::max);
    let megafauna: Vec<_> = ref_taxa
        .iter()
        .filter(|t| t.body_mass_g >= 44_000.0)
        .collect();
    let extirpated = megafauna.iter().filter(|t| !t.extant_holocene).count();

    DownsizingComparisonReport {
        web_label: web.label.clone(),
        modern_mean_log10_mass_g: mod_mean,
        modern_max_mass_g: mod_max,
        quaternary_mean_log10_mass_g: q_mean,
        quaternary_max_mass_g: q_max,
        apex_truncation_orders_of_magnitude: (q_max.log10() - mod_max.log10()).max(0.0),
        megafauna_pct_extirpated: 100.0 * extirpated as f64 / megafauna.len().max(1) as f64,
    }
}
