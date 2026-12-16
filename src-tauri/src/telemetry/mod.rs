use serde::Serialize;

pub mod analysis;
pub mod chips;
pub mod labels;
pub mod pressure;
pub mod sampler;
pub mod smc;

pub use chips::CoreKind;

/// Temperature where the app starts warning. Apple Silicon idles around 40-60 °C, holds 80-95 °C
/// under sustained load and throttles before the die reaches roughly 100-105 °C.
pub const ATENCAO_C: f32 = 80.0;
pub const QUENTE_C: f32 = 90.0;
pub const CRITICO_C: f32 = 100.0;
/// A status only comes down after the temperature drops this much below the edge it crossed.
pub const HYSTERESIS_C: f32 = 1.5;
/// Below this temperature the macOS pressure level is ignored for the status. A MacBook Air M2
/// reports "Heavy" at idle around 60 °C, so pressure alone cannot mean the Mac is too hot.
pub const PRESSURE_FLOOR_C: f32 = 70.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub enum ThermalPressure {
    Nominal,
    Moderate,
    Heavy,
    Trapping,
    Sleeping,
    Unknown,
}

impl ThermalPressure {
    /// macOS reports the thermal pressure level as an integer notification state.
    pub fn from_level(level: i64) -> Self {
        match level {
            0 => Self::Nominal,
            1 => Self::Moderate,
            2 => Self::Heavy,
            3 => Self::Trapping,
            4 => Self::Sleeping,
            _ => Self::Unknown,
        }
    }

