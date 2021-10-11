# Walkthrough 04: Counterfactual Cascades, Oracles, and Negative Controls

This walkthrough details dynamical ecological simulations, independent oracle checks, and semantic tampering rejection.

## Source Links

- ATN and GLV ODE models: [models.rs](../../crates/tl-dynamics/src/models.rs)
- RK4 and adaptive Dormand-Prince RK45: [integrator.rs](../../crates/tl-dynamics/src/integrator.rs)
- Jacobian stability and Dunne R50 robustness: [stability.rs](../../crates/tl-dynamics/src/stability.rs)
- Independent stability oracle: [oracle.rs](../../crates/tl-dynamics/src/oracle.rs)
- Counterfactual campaigns and demo receipt: [interventions.rs](../../crates/tl-scenarios/src/interventions.rs)
- Conflicting-edge portfolio demonstration: [demonstration.rs](../../crates/tl-scenarios/src/demonstration.rs)
- Semantic negative controls: [neg_controls.rs](../../crates/tl-verify/src/neg_controls.rs)

## Execution Flow

1. `build_system_from_web` compiles both `AllometricTrophicNetwork` and `GeneralizedLotkaVolterra` systems from a channel-filtered `FoodWeb`.
2. `run_counterfactual_campaign` simulates species removals, primary producer shocks, and warming metabolic shifts across both parameter families with bootstrap edge/assimilation resampling, explicitly preserving null or compensatory cascades.
3. `run_conflicting_edge_demonstration` audits `TL:Vulpes_vulpes->TL:Odocoileus_hemionus`, sweeping sampling effort (`0.25x` to `8.0x`) and running trophic removals, signing the result with `receipt_sha256`.
4. `verify_acceptance_bundle` recomputes shard digests, checks channel separation, verifies fold disjointness, runs independent graph and stability oracles, and rejects all 5 semantic negative controls (`NC01` through `NC05`) even after ordinary SHA-256 hashes are recomputed.
