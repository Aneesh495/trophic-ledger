use tl_parasite::vector_borne::HostReservoirCompetence;
use tl_parasite::{
    compute_bluthgen_specialization_dprime, evaluate_biodiversity_dilution_r0,
    evaluate_cophylogenetic_congruence,
};
use tl_types::taxonomy::{TaxonId, TaxonNode, TaxonRank, TaxonStatus};

fn stub_node(id: &str, fam: &str, ord: &str) -> TaxonNode {
    TaxonNode {
        taxon_id: TaxonId(id.into()),
        accepted_name: id.into(),
        rank: TaxonRank::Species,
        status: TaxonStatus::Accepted,
        authority: "Linnaeus".into(),
        authority_year: Some(1758),
        kingdom: Some("Animalia".into()),
        phylum: Some("Chordata".into()),
        class: Some("Mammalia".into()),
        order: Some(ord.into()),
        family: Some(fam.into()),
        genus: None,
        species: Some(id.into()),
        vernacular_name: None,
        valid_from_year: None,
        valid_to_year: None,
        authority_source: "test-stub".into(),
        resolver_version: "1".into(),
    }
}

#[test]
fn bluthgen_dprime_dilution_and_cophylogeny_hold() {
    let spec = compute_bluthgen_specialization_dprime(&[
        (TaxonId("TL:Bee1".into()), TaxonId("TL:FlowerA".into()), 25.0),
        (TaxonId("TL:Bee2".into()), TaxonId("TL:FlowerA".into()), 10.0),
        (TaxonId("TL:Bee2".into()), TaxonId("TL:FlowerB".into()), 12.0),
        (TaxonId("TL:Bee3".into()), TaxonId("TL:FlowerB".into()), 18.0),
    ])
    .unwrap();
    assert!(spec.rows[0].normalized_d_prime > 0.0);

    let dilution = evaluate_biodiversity_dilution_r0(
        &[
            HostReservoirCompetence {
                taxon_id: TaxonId("TL:Mouse".into()),
                density_per_ha: 20.0,
                reservoir_competence: 0.90,
                bite_preference_weight: 1.0,
            },
            HostReservoirCompetence {
                taxon_id: TaxonId("TL:Deer".into()),
                density_per_ha: 35.0,
                reservoir_competence: 0.05,
                bite_preference_weight: 1.0,
            },
        ],
        0.35,
        0.08,
    )
    .unwrap();
    assert!(dilution.dilution_ratio < 0.5);
    assert_eq!(dilution.disease_regime, "strong_diversity_dilution");

    let p1 = stub_node("TL:P1", "FamP1", "Ord1");
    let h1 = stub_node("TL:H1", "FamH1", "OrdA");
    let p2 = stub_node("TL:P2", "FamP1", "Ord1");
    let h2 = stub_node("TL:H2", "FamH1", "OrdA");
    let p3 = stub_node("TL:P3", "FamP2", "Ord2");
    let h3 = stub_node("TL:H3", "FamH2", "OrdB");
    let p4 = stub_node("TL:P4", "FamP3", "Ord3");
    let h4 = stub_node("TL:H4", "FamH3", "OrdC");

    let coph = evaluate_cophylogenetic_congruence(&[
        (&p1, &h1),
        (&p2, &h2),
        (&p3, &h3),
        (&p4, &h4),
    ])
    .unwrap();
    assert!(coph.observed_pearson_congruence > 0.7);
}
