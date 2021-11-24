use tl_detrital::{
    evaluate_fast_slow_channel_coupling, evaluate_fungal_bacterial_mineralization,
    model_cpom_fpom_fragmentation,
};

#[test]
fn fast_slow_channels_fb_mineralization_and_cpom_cascade_work() {
    let ch = evaluate_fast_slow_channel_coupling(12.0, 10.0, 8.0, 1.5).unwrap();
    assert!(ch.buffered_stability_gain > 1.4);
    assert_eq!(ch.regime, "asymmetric_channel_portfolio_buffered");

    let soil = evaluate_fungal_bacterial_mineralization(180.0, 120.0, 18.0, 0.25).unwrap();
    assert!(soil.fungal_to_bacterial_ratio > 1.2);
    assert!(soil.net_n_mineralized_mg_kg_day > 0.0);

    let frag = model_cpom_fpom_fragmentation(400.0, 0.65, 0.20).unwrap();
    assert!(frag.fpom_generated_for_collectors_g_m2 > frag.shredder_assimilated_g_m2);
}
