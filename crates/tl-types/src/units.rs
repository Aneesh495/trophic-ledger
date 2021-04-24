use crate::error::{LedgerError, LedgerResult};
use chrono::{DateTime, NaiveDate, TimeZone, Utc};
use serde::{Deserialize, Serialize};

/// Mass unit converted canonically into grams.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MassUnit {
    Microgram,
    Milligram,
    Gram,
    Kilogram,
}

/// Canonical body mass stored in grams.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct MassGrams(pub f64);

impl MassGrams {
    pub fn from_unit(value: f64, unit: MassUnit) -> LedgerResult<Self> {
        if !value.is_finite() || value <= 0.0 {
            return Err(LedgerError::UnitConversionError {
                unit: format!("{:?}", unit),
                reason: format!("mass must be finite and > 0, got {}", value),
            });
        }
        let grams = match unit {
            MassUnit::Microgram => value * 1e-6,
            MassUnit::Milligram => value * 1e-3,
            MassUnit::Gram => value,
            MassUnit::Kilogram => value * 1e3,
        };
        Ok(Self(grams))
    }

    pub fn as_grams(self) -> f64 {
        self.0
    }

    pub fn as_kilograms(self) -> f64 {
        self.0 * 1e-3
    }
}

/// Biomass density unit normalized to grams per square meter (g/m^2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BiomassDensityUnit {
    GramsPerSqMeter,
    KilogramsPerHectare,
    MilligramsPerSqMeter,
}

/// Canonical areal biomass density in g/m^2.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct BiomassDensity(pub f64);

impl BiomassDensity {
    pub fn from_unit(value: f64, unit: BiomassDensityUnit) -> LedgerResult<Self> {
        if !value.is_finite() || value < 0.0 {
            return Err(LedgerError::UnitConversionError {
                unit: format!("{:?}", unit),
                reason: format!("biomass density must be finite and >= 0, got {}", value),
            });
        }
        let g_per_m2 = match unit {
            BiomassDensityUnit::GramsPerSqMeter => value,
            // 1 kg/ha = 1000 g / 10000 m^2 = 0.1 g/m^2
            BiomassDensityUnit::KilogramsPerHectare => value * 0.1,
            BiomassDensityUnit::MilligramsPerSqMeter => value * 1e-3,
        };
        Ok(Self(g_per_m2))
    }

    pub fn as_g_m2(self) -> f64 {
        self.0
    }
}

/// Canonical temperature in Kelvin.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct TemperatureKelvin(pub f64);

impl TemperatureKelvin {
    pub fn from_celsius(c: f64) -> LedgerResult<Self> {
        if !c.is_finite() || c < -273.15 {
            return Err(LedgerError::UnitConversionError {
                unit: "celsius".into(),
                reason: format!("invalid temperature {} C", c),
            });
        }
        Ok(Self(c + 273.15))
    }

    pub fn as_celsius(self) -> f64 {
        self.0 - 273.15
    }
}

/// Time duration normalized to ecological years (365.25 days).
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct TimeDuration {
    pub seconds: f64,
}

impl TimeDuration {
    pub const SECONDS_PER_YEAR: f64 = 365.25 * 86_400.0;

    pub fn from_hours(hours: f64) -> LedgerResult<Self> {
        if !hours.is_finite() || hours < 0.0 {
            return Err(LedgerError::UnitConversionError {
                unit: "hours".into(),
                reason: "duration must be finite and >= 0".into(),
            });
        }
        Ok(Self {
            seconds: hours * 3600.0,
        })
    }

    pub fn from_years(years: f64) -> LedgerResult<Self> {
        if !years.is_finite() || years < 0.0 {
            return Err(LedgerError::UnitConversionError {
                unit: "years".into(),
                reason: "duration must be finite and >= 0".into(),
            });
        }
        Ok(Self {
            seconds: years * Self::SECONDS_PER_YEAR,
        })
    }

    pub fn as_years(self) -> f64 {
        self.seconds / Self::SECONDS_PER_YEAR
    }
}

/// Normalized UTC timestamp with calendar-year and decade helpers.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct TimestampUtc {
    pub epoch_seconds: i64,
    pub iso_utc: String,
    pub year: i32,
    pub month: u32,
}

impl TimestampUtc {
    /// Parses ISO-8601 timestamps, `YYYY-MM-DD`, `YYYY-MM`, `YYYY`, or Unix epoch strings.
    pub fn parse_flexible(raw: &str) -> LedgerResult<Self> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err(LedgerError::TimestampParseError {
                input: raw.to_string(),
                reason: "empty timestamp".into(),
            });
        }
        let first_part = trimmed.split('/').next().unwrap_or(trimmed).trim();
        if let Ok(dt) = DateTime::parse_from_rfc3339(first_part) {
            return Self::from_datetime(dt.with_timezone(&Utc), raw);
        }
        if let Ok(nd) = NaiveDate::parse_from_str(first_part, "%Y-%m-%d") {
            let dt = nd
                .and_hms_opt(0, 0, 0)
                .ok_or_else(|| LedgerError::TimestampParseError {
                    input: raw.to_string(),
                    reason: "invalid midnight time".into(),
                })?;
            return Self::from_datetime(Utc.from_utc_datetime(&dt), raw);
        }
        if first_part.len() == 7 && first_part.as_bytes()[4] == b'-' {
            let full = format!("{}-01", first_part);
            if let Ok(nd) = NaiveDate::parse_from_str(&full, "%Y-%m-%d") {
                let dt = nd.and_hms_opt(0, 0, 0).unwrap();
                return Self::from_datetime(Utc.from_utc_datetime(&dt), raw);
            }
        }
        if first_part.len() == 4 {
            if let Ok(year) = first_part.parse::<i32>() {
                if let Some(nd) = NaiveDate::from_ymd_opt(year, 1, 1) {
                    let dt = nd.and_hms_opt(0, 0, 0).unwrap();
                    return Self::from_datetime(Utc.from_utc_datetime(&dt), raw);
                }
            }
        }
        if let Ok(epoch) = first_part.parse::<i64>() {
            if let Some(dt) = DateTime::from_timestamp(epoch, 0) {
                return Self::from_datetime(dt, raw);
            }
        }
        Err(LedgerError::TimestampParseError {
            input: raw.to_string(),
            reason: "unrecognized timestamp format".into(),
        })
    }

    fn from_datetime(dt: DateTime<Utc>, raw: &str) -> LedgerResult<Self> {
        use chrono::Datelike;
        let year = dt.year();
        if !(1700..=2030).contains(&year) {
            return Err(LedgerError::TimestampParseError {
                input: raw.to_string(),
                reason: format!("year {} outside plausible ecological survey range [1700, 2030]", year),
            });
        }
        Ok(Self {
            epoch_seconds: dt.timestamp(),
            iso_utc: dt.to_rfc3339(),
            year,
            month: dt.month(),
        })
    }

    pub fn decade(&self) -> i32 {
        (self.year / 10) * 10
    }
}

/// Inclusive temporal survey interval.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimestampRange {
    pub start: TimestampUtc,
    pub end: TimestampUtc,
}

impl TimestampRange {
    pub fn new(start: TimestampUtc, end: TimestampUtc) -> LedgerResult<Self> {
        if end.epoch_seconds < start.epoch_seconds {
            return Err(LedgerError::TimestampParseError {
                input: format!("{}/{}", start.iso_utc, end.iso_utc),
                reason: "interval end precedes start".into(),
            });
        }
        Ok(Self { start, end })
    }
}