    pub fn label_pt(self) -> &'static str {
        match self {
            Self::Nominal => "Nominal",
            Self::Moderate => "Moderate",
            Self::Heavy => "High",
            Self::Trapping => "Critical",
            Self::Sleeping => "Sleeping",
            Self::Unknown => "Unavailable",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub enum ThermalStatus {
    Normal,
    Atencao,
    Quente,
    Critico,
}

impl ThermalStatus {
    pub fn from_temp(temp_c: f32) -> Self {
        if temp_c >= CRITICO_C {
            Self::Critico
        } else if temp_c >= QUENTE_C {
            Self::Quente
        } else if temp_c >= ATENCAO_C {
            Self::Atencao
        } else {
            Self::Normal
        }
    }

    pub fn from_pressure(pressure: ThermalPressure) -> Self {
        match pressure {
            ThermalPressure::Moderate => Self::Atencao,
            ThermalPressure::Heavy => Self::Quente,
            ThermalPressure::Trapping => Self::Critico,
            _ => Self::Normal,
        }
    }

    /// Next status for this sample. Rising heat raises the level at once, and macOS thermal pressure
    /// can raise it further once the Mac is already warm. Coming down needs the temperature to sit
    /// clearly below the boundary, so the badge and the menu bar do not flicker around 80, 90 or
    /// 100 °C.
    pub fn classify(previous: Self, temp_c: Option<f32>, pressure: ThermalPressure) -> Self {
        let Some(temp) = temp_c else {
            return Self::Normal;
        };
        let mut level = previous;
        if temp >= CRITICO_C {
            level = Self::Critico;
        } else if temp >= QUENTE_C {
            level = level.max(Self::Quente);
        } else if temp >= ATENCAO_C {
            level = level.max(Self::Atencao);
        }
        while level > Self::Normal && temp < level.lower_edge() - HYSTERESIS_C {
            level = level.previous();
        }
        // Pressure is a live signal from macOS, not a temperature, so hysteresis does not apply
        // to it. It only counts once the Mac is warm, otherwise a cool idle machine reports High.
        if temp >= PRESSURE_FLOOR_C {
            level = level.max(Self::from_pressure(pressure));
        }
        level
    }

    fn lower_edge(self) -> f32 {
        match self {
            Self::Normal => 0.0,
            Self::Atencao => ATENCAO_C,
            Self::Quente => QUENTE_C,
            Self::Critico => CRITICO_C,
        }
    }

    fn previous(self) -> Self {
        match self {
            Self::Normal => Self::Normal,
            Self::Atencao => Self::Normal,
            Self::Quente => Self::Atencao,
            Self::Critico => Self::Quente,
        }
    }

    pub fn label_pt(self) -> &'static str {
        match self {
            Self::Normal => "Normal",
            Self::Atencao => "Warm",
            Self::Quente => "Hot",
            Self::Critico => "Critical",
        }
    }

    pub fn advice_pt(self) -> &'static str {
        match self {
            Self::Normal => "Safe range. Nothing to do right now.",
            Self::Atencao => "Warming up. If it keeps climbing, quit apps you aren't using.",
            Self::Quente => "Near the limit. Your Mac may slow down to protect itself.",
            Self::Critico => {
                "Dangerous temperature. Quit the heaviest apps and let your Mac cool down."
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum SensorGroup {
    Cpu,
    Gpu,
    Ssd,
    Battery,
    Board,
    Other,
}

impl SensorGroup {
    pub const ALL: [SensorGroup; 6] = [
        Self::Cpu,
        Self::Gpu,
        Self::Ssd,
        Self::Battery,
        Self::Board,
        Self::Other,
    ];

    pub fn title_pt(self) -> &'static str {
        match self {
            Self::Cpu => "Processor",
            Self::Gpu => "GPU",
            Self::Ssd => "SSD and storage",
            Self::Battery => "Battery",
            Self::Board => "Board and power",
            Self::Other => "Other",
        }
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CoreReading {
    pub kind: CoreKind,
    pub label: String,
    pub temp_c: Option<f32>,
    pub usage: Option<f32>,
    pub freq_mhz: Option<u32>,
    pub keys: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SensorReading {
    pub key: String,
    pub temp_c: f32,
    pub label: Option<&'static str>,
    pub group: SensorGroup,
    pub core_label: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupTemp {
    pub group: SensorGroup,
    pub avg_c: Option<f32>,
    pub max_c: Option<f32>,
    pub hottest_key: Option<String>,
    pub count: usize,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FanReading {
    pub name: String,
    pub rpm: u32,
    pub max_rpm: Option<u32>,
}

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PowerReading {
    pub cpu_w: f32,
    pub gpu_w: f32,
    pub ane_w: f32,
    pub ram_w: f32,
    pub chip_w: f32,
    pub sys_w: f32,
    pub display_w: Option<f32>,
    pub dc_in_w: Option<f32>,
    pub cpu_usage: f32,
    pub gpu_usage: f32,
    pub cpu_freq_mhz: u32,
    pub gpu_freq_mhz: u32,
    pub perf_freq_mhz: Option<u32>,
    pub eff_freq_mhz: Option<u32>,
    pub super_freq_mhz: Option<u32>,
    pub mem_used: u64,
    pub mem_total: u64,
    pub swap_used: u64,
    /// Memory pressure percent as Activity Monitor shows it.
    pub mem_pressure_pct: Option<f32>,
    pub fans: Vec<FanReading>,
    pub battery_percent: Option<u8>,
    pub battery_charging: bool,
    pub battery_plugged: Option<bool>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CoreGap {
    pub kind: CoreKind,
    /// Cores the chip has in this tier.
    pub cores: usize,
    /// Cores whose temperature sensor was found.
    pub mapped: usize,
}

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChipInfo {
    pub brand: String,
    pub model: String,
    pub memory_gb: u16,
    pub gpu_cores: u8,
    pub core_gaps: Vec<CoreGap>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProcessReading {
    pub pid: u32,
    pub name: String,
    /// Share of the whole machine, 0-100 (all cores busy = 100).
    pub cpu_pct: f32,
    pub memory_bytes: u64,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub seq: u64,
    pub tick_ms: u32,
    pub chip: ChipInfo,
    pub general_c: Option<f32>,
    pub cpu_c: Option<f32>,
    pub gpu_c: Option<f32>,
    pub groups: Vec<GroupTemp>,
    pub cores: Vec<CoreReading>,
    pub sensors: Vec<SensorReading>,
    pub sensor_total: usize,
    pub pressure: ThermalPressure,
    pub power: PowerReading,
    pub processes: Vec<ProcessReading>,
    pub process_total: usize,
    pub warnings: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thresholds_map_temperature_to_status() {
        assert_eq!(ThermalStatus::from_temp(45.0), ThermalStatus::Normal);
        assert_eq!(ThermalStatus::from_temp(79.9), ThermalStatus::Normal);
        assert_eq!(ThermalStatus::from_temp(80.0), ThermalStatus::Atencao);
        assert_eq!(ThermalStatus::from_temp(89.9), ThermalStatus::Atencao);
        assert_eq!(ThermalStatus::from_temp(90.0), ThermalStatus::Quente);
        assert_eq!(ThermalStatus::from_temp(99.9), ThermalStatus::Quente);
        assert_eq!(ThermalStatus::from_temp(100.0), ThermalStatus::Critico);
        assert_eq!(ThermalStatus::from_temp(112.0), ThermalStatus::Critico);
    }

    #[test]
    fn missing_temperature_counts_as_normal() {
        assert_eq!(
            ThermalStatus::classify(ThermalStatus::Normal, None, ThermalPressure::Unknown),
            ThermalStatus::Normal
        );
    }

    #[test]
    fn status_does_not_flicker_around_a_boundary() {
        let up =
            ThermalStatus::classify(ThermalStatus::Normal, Some(80.2), ThermalPressure::Nominal);
        assert_eq!(up, ThermalStatus::Atencao);
        assert_eq!(
            ThermalStatus::classify(up, Some(79.3), ThermalPressure::Nominal),
            ThermalStatus::Atencao
        );
        assert_eq!(
            ThermalStatus::classify(up, Some(78.4), ThermalPressure::Nominal),
            ThermalStatus::Normal
        );
    }

    #[test]
    fn status_drops_one_level_at_a_time() {
        let critical =
            ThermalStatus::classify(ThermalStatus::Normal, Some(101.0), ThermalPressure::Nominal);
        assert_eq!(critical, ThermalStatus::Critico);
        assert_eq!(
            ThermalStatus::classify(critical, Some(96.0), ThermalPressure::Nominal),
            ThermalStatus::Quente
        );
        assert_eq!(
            ThermalStatus::classify(ThermalStatus::Quente, Some(84.0), ThermalPressure::Nominal),
            ThermalStatus::Atencao
        );
    }

    #[test]
    fn cool_mac_stays_normal_even_when_macos_reports_high_pressure() {
        for pressure in [
            ThermalPressure::Moderate,
            ThermalPressure::Heavy,
            ThermalPressure::Trapping,
            ThermalPressure::Sleeping,
            ThermalPressure::Unknown,
        ] {
            assert_eq!(
                ThermalStatus::classify(ThermalStatus::Normal, Some(62.0), pressure),
                ThermalStatus::Normal
            );
        }
    }

    #[test]
    fn macos_thermal_pressure_can_raise_the_warning_once_the_mac_is_warm() {
        assert_eq!(
            ThermalStatus::classify(ThermalStatus::Normal, Some(76.0), ThermalPressure::Moderate),
            ThermalStatus::Atencao
        );
        assert_eq!(
            ThermalStatus::classify(ThermalStatus::Normal, Some(76.0), ThermalPressure::Heavy),
            ThermalStatus::Quente
        );
        assert_eq!(
            ThermalStatus::classify(ThermalStatus::Normal, Some(76.0), ThermalPressure::Trapping),
            ThermalStatus::Critico
        );
        assert_eq!(
            ThermalStatus::classify(ThermalStatus::Normal, Some(76.0), ThermalPressure::Sleeping),
            ThermalStatus::Normal
        );
    }

    #[test]
    fn pressure_does_not_hold_a_status_up_below_the_floor() {
        // 69 °C is below the floor, so macOS pressure must not keep the previous critical status.
        assert_eq!(
            ThermalStatus::classify(
                ThermalStatus::Critico,
                Some(69.0),
                ThermalPressure::Trapping
            ),
            ThermalStatus::Normal
        );
    }

    #[test]
    fn notification_levels_match_macos_order() {
        assert_eq!(ThermalPressure::from_level(0), ThermalPressure::Nominal);
        assert_eq!(ThermalPressure::from_level(1), ThermalPressure::Moderate);
        assert_eq!(ThermalPressure::from_level(2), ThermalPressure::Heavy);
        assert_eq!(ThermalPressure::from_level(3), ThermalPressure::Trapping);
        assert_eq!(ThermalPressure::from_level(4), ThermalPressure::Sleeping);
        assert_eq!(ThermalPressure::from_level(99), ThermalPressure::Unknown);
    }
}
