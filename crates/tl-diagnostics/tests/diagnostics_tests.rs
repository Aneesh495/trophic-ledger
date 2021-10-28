use std::collections::BTreeMap;
use tl_diagnostics::{
    audit_ledger_completeness, compute_keystoneness_and_cascades, compute_ulanowicz_ena_indices,
    solve_energetic_fluxweb, FluxWebNodeInput,
};
use tl_types::geo::Biome;
use tl_types::provenance::{EvidenceChannel, FeedingMethod};
use tl_types::taxonomy::TaxonId;
use tl_types::{InteractionKind, InteractionRecord, LicenseKind, SurveyContext, SurveyMethod};

#[test]
fn fluxweb_solver_balances_energy_and_computes_ena_keystoneness() {
    let nodes = vec![
        FluxWebNodeInput {
            taxon_id: TaxonId("TL:Kelp".into()),
            biomass_g_m2: 120.0,
            body_mass_g: 500.0,
            is_basal: true,
            ectotherm: true,
            efficiency_assimilation: 0.45,
        },
        FluxWebNodeInput {
            taxon_id: TaxonId("TL:Urchin".into()),
            biomass_g_m2: 24.0,
            body_mass_g: 60.0,
            is_basal: false,
            ectotherm: true,
            efficiency_assimilation: 0.55,
        },
        FluxWebNodeInput {
            taxon_id: TaxonId("TL:SeaOtter".into()),
            biomass_g_m2: 4.0,
            body_mass_g: 25000.0,
            is_basal: false,
            ectotherm: false,
            efficiency_assimilation: 0.85,
        },
    ];
    let prefs = vec![
        (TaxonId("TL:Urchin".into()), TaxonId("TL:Kelp".into()), 1.0),
        (TaxonId("TL:SeaOtter".into()), TaxonId("TL:Urchin".into()), 1.0),
    ];

    let sol = solve_energetic_fluxweb(&nodes, &prefs).unwrap();
    assert_eq!(sol.edge_count, 2);
    assert!(sol.max_energy_balance_residual < 1e-6);
    assert!(sol.herbivory_flux > sol.carnivory_flux);

    let ena = compute_ulanowicz_ena_indices(&sol.edges);
    assert!(ena.total_system_throughput_tst > 0.0);
    assert!(ena.development_capacity_c >= ena.ascendency_a);

    let bio: BTreeMap<TaxonId, f64> = nodes
        .iter()
        .map(|n| (n.taxon_id.clone(), n.biomass_g_m2))
        .collect();
    let cascades = compute_keystoneness_and_cascades(&bio, &sol.edges);
    assert_eq!(cascades.species_count, 3);
    assert_eq!(cascades.top_keystone_taxa[0].taxon_id, TaxonId("TL:SeaOtter".into()));

    let sample = vec![InteractionRecord {
        record_id: "R1".into(),
        source_id: "test".into(),
        license: LicenseKind::Cc0,
        source_taxon_raw: "Enhydra lutris".into(),
        target_taxon_raw: "Strongylocentrotus purpuratus".into(),
        source_taxon_id: TaxonId("TL:SeaOtter".into()),
        target_taxon_id: TaxonId("TL:Urchin".into()),
        interaction_kind: InteractionKind::PreysOn,
        channel: EvidenceChannel::DirectFeeding,
        feeding_method: Some(FeedingMethod::DirectObservation),
        observed_count: 3,
        timestamp: None,
        survey: SurveyContext {
            survey_id: "s1".into(),
            survey_fold: "f1".into(),
            method: SurveyMethod::VisualTransect,
            effort_hours: 2.0,
            season: "summer".into(),
            biome: Biome::MarineBenthic,
            location: None,
        },
        citation: None,
        doi: None,
        is_hypothesis: false,
    }];
    let audit = audit_ledger_completeness(&sample);
    assert_eq!(audit.classified_biome_share, 1.0);
    assert!(audit.sensitive_records_properly_generalized);
}
