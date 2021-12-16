# Multi-Seed Holdout Predictive Calibration Summary

| Holdout Regime | Predictor Family | AUROC (mean +/- sd) | ECE | Precision@10% |
| --- | --- | ---: | ---: | ---: |
| geographic_realm_holdout | abundance_taxonomy_baseline | 0.500 +/- 0.000 | 0.036 | 1.000 |
| geographic_realm_holdout | bilinear_trait_model | 0.500 +/- 0.000 | 0.023 | 1.000 |
| geographic_realm_holdout | graph_trait_mlp | 0.500 +/- 0.000 | 0.005 | 1.000 |
| geographic_realm_holdout | gradient_boosted_trees | 0.500 +/- 0.000 | 0.007 | 1.000 |
| taxon_family_holdout | abundance_taxonomy_baseline | 0.183 +/- 0.000 | 0.067 | 0.000 |
| taxon_family_holdout | bilinear_trait_model | 0.419 +/- 0.028 | 0.353 | 0.000 |
| taxon_family_holdout | graph_trait_mlp | 0.252 +/- 0.046 | 0.040 | 0.000 |
| taxon_family_holdout | gradient_boosted_trees | 0.976 +/- 0.000 | 0.040 | 0.400 |
| survey_fold_split | abundance_taxonomy_baseline | 0.958 +/- 0.000 | 0.027 | 1.000 |
| survey_fold_split | bilinear_trait_model | 0.944 +/- 0.001 | 0.089 | 1.000 |
| survey_fold_split | graph_trait_mlp | 0.932 +/- 0.001 | 0.042 | 1.000 |
| survey_fold_split | gradient_boosted_trees | 0.991 +/- 0.000 | 0.025 | 1.000 |
