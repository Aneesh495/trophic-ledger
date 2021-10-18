use tl_isotopes::{
    build_isotope_hypothesis_bundle, compute_layman_niche_metrics, curate_isotope_ledger_records,
    default_reference_isotope_library, estimate_two_baseline_tp, lipid_correct_d13c,
    solve_bayesian_diet_mixture, IsotopeMeasurement, IsotopeMixingConfig, IsotopicTissue,
    SourceIsotopeDistribution, TrophicDiscriminationFactor,
};
use tl_types::geo::Biome;
use tl_types::provenance::EvidenceChannel;
use tl_types::taxonomy::TaxonId;

#[test]
fn bayesian_diet_mixer_recovers_dominant_prey_and_converges() {
    let tdf = TrophicDiscriminationFactor::default();
    let prey = vec![
        SourceIsotopeDistribution {
            prey_taxon_id: TaxonId("TL:Odocoileus_hemionus".into()),
            prey_label: "Mule deer".into(),
            d13c_mean: -26.8,
            d13c_sd: 0.35,
            d15n_mean: 4.5,
            d15n_sd: 0.40,
            d34s_mean: Some(4.2),
            d34s_sd: Some(0.30),
            c_conc_pct: 45.0,
            n_conc_pct: 14.0,
        },
        SourceIsotopeDistribution {
            prey_taxon_id: TaxonId("TL:Myodes_rutilus".into()),
            prey_label: "Northern red-backed vole".into(),
            d13c_mean: -23.4,
            d13c_sd: 0.35,
            d15n_mean: 5.1,
            d15n_sd: 0.40,
            d34s_mean: Some(5.4),
            d34s_sd: Some(0.30),
            c_conc_pct: 45.0,
            n_conc_pct: 14.0,
        },
        SourceIsotopeDistribution {
            prey_taxon_id: TaxonId("TL:Lepus_americanus".into()),
            prey_label: "Snowshoe hare".into(),
            d13c_mean: -28.0,
            d13c_sd: 0.35,
            d15n_mean: 3.9,
            d15n_sd: 0.40,
            d34s_mean: Some(3.8),
            d34s_sd: Some(0.30),
            c_conc_pct: 45.0,
            n_conc_pct: 14.0,
        },
    ];

    // True diet ~70% vole (-23.4+0.4=-23.0), 20% deer, 10% hare => consumer around (-24.1, 8.2)
    let posterior = solve_bayesian_diet_mixture(
        TaxonId("TL:Vulpes_vulpes".into()),
        -24.1,
        8.2,
        Some(5.5),
        &prey,
        &tdf,
        &IsotopeMixingConfig::default(),
    )
    .expect("mixing succeeds");

    assert!(posterior.max_rhat < 1.15, "Rhat={}", posterior.max_rhat);
    assert_eq!(
        posterior.fractions[0].prey_taxon_id,
        TaxonId("TL:Myodes_rutilus".into())
    );
    assert!(posterior.fractions[0].mean > 0.50);
    let sum_f: f64 = posterior.fractions.iter().map(|f| f.mean).sum();
    assert!((sum_f - 1.0).abs() < 1e-6);

    let bridge = build_isotope_hypothesis_bundle(
        &posterior,
        Biome::TerrestrialForest,
        "iso-study",
        0.10,
    );
    let curated = curate_isotope_ledger_records(&bridge.interaction_records);
    assert!(!curated.is_empty());
    assert!(curated.iter().all(|r| r.channel == EvidenceChannel::ModelHypothesis && r.is_hypothesis));
}

#[test]
fn lipid_correction_two_baseline_tp_and_layman_metrics_work() {
    let raw = IsotopeMeasurement {
        sample_id: "FISH-01".into(),
        taxon_id: TaxonId("TL:Oncorhynchus_mykiss".into()),
        tissue: IsotopicTissue::Muscle,
        biome: Biome::FreshwaterLake,
        d13c_permil: -26.0,
        d15n_permil: 9.8,
        d34s_permil: None,
        cn_ratio: Some(4.5),
        lipid_extracted: false,
        source_id: "test".into(),
    };
    let corr = lipid_correct_d13c(&raw, true).unwrap();
    assert!(corr > raw.d13c_permil);

    let tp = estimate_two_baseline_tp(
        TaxonId("TL:Vulpes_vulpes".into()),
        -25.3,
        8.0,
        -27.5,
        4.2,
        -23.5,
        5.0,
        2.0,
        &TrophicDiscriminationFactor::default(),
        42,
        400,
    )
    .unwrap();
    assert!(tp.trophic_position_mean > 2.7 && tp.trophic_position_mean < 3.4);

    let lib = default_reference_isotope_library();
    let metrics = compute_layman_niche_metrics(&lib);
    assert_eq!(metrics.taxon_count, 6);
    assert!(metrics.nitrogen_range_nr > 6.0);
    assert!(metrics.convex_hull_area_ta > 1.0);
}
