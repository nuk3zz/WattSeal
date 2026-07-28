use std::fmt::Display;

use chrono::{DateTime, Duration, Local};
use common::SECONDS_PER_HOUR;

/// Selectable time window for chart data display.
#[derive(Default, Clone, PartialEq, Debug)]
pub enum TimeRange {
    #[default]
    LastMinute,
    LastHour,
    Last24Hours,
    LastWeek,
    LastMonth,
    LastYear,
}

impl TimeRange {
    /// Returns the total duration in seconds.
    pub fn seconds(&self) -> i64 {
        match self {
            TimeRange::LastMinute => 60,
            TimeRange::LastHour => 3_600,
            TimeRange::Last24Hours => 86_400,
            TimeRange::LastWeek => 604_800,    // 7 days
            TimeRange::LastMonth => 2_592_000, // 30 days
            TimeRange::LastYear => 31_536_000, // 365 days
        }
    }

    /// Returns the axis label unit for this range.
    pub fn unit(&self) -> &'static str {
        match self {
            TimeRange::LastMinute => "s",
            TimeRange::LastHour => "min",
            TimeRange::Last24Hours => "h",
            TimeRange::LastWeek => "h",
            TimeRange::LastMonth => "d",
            TimeRange::LastYear => "d",
        }
    }

    /// Returns the data aggregation window in seconds.
    pub fn granularity_seconds(&self) -> i64 {
        match self {
            TimeRange::LastMinute => 1,
            TimeRange::LastHour => 60,
            TimeRange::Last24Hours => 3_600, // 1 hour
            TimeRange::LastWeek => 3_600,    // 1 hour
            TimeRange::LastMonth => 86_400,  // 1 day
            TimeRange::LastYear => 604_800,  // 1 week
        }
    }

    /// Returns true for the real-time (1 Hz) range.
    pub fn is_real_time(&self) -> bool {
        matches!(self, TimeRange::LastMinute)
    }

    /// Returns true outside the live range, where charts display energy (Wh)
    /// instead of instantaneous power (W).
    pub fn is_energy_mode(&self) -> bool {
        !self.is_real_time()
    }

    /// Returns the power/energy unit string for the current mode.
    pub fn power_unit(&self) -> &'static str {
        if self.is_energy_mode() { "Wh" } else { "W" }
    }

    /// Conversion factor from average watts to the display unit.
    /// For energy mode: avg_watts * window_hours = Wh.
    /// For power mode: factor is 1 (already watts).
    pub fn power_scale_factor(&self) -> f64 {
        if self.is_energy_mode() {
            self.granularity_seconds() as f64 / SECONDS_PER_HOUR
        } else {
            1.0
        }
    }

    /// Converts to a chrono Duration.
    pub fn duration_seconds(&self) -> Duration {
        Duration::seconds(self.seconds())
    }

    /// Returns the start of this range relative to now.
    pub fn start_time(&self) -> DateTime<Local> {
        Local::now() - self.duration_seconds()
    }

    /// Returns the current local time as end boundary.
    pub fn end_time(&self) -> DateTime<Local> {
        Local::now()
    }

    /// Returns all available ranges for total power charts.
    pub fn all_total() -> &'static [TimeRange] {
        &[
            TimeRange::LastMinute,
            TimeRange::LastHour,
            TimeRange::Last24Hours,
            TimeRange::LastWeek,
            TimeRange::LastMonth,
            TimeRange::LastYear,
        ]
    }

    /// Returns available ranges for per-component charts.
    pub fn all_component() -> &'static [TimeRange] {
        &[TimeRange::LastMinute, TimeRange::LastHour, TimeRange::Last24Hours]
    }
}

impl Display for TimeRange {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TimeRange::LastMinute => write!(f, "Last Minute"),
            TimeRange::LastHour => write!(f, "Last Hour"),
            TimeRange::Last24Hours => write!(f, "Last 24 Hours"),
            TimeRange::LastWeek => write!(f, "Last Week"),
            TimeRange::LastMonth => write!(f, "Last Month"),
            TimeRange::LastYear => write!(f, "Last Year"),
        }
    }
}

