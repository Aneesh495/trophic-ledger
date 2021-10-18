use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use tl_types::geo::Biome;
use tl_types::taxonomy::TaxonId;
use tl_types::{LedgerError, LedgerResult};

/// Biological tissue sampled for bulk carbon, nitrogen, or sulfur stable isotopes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IsotopicTissue {
    Muscle,
    WholeOrganism,
    BloodPlasma,
    RedBloodCells,
    BoneCollagen,
    FeatherOrHair,
    DetritusOrParticulate,
    PrimaryProducerTissue,
}

impl IsotopicTissue {
    /// Approximate isotopic half-life in days controlling diet integration window.
    pub fn turnover_half_life_days(self) -> f64 {
        match self {
            Self::BloodPlasma => 4.5,
            Self::RedBloodCells => 28.0,
            Self::Muscle => 32.0,
            Self::WholeOrganism => 18.0,
            Self::FeatherOrHair => 90.0,
            Self::BoneCollagen => 365.0,
            Self::DetritusOrParticulate => 14.0,
            Self::PrimaryProducerTissue => 10.0,
        }
    }
}

/// Bulk stable-isotope observation in per-mil (`permil`, relative to VPDB / AIR / VCDT).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IsotopeMeasurement {
    pub sample_id: String,
    pub taxon_id: TaxonId,
    pub tissue: IsotopicTissue,
    pub biome: Biome,
    pub d13c_permil: f64,
    pub d15n_permil: f64,
    pub d34s_permil: Option<f64>,
    /// Bulk elemental carbon-to-nitrogen mass ratio used for lipid extraction/correction.
    pub cn_ratio: Option<f64>,
    pub lipid_extracted: bool,
    pub source_id: String,
}

/// Mean +/- SD prey/source signature after applying trophic discrimination.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SourceIsotopeDistribution {
    pub prey_taxon_id: TaxonId,
    pub prey_label: String,
    pub d13c_mean: f64,
    pub d13c_sd: f64,
    pub d15n_mean: f64,
    pub d15n_sd: f64,
    pub d34s_mean: Option<f64>,
    pub d34s_sd: Option<f64>,
    /// Digestible elemental concentration weighting for C and N when prey stoichiometry differs.
    pub c_conc_pct: f64,
    pub n_conc_pct: f64,
}

/// Consumer trophic discrimination factor (`Delta = delta_consumer - delta_diet`)
/// with empirical uncertainty bounds (Post 2002; McCutchan et al. 2003).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TrophicDiscriminationFactor {
    pub delta_13c: f64,
    pub delta_13c_sd: f64,
    pub delta_15n: f64,
    pub delta_15n_sd: f64,
    pub delta_34s: f64,
    pub delta_34s_sd: f64,
}

impl Default for TrophicDiscriminationFactor {
    fn default() -> Self {
        Self {
            delta_13c: 0.4,
            delta_13c_sd: 0.35,
            delta_15n: 3.4,
            delta_15n_sd: 0.55,
            delta_34s: 0.5,
            delta_34s_sd: 0.4,
        }
    }
}

/// Applies Post et al. (2007) aquatic/terrestrial mathematical lipid correction to `d13c`
/// when unextracted animal tissues show elevated C:N (> 3.5).
pub fn lipid_correct_d13c(measurement: &IsotopeMeasurement, is_aquatic: bool) -> LedgerResult<f64> {
    if !measurement.d13c_permil.is_finite() || !measurement.d15n_permil.is_finite() {
        return Err(LedgerError::InvalidConfigValue {
            field: "isotope_measurement".into(),
            reason: "non-finite d13C or d15N value".into(),
        });
    }
    if measurement.lipid_extracted {
        return Ok(measurement.d13c_permil);
    }
    let Some(cn) = measurement.cn_ratio else {
        return Ok(measurement.d13c_permil);
    };
    if !cn.is_finite() || cn <= 0.5 {
        return Err(LedgerError::InvalidConfigValue {
            field: "cn_ratio".into(),
            reason: format!("invalid C:N ratio {}", cn),
        });
    }
    if cn <= 3.5 {
        return Ok(measurement.d13c_permil);
    }
    // Post et al. (2007) Oecologia aquatic linear normalization vs terrestrial plant adjustment.
    if is_aquatic {
        Ok(measurement.d13c_permil - 3.32 + 0.99 * cn)
    } else {
        let f_lipid = 1.0 - 3.5 / cn.max(3.5);
        Ok(measurement.d13c_permil + 6.0 * f_lipid.clamp(0.0, 0.45))
    }
}

