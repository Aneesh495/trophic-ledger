use crate::allometry::optimal_prey_mass_ratio_log10;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use tl_taxonomy::TaxonSnapshot;
use tl_types::geo::Biome;
use tl_types::traits::{FunctionalTraits, MetabolicGroup, TrophicGuild};
use tl_types::units::{MassGrams, MassUnit};
use tl_types::TaxonId;

/// Provenance level at which a missing functional trait was imputed along the taxonomy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ImputationProvenance {
    MeasuredDirect,
    GenusMeanShrinkage,
    FamilyMeanShrinkage,
    OrderMeanShrinkage,
    ClassPrior,
}

/// Summary report across a full taxonomic trait imputation sweep.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TraitImputationReport {
    pub total_taxa: usize,
    pub measured_count: usize,
    pub genus_imputed_count: usize,
    pub family_imputed_count: usize,
    pub order_imputed_count: usize,
    pub class_prior_count: usize,
}

/// Imputes missing `FunctionalTraits` via hierarchical taxonomic shrinkage
/// (Genus -> Family -> Order -> Class/Kingdom prior), inflating uncertainty `body_mass_log10_sd`
/// proportionally to phylogenetic distance from measured relatives.
pub fn impute_traits_from_lineage(
    snapshot: &TaxonSnapshot,
    measured: &BTreeMap<TaxonId, FunctionalTraits>,
) -> (BTreeMap<TaxonId, FunctionalTraits>, TraitImputationReport) {
    let mut by_genus: BTreeMap<String, Vec<&FunctionalTraits>> = BTreeMap::new();
    let mut by_family: BTreeMap<String, Vec<&FunctionalTraits>> = BTreeMap::new();
    let mut by_order: BTreeMap<String, Vec<&FunctionalTraits>> = BTreeMap::new();

    for (tid, tr) in measured {
        if let Some(node) = snapshot.nodes.get(tid) {
            if let Some(g) = &node.genus {
                by_genus.entry(g.to_ascii_lowercase()).or_default().push(tr);
            }
            if let Some(f) = &node.family {
                by_family.entry(f.to_ascii_lowercase()).or_default().push(tr);
            }
            if let Some(o) = &node.order {
                by_order.entry(o.to_ascii_lowercase()).or_default().push(tr);
            }
        }
    }

    let mut out = BTreeMap::new();
    let mut rep = TraitImputationReport {
        total_taxa: snapshot.nodes.len(),
        measured_count: 0,
        genus_imputed_count: 0,
        family_imputed_count: 0,
        order_imputed_count: 0,
        class_prior_count: 0,
    };

    for (tid, node) in &snapshot.nodes {
        if let Some(tr) = measured.get(tid) {
            out.insert(tid.clone(), tr.clone());
            rep.measured_count += 1;
            continue;
        }

        let genus_match = node
            .genus
            .as_deref()
            .and_then(|g| by_genus.get(&g.to_ascii_lowercase()));
        let fam_match = node
            .family
            .as_deref()
            .and_then(|f| by_family.get(&f.to_ascii_lowercase()));
        let ord_match = node
            .order
            .as_deref()
            .and_then(|o| by_order.get(&o.to_ascii_lowercase()));

        let (pool, extra_sd, prov) = if let Some(p) = genus_match {
            (Some(p.as_slice()), 0.15, ImputationProvenance::GenusMeanShrinkage)
        } else if let Some(p) = fam_match {
            (Some(p.as_slice()), 0.32, ImputationProvenance::FamilyMeanShrinkage)
        } else if let Some(p) = ord_match {
            (Some(p.as_slice()), 0.50, ImputationProvenance::OrderMeanShrinkage)
        } else {
            (None, 0.75, ImputationProvenance::ClassPrior)
        };

        match prov {
            ImputationProvenance::GenusMeanShrinkage => rep.genus_imputed_count += 1,
            ImputationProvenance::FamilyMeanShrinkage => rep.family_imputed_count += 1,
            ImputationProvenance::OrderMeanShrinkage => rep.order_imputed_count += 1,
            _ => rep.class_prior_count += 1,
        }

        let traits = if let Some(relatives) = pool {
            aggregate_relatives(tid, relatives, extra_sd, prov)
        } else {
            prior_from_class(
                tid,
                node.kingdom.as_deref().unwrap_or(""),
                node.class.as_deref().unwrap_or(""),
            )
        };
        out.insert(tid.clone(), traits);
    }

    (out, rep)
}

fn aggregate_relatives(
    tid: &TaxonId,
    relatives: &[&FunctionalTraits],
    extra_sd: f64,
    prov: ImputationProvenance,
) -> FunctionalTraits {
    let n = relatives.len().max(1) as f64;
    let log_mass_mean = relatives
        .iter()
        .map(|r| r.body_mass.as_grams().max(1e-6).log10())
        .sum::<f64>()
        / n;
    let mass_g = 10.0_f64.powf(log_mass_mean);
    let base_sd = relatives
        .iter()
        .map(|r| r.body_mass_log10_sd)
        .sum::<f64>()
        / n;
    let rep_tr = relatives[0];
    let opt = optimal_prey_mass_ratio_log10(rep_tr.guild, rep_tr.metabolic_group);

    FunctionalTraits {
        taxon_id: tid.clone(),
        body_mass: MassGrams::from_unit(mass_g, MassUnit::Gram).unwrap(),
        body_mass_log10_sd: base_sd + extra_sd,
        guild: rep_tr.guild,
        metabolic_group: rep_tr.metabolic_group,
        primary_biome: rep_tr.primary_biome,
        dispersal_km: rep_tr.dispersal_km,
        optimal_prey_mass_ratio_log10: opt,
        trait_source: format!("imputed:{:?}", prov),
        imputed: true,
    }
}

fn prior_from_class(tid: &TaxonId, kingdom: &str, class: &str) -> FunctionalTraits {
    let k = kingdom.to_ascii_lowercase();
    let c = class.to_ascii_lowercase();
    let (mass_g, guild, metab) = if k.contains("plant") || k.contains("chromista") {
        (120.0, TrophicGuild::PrimaryProducer, MetabolicGroup::PrimaryProducer)
    } else if k.contains("fungi") {
        (4.0, TrophicGuild::Decomposer, MetabolicGroup::Microbe)
    } else if c.contains("mammalia") {
        (2_200.0, TrophicGuild::Omnivore, MetabolicGroup::Endotherm)
    } else if c.contains("aves") {
        (260.0, TrophicGuild::Omnivore, MetabolicGroup::Endotherm)
    } else if c.contains("actinopterygii") {
        (380.0, TrophicGuild::Carnivore, MetabolicGroup::EctothermVertebrate)
    } else if c.contains("insecta") {
        (0.22, TrophicGuild::Herbivore, MetabolicGroup::Invertebrate)
    } else {
        (10.0, TrophicGuild::Omnivore, MetabolicGroup::Invertebrate)
    };
    FunctionalTraits {
        taxon_id: tid.clone(),
        body_mass: MassGrams::from_unit(mass_g, MassUnit::Gram).unwrap(),
        body_mass_log10_sd: 0.75,
        guild,
        metabolic_group: metab,
        primary_biome: Biome::Unknown,
        dispersal_km: if metab == MetabolicGroup::Endotherm { 20.0 } else { 2.5 },
        optimal_prey_mass_ratio_log10: optimal_prey_mass_ratio_log10(guild, metab),
        trait_source: "imputed:ClassPrior".to_string(),
        imputed: true,
    }
}
