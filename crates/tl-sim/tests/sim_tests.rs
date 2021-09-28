use tl_dynamics::DynamicsParameters;
use tl_graph::FoodWeb;
use tl_sim::{
    simulate_adaptive_rewiring, simulate_metacommunity, simulate_species_invasion,
    InvasionCandidate, MetacommunityConfig, MetacommunityPatch,
};
use tl_types::traits::TrophicGuild;
use tl_types::TaxonId;

#[test]
fn metacommunity_rewiring_and_invasion_simulate_cleanly() {
    let web = FoodWeb::from_raw_edges(
        "sim-web",
        &["Plant", "Herbivore", "Predator"],
        &[(1, 0, 8.0, 0.4), (2, 1, 5.0, 0.3)],
    );
    let patches = vec![
        MetacommunityPatch { patch_id: "Core".into(), lat: 44.6, lon: -110.5, habitat_quality: 1.2, dispersal_barrier: false },
        MetacommunityPatch { patch_id: "Edge".into(), lat: 44.7, lon: -110.4, habitat_quality: 0.7, dispersal_barrier: false },
    ];
    let mc = simulate_metacommunity(&web, &patches, &[1.0, 15.0, 40.0], &MetacommunityConfig::default()).unwrap();
    assert_eq!(mc.patch_count, 2);

    let params = DynamicsParameters {
        horizon_years: 10.0,
        dt_years: 0.05,
        ..Default::default()
    };
    let rw = simulate_adaptive_rewiring(&web, &params, 0.5).unwrap();
    assert!(rw.adaptive_surviving > 0);

    let inv = simulate_species_invasion(
        &web,
        &InvasionCandidate {
            species_name: "InvasiveOmnivore".into(),
            body_mass_g: 450.0,
            guild: TrophicGuild::Omnivore,
            prey_taxon_ids: vec![TaxonId("TL:Plant".into()), TaxonId("TL:Herbivore".into())],
            initial_propagule_biomass: 2.0,
        },
        &params,
    )
    .unwrap();
    assert_eq!(inv.resident_baseline_surviving, 3);
}