/// Supported UI languages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AppLanguage {
    #[default]
    English,
    Sinhala,
}

impl AppLanguage {
    /// Returns all available languages.
    pub const fn all() -> &'static [AppLanguage] {
        &[AppLanguage::English, AppLanguage::Sinhala]
    }

    /// Returns the ISO language code.
    pub fn code(self) -> &'static str {
        match self {
            AppLanguage::English => "EN",
            AppLanguage::Sinhala => "SI",
        }
    }

    /// Parses a language from its ISO code.
    pub fn from_code(code: &str) -> Self {
        match code {
            "EN" => AppLanguage::English,
            "SI" => AppLanguage::Sinhala,
            _ => AppLanguage::English,
        }
    }
}

impl Display for AppLanguage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AppLanguage::English => write!(f, "English"),
            AppLanguage::Sinhala => write!(f, "සිංහල"),
        }
    }
}

/// Carbon intensity preset for common countries / mixes.
#[derive(Debug, Clone, Copy)]
pub struct CarbonIntensity {
    pub label: &'static str,
    pub g_per_kwh: f64,
}

impl CarbonIntensity {
    /// Sri Lanka's average grid emissions for personal carbon-footprint reporting.
    ///
    /// Source: Sri Lanka Sustainable Energy Authority, Energy Balance 2022,
    /// table 9.1. The published average emission factor is 0.4173 kg CO₂/kWh.
    pub const SRI_LANKA: CarbonIntensity = CarbonIntensity {
        label: "Sri Lanka (2022 average)",
        g_per_kwh: 417.3,
    };

    /// Carbon intensity presets for Sri Lanka and other common grids.
    // Source:
    // Our World in Data, “Carbon intensity of electricity,” Our World in Data, 2022. https://ourworldindata.org/grapher/carbon-intensity-electricity
    // World average:
    // Emissions – Electricity 2025 – Analysis - IEA, “Emissions – Electricity 2025 – Analysis - IEA,” IEA, 2025. https://www.iea.org/reports/electricity-2025/emissions
    pub const PRESETS: &[CarbonIntensity] = &[
        Self::SRI_LANKA,
        CarbonIntensity {
            label: "France",
            g_per_kwh: 42.0,
        },
        CarbonIntensity {
            label: "Germany",
            g_per_kwh: 332.0,
        },
        CarbonIntensity {
            label: "UK",
            g_per_kwh: 217.0,
        },
        CarbonIntensity {
            label: "USA (average)",
            g_per_kwh: 384.0,
        },
        CarbonIntensity {
            label: "China",
            g_per_kwh: 555.0,
        },
        CarbonIntensity {
            label: "India",
            g_per_kwh: 707.0,
        },
        CarbonIntensity {
            label: "Sweden",
            g_per_kwh: 35.0,
        },
        CarbonIntensity {
            label: "Poland",
            g_per_kwh: 592.0,
        },
        CarbonIntensity {
            label: "World average",
            g_per_kwh: 399.0,
        },
        CarbonIntensity {
            label: "Custom",
            g_per_kwh: 0.0,
        },
    ];

    /// Returns true if this is a user-defined value.
    pub fn is_custom(self) -> bool {
        self.label == "Custom"
    }

    /// Finds the matching preset or creates a custom entry.
    pub fn from_g_per_kwh(value: f64) -> Self {
        Self::PRESETS
            .iter()
            .find(|p| (p.g_per_kwh - value).abs() < 0.5)
            .copied()
            .unwrap_or(CarbonIntensity {
                label: "Custom",
                g_per_kwh: value,
            })
    }

    /// Resolves a stored string to a preset entry.
    pub fn from_label(label: &str) -> Self {
        if let Some(preset) = Self::PRESETS.iter().find(|p| !p.is_custom() && p.label == label) {
            return *preset;
        }
        if let Ok(value) = label.trim().parse::<f64>() {
            return CarbonIntensity {
                label: "Custom",
                g_per_kwh: value,
            };
        }
        Self::SRI_LANKA
    }
}

