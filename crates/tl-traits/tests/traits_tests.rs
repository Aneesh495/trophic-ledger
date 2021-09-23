use std::collections::BTreeMap;
use tl_taxonomy::build_curated_backbone;
use tl_traits::allometry::compute_allometric_profile;
use tl_traits::{
    damuth_population_density, estimate_isotope_trophic_position, impute_traits_from_lineage,
    ricker_foraging_suitability, stoichiometric_guild_profile,
};
use tl_types::geo::Biome;
use tl_types::traits::{FunctionalTraits, MetabolicGroup, TrophicGuild};
use tl_types::units::{MassGrams, MassUnit};
use tl_types::TaxonId;

#[test]
fn allometry_imputation_and_isotope_equations_hold() {
    let snap = build_curated_backbone("2026.12", "2026-12-23T00:00:00Z");
    let mut measured = BTreeMap::new();
    let wolf_id = TaxonId("TL:Canis_lupus".into());
    let wolf_traits = FunctionalTraits {
        taxon_id: wolf_id.clone(),
        body_mass: MassGrams::from_unit(38_000.0, MassUnit::Gram).unwrap(),
        body_mass_log10_sd: 0.12,
        guild: TrophicGuild::Carnivore,
        metabolic_group: MetabolicGroup::Endotherm,
        primary_biome: Biome::TerrestrialForest,
        dispersal_km: 85.0,
        optimal_prey_mass_ratio_log10: 0.4,
        trait_source: "measured".into(),
        imputed: false,
    };
    measured.insert(wolf_id.clone(), wolf_traits.clone());

    let (imputed_map, report) = impute_traits_from_lineage(&snap, &measured);
    assert_eq!(report.measured_count, 1);
    assert_eq!(imputed_map.len(), snap.nodes.len());

    // Red fox shares Canidae family with wolf -> family shrinkage
    let fox = &imputed_map[&TaxonId("TL:Vulpes_vulpes".into())];
    assert!(fox.imputed);
    assert!(fox.body_mass_log10_sd > wolf_traits.body_mass_log10_sd);

    let prof = compute_allometric_profile(&wolf_traits);
    assert!(prof.expected_density_ind_km2 > 0.0);
    assert!(prof.ingestion_rate_g_per_day > 0.0);
    assert!(damuth_population_density(1000.0, MetabolicGroup::Endotherm) > 0.0);

    let suit = ricker_foraging_suitability(&wolf_traits, fox, 0.8);
    assert!(suit > 0.5 && suit <= 1.0);

    let elem = stoichiometric_guild_profile(TrophicGuild::PrimaryProducer, MetabolicGroup::PrimaryProducer);
    assert!(elem.c_to_n_molar > 15.0);

    let iso_tl = estimate_isotope_trophic_position(11.8, 5.0, 3.4);
    assert!((iso_tl - 3.0).abs() < 1e-9);
}
