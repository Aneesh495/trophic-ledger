# Research Preregistration

This preregistration defines the testable hypotheses, primary outcomes, error criteria, and robustness checks committed prior to running the full Trophic Ledger research campaign.

## Hypotheses

1. **H1 (Network Recency and Citation Inflation)**: Including legacy literature citations alongside direct feeding observations increases apparent directed connectance and alters maximum trophic level on terrestrial food webs compared to `DirectFeedingOnly` reconstructions.
2. **H2 (Energy Transfer Efficiency and Model-Family Divergence)**: Counterfactual projections under bioenergetic ATN vs reference GLV dynamics differ in net biomass delta and surviving richness when apex predators, primary producers, or metabolic temperatures are perturbed, with uniform 10% transfer efficiency diverging from trait-specific assimilation.
3. **H3 (Out-of-Domain Generalization Limits in Relation Prediction)**: Graph and trait models (`GraphTraitMlp`, `GradientBoostedTrees`) outperform `AbundanceTaxonomyBaseline` on survey-fold splits, whereas cold-start geographic realm and taxonomic family holdouts expose coverage-stratified calibration errors and non-zero failure rates.
4. **H4 (Topological Stability and Keystone Vulnerability)**: Sequential removal of basal producers or high-connectivity hubs yields lower Dunne `R50` thresholds than apex-first removal, while omnivory triangles buffer secondary extinctions.
5. **H5 (Robustness Under Taxonomy Lumping, Dominance, and Tangled Seasons)**: Rolling species to Genus or Family ranks, filtering to dominant common species, or restricting observations to a single season shifts connectance and modularity relative to the resolved multi-season baseline.

## Error Criteria and Null Preservation

- Independent graph and stability oracles must agree within `1e-6` on trophic levels and `1e-6` on Jacobian trace identities.
- All null, compensatory, or unfavorable results (where complex ML models fail to exceed baselines or species removals yield near-zero net biomass changes) are preserved verbatim in `docs/research/campaign_results.json` and `docs/research/THESIS.md`.