impl PartialEq for CarbonIntensity {
    fn eq(&self, other: &Self) -> bool {
        self.label == other.label
    }
}

impl Display for CarbonIntensity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} ({:.0} g/kWh)", self.label, self.g_per_kwh)
    }
}

/// Legacy electricity-cost setting retained only for database compatibility.
#[derive(Debug, Clone, Copy)]
pub struct ElectricityCost {
    pub label: &'static str,
    /// A legacy per-kWh field. Sri Lankan billing does not use this value.
    pub lkr_per_kwh: f64,
}

impl ElectricityCost {
    /// Marker for the automatic Sri Lankan block-tariff calculator.
    pub const DEFAULT: ElectricityCost = ElectricityCost {
        label: "Sri Lanka automatic domestic tariff",
        lkr_per_kwh: 0.0,
    };

    /// No selectable fixed tariff bands are exposed: billing is automatic.
    pub const PRESETS: &[ElectricityCost] = &[
        Self::DEFAULT,
        ElectricityCost {
            label: "Custom",
            lkr_per_kwh: 0.0,
        },
    ];

    pub fn is_custom(self) -> bool {
        self.label == "Custom"
    }

    /// Finds the matching preset or creates a custom entry.
    pub fn from_lkr_per_kwh(value: f64) -> Self {
        Self::PRESETS
            .iter()
            .find(|p| !p.is_custom() && (p.lkr_per_kwh - value).abs() < 0.001)
            .copied()
            .unwrap_or(ElectricityCost {
                label: "Custom",
                lkr_per_kwh: value,
            })
    }

    /// Resolves a stored string to a preset entry.
    pub fn from_label(label: &str) -> Self {
        if let Some(preset) = Self::PRESETS.iter().find(|p| !p.is_custom() && p.label == label) {
            return *preset;
        }
        if let Ok(value) = label.trim().parse::<f64>() {
            return ElectricityCost {
                label: "Custom",
                lkr_per_kwh: value,
            };
        }
        Self::DEFAULT
    }
}

impl PartialEq for ElectricityCost {
    fn eq(&self, other: &Self) -> bool {
        self.label == other.label
    }
}

impl Display for ElectricityCost {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.is_custom() {
            write!(f, "Custom")
        } else {
            write!(f, "{} (LKR {:.2}/kWh)", self.label, self.lkr_per_kwh)
        }
    }
}

#[cfg(test)]
mod localization_tests {
    use super::{AppLanguage, CarbonIntensity, ElectricityCost};

    #[test]
    fn sri_lanka_is_the_default_carbon_intensity() {
        assert_eq!(
            CarbonIntensity::from_label("unknown").label,
            CarbonIntensity::SRI_LANKA.label
        );
        assert!((CarbonIntensity::SRI_LANKA.g_per_kwh - 417.3).abs() < f64::EPSILON);
    }

    #[test]
    fn sri_lanka_automatic_tariff_is_the_legacy_setting_default() {
        let default = ElectricityCost::from_label("unknown");
        assert_eq!(default.label, ElectricityCost::DEFAULT.label);
        assert_eq!(default.lkr_per_kwh, 0.0);
    }

    #[test]
    fn only_english_and_sinhala_are_selectable() {
        assert_eq!(AppLanguage::all(), &[AppLanguage::English, AppLanguage::Sinhala]);
        assert_eq!(AppLanguage::from_code("FR"), AppLanguage::English);
        assert_eq!(AppLanguage::from_code("SI").to_string(), "සිංහල");
    }

    #[test]
    fn custom_lkr_cost_round_trips() {
        let custom = ElectricityCost::from_lkr_per_kwh(37.5);
        assert!(custom.is_custom());
        assert!((custom.lkr_per_kwh - 37.5).abs() < f64::EPSILON);
    }
}