/// Aggregates raw measurements by taxon after optional lipid normalization.
pub fn summarize_taxon_signatures(
    samples: &[IsotopeMeasurement],
) -> LedgerResult<BTreeMap<TaxonId, (f64, f64, f64, f64, usize)>> {
    let mut grouped: BTreeMap<TaxonId, Vec<(f64, f64)>> = BTreeMap::new();
    for m in samples {
        let aquatic = matches!(
            m.biome,
            Biome::FreshwaterLake
                | Biome::FreshwaterRiver
                | Biome::MarinePelagic
                | Biome::MarineBenthic
                | Biome::CoastalEstuary
        );
        let d13c = lipid_correct_d13c(m, aquatic)?;
        grouped
            .entry(m.taxon_id.clone())
            .or_default()
            .push((d13c, m.d15n_permil));
    }

    let mut summary = BTreeMap::new();
    for (tid, vals) in grouped {
        let n = vals.len();
        let mean_c = vals.iter().map(|v| v.0).sum::<f64>() / n as f64;
        let mean_n = vals.iter().map(|v| v.1).sum::<f64>() / n as f64;
        let sd_c = if n > 1 {
            (vals.iter().map(|v| (v.0 - mean_c).powi(2)).sum::<f64>() / (n - 1) as f64).sqrt()
        } else {
            0.35
        };
        let sd_n = if n > 1 {
            (vals.iter().map(|v| (v.1 - mean_n).powi(2)).sum::<f64>() / (n - 1) as f64).sqrt()
        } else {
            0.40
        };
        summary.insert(tid, (mean_c, sd_c.max(0.15), mean_n, sd_n.max(0.15), n));
    }
    Ok(summary)
}

/// Reference isotope signatures across canonical temperate forest, kelp benthic, and estuary webs
/// derived from published Post (2002) and kelp/estuarine baseline parameterizations.
pub fn default_reference_isotope_library() -> Vec<IsotopeMeasurement> {
    let src = "lit-isotope-ref-post2002".to_string();
    vec![
        IsotopeMeasurement {
            sample_id: "ISO-C3-01".into(),
            taxon_id: TaxonId("TL:Quercus_rubra".into()),
            tissue: IsotopicTissue::PrimaryProducerTissue,
            biome: Biome::TerrestrialForest,
            d13c_permil: -27.4,
            d15n_permil: 1.2,
            d34s_permil: Some(3.8),
            cn_ratio: Some(24.0),
            lipid_extracted: false,
            source_id: src.clone(),
        },
        IsotopeMeasurement {
            sample_id: "ISO-DEER-01".into(),
            taxon_id: TaxonId("TL:Odocoileus_hemionus".into()),
            tissue: IsotopicTissue::Muscle,
            biome: Biome::TerrestrialForest,
            d13c_permil: -26.8,
            d15n_permil: 4.5,
            d34s_permil: Some(4.2),
            cn_ratio: Some(3.3),
            lipid_extracted: true,
            source_id: src.clone(),
        },
        IsotopeMeasurement {
            sample_id: "ISO-HARE-01".into(),
            taxon_id: TaxonId("TL:Lepus_americanus".into()),
            tissue: IsotopicTissue::Muscle,
            biome: Biome::TerrestrialForest,
            d13c_permil: -27.1,
            d15n_permil: 4.1,
            d34s_permil: Some(4.0),
            cn_ratio: Some(3.2),
            lipid_extracted: true,
            source_id: src.clone(),
        },
        IsotopeMeasurement {
            sample_id: "ISO-VOLE-01".into(),
            taxon_id: TaxonId("TL:Myodes_rutilus".into()),
            tissue: IsotopicTissue::Muscle,
            biome: Biome::TerrestrialForest,
            d13c_permil: -25.1,
            d15n_permil: 5.0,
            d34s_permil: Some(4.9),
            cn_ratio: Some(3.4),
            lipid_extracted: true,
            source_id: src.clone(),
        },
        IsotopeMeasurement {
            sample_id: "ISO-FOX-01".into(),
            taxon_id: TaxonId("TL:Vulpes_vulpes".into()),
            tissue: IsotopicTissue::Muscle,
            biome: Biome::TerrestrialForest,
            d13c_permil: -25.3,
            d15n_permil: 7.95,
            d34s_permil: Some(5.0),
            cn_ratio: Some(3.4),
            lipid_extracted: true,
            source_id: src.clone(),
        },
        IsotopeMeasurement {
            sample_id: "ISO-WOLF-01".into(),
            taxon_id: TaxonId("TL:Canis_lupus".into()),
            tissue: IsotopicTissue::Muscle,
            biome: Biome::TerrestrialForest,
            d13c_permil: -26.4,
            d15n_permil: 8.1,
            d34s_permil: Some(4.6),
            cn_ratio: Some(3.3),
            lipid_extracted: true,
            source_id: src,
        },
    ]
}
