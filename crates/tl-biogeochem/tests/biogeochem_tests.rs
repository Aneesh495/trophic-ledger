use tl_biogeochem::{
    compute_consumer_excretion_stoichiometry, evaluate_pelagic_benthic_coupling,
    evaluate_stoichiometric_limitation, simulate_detrital_decomposition, DetritusCohort,
};
use tl_types::taxonomy::TaxonId;
use tl_types::traits::{MetabolicGroup, TrophicGuild};

#[test]
fn ter_limitation_excretion_and_detritus_kinetics_hold() {
    let lim = evaluate_stoichiometric_limitation(
        TaxonId("TL:Daphnia_magna".into()),
        TrophicGuild::Herbivore,
        MetabolicGroup::Invertebrate,
        12.0,
        450.0,
        0.28,
        0.80,
        0.85,
    )
    .unwrap();
    assert_eq!(lim.limiting_element, "phosphorus_limited");
    assert!(lim.expected_efficiency_penalty > 0.05);

    let exc = compute_consumer_excretion_stoichiometry(
        TaxonId("TL:Daphnia_magna".into()),
        TrophicGuild::Herbivore,
        MetabolicGroup::Invertebrate,
        10.0,
        6.0,
        90.0,
        0.30,
    )
    .unwrap();
    assert!(exc.n_excreted_mmol_day > exc.p_excreted_mmol_day);

    let oak_litter = DetritusCohort {
        label: "Quercus rubra leaf litter".into(),
        initial_mass_g_m2: 200.0,
        reference_k_per_year: 0.45,
        reference_temp_c: 12.0,
        q10_sensitivity: 2.1,
        c_n_ratio: 42.0,
    };
    let cold = simulate_detrital_decomposition(&oak_litter, 12.0, 2.0).unwrap();
    let warm = simulate_detrital_decomposition(&oak_litter, 22.0, 2.0).unwrap();
    assert!(warm.mineralized_carbon_g_m2 > cold.mineralized_carbon_g_m2);
    assert!(warm.microbial_n_immobilized);

    let hypoxic = evaluate_pelagic_benthic_coupling(18.0, 1.1, 6.0, 1.2).unwrap();
    assert_eq!(hypoxic.eutrophication_feedback, "hysteretic_anoxic_p_release_loop");
}
