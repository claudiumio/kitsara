//! Background worker: one snapshot per second with temperatures, power, cores and processes.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};

use macmon::{Metrics, Sampler, sources::SocInfo};
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System};

use super::analysis::{SensorCatalog, normalize_cpu};
use super::chips::{CoreKind, CoreMap, MappingSource, build_core_map};
use super::pressure::PressureReader;
use super::smc::SmcReader;
use super::{ChipInfo, CoreGap, CoreReading, FanReading, PowerReading, ProcessReading, Snapshot};

pub const SAMPLE_INTERVAL: Duration = Duration::from_millis(1000);
const MAX_PROCESSES_BY_CPU: usize = 40;
const MAX_PROCESSES_BY_MEMORY: usize = 15;

/// Starts the sampler thread. Every snapshot is sent to the returned receiver and `on_sample` is
/// called right after, so the UI can wake up even when its window is hidden.
pub fn spawn(on_sample: impl Fn() + Send + 'static) -> Receiver<Snapshot> {
    let (tx, rx) = mpsc::channel();
    thread::Builder::new()
        .name("kitsara-sampler".to_string())
        .spawn(move || run_loop(tx, on_sample))
        .expect("não foi possível iniciar a thread do sampler");
    rx
}

fn run_loop(tx: Sender<Snapshot>, on_sample: impl Fn()) {
    let mut collector = Collector::new();
    loop {
        let started = Instant::now();
        let snapshot = collector.collect();
        on_sample();
        if tx.send(snapshot).is_err() {
            break;
        }
        let elapsed = started.elapsed();
        thread::sleep(SAMPLE_INTERVAL.saturating_sub(elapsed));
    }
}

pub struct Collector {
    smc: Option<SmcReader>,
    macmon: Option<Sampler>,
    pressure: PressureReader,
    sys: Option<System>,
    logical_cpus: usize,
    chip: ChipInfo,
    core_map: CoreMap,
    catalog: Option<SensorCatalog>,
    warnings: Vec<String>,
    seq: u64,
}

impl Collector {
    pub fn new() -> Self {
        let mut warnings = Vec::new();

        let pressure = PressureReader::new();

        let smc = match SmcReader::open() {
            Ok(reader) => Some(reader),
            Err(err) => {
                warnings.push(format!(
                    "SMC readings unavailable ({err}). Temperatures won't appear."
                ));
                None
            }
        };
        let available: BTreeSet<String> = smc
            .as_ref()
            .map(|r| r.keys().iter().cloned().collect())
            .unwrap_or_default();

        let macmon = match Sampler::new() {
            Ok(sampler) => Some(sampler),
            Err(err) => {
                warnings.push(format!(
                    "Power and frequency metrics unavailable ({err})."
                ));
                None
            }
        };

        let (brand, model, memory_gb, gpu_cores, tier_specs) = match macmon.as_ref() {
            Some(sampler) => chip_identity(sampler.get_soc_info()),
            None => ("Mac".to_string(), String::new(), 0, 0, Vec::new()),
        };

        let core_map = build_core_map(&brand, &tier_specs, &available);
        if core_map.source == MappingSource::None
            && !tier_specs.is_empty()
            && brand.split_whitespace().nth(1).is_some()
        {
            warnings.push("Couldn't map sensors to this chip's cores.".to_string());
        }
        let catalog = if available.is_empty() {
            None
        } else {
            Some(SensorCatalog::build(
                &available,
                &core_map,
                &brand,
                &tier_specs,
            ))
        };

        let core_gaps = core_gaps(&tier_specs, &core_map);
        let chip = ChipInfo {
            brand,
            model,
            memory_gb,
            gpu_cores,
            core_gaps,
        };

        let process_refresh = ProcessRefreshKind::nothing().with_cpu().with_memory();
        let sys = match System::new() {
            Ok(mut sys) => {
                sys.refresh_processes_specifics(ProcessesToUpdate::All, true, process_refresh);
                // sysinfo measures CPU usage between two refreshes.
                thread::sleep(sysinfo::MINIMUM_CPU_UPDATE_INTERVAL);
                sys.refresh_processes_specifics(ProcessesToUpdate::All, true, process_refresh);
                Some(sys)
            }
            Err(err) => {
                warnings.push(format!("Process list unavailable ({err})."));
                None
            }
        };

        Self {
            smc,
            macmon,
            pressure,
            sys,
            logical_cpus: thread::available_parallelism()
                .map(|n| n.get())
                .unwrap_or(1),
            chip,
            core_map,
            catalog,
            warnings,
            seq: 0,
        }
    }

    pub fn collect(&mut self) -> Snapshot {
        let started = Instant::now();
        self.seq += 1;

        let raw: BTreeMap<String, f32> = self
            .smc
            .as_mut()
            .map(|r| r.read_temps())
            .unwrap_or_default();
        let report = self
            .catalog
            .as_ref()
            .map(|catalog| catalog.evaluate(&raw, &self.core_map));

        let metrics = self
            .macmon
            .as_mut()
            .and_then(|sampler| sampler.get_metrics_now().ok());
        let pressure = self.pressure.read();
        let processes = self.collect_processes();

        let general_c = report.as_ref().and_then(|r| r.general_c);
        let cpu_c = report.as_ref().and_then(|r| r.cpu_c);
        let gpu_c = report.as_ref().and_then(|r| r.gpu_c);
        let core_temps = report
            .as_ref()
            .map(|r| r.core_temps.clone())
            .unwrap_or_default();

        let cores = self
            .core_map
            .slots
            .iter()
            .enumerate()
            .map(|(i, slot)| {
                let usage = metrics
                    .as_ref()
                    .and_then(|m| core_usage(m, slot.kind, slot.tier_index));
                CoreReading {
                    kind: slot.kind,
                    label: slot.label(),
                    temp_c: core_temps.get(i).copied().flatten(),
                    usage: usage.map(|u| u.ratio),
                    freq_mhz: usage.map(|u| u.freq_mhz),
                    keys: slot.keys.clone(),
                }
            })
            .collect();

        let (groups, sensors) = match &report {
            Some(r) => (r.groups.clone(), r.sensors.clone()),
            None => (Vec::new(), Vec::new()),
        };
        let sensor_total = sensors.len();

        Snapshot {
            seq: self.seq,
            tick_ms: started.elapsed().as_millis() as u32,
            chip: self.chip.clone(),
            general_c,
            cpu_c,
            gpu_c,
            groups,
            cores,
            sensors,
            sensor_total,
            pressure,
            power: power_reading(metrics.as_ref()),
            processes,
            process_total: self.sys.as_ref().map(|s| s.processes().len()).unwrap_or(0),
            warnings: self.warnings.clone(),
        }
    }

    fn collect_processes(&mut self) -> Vec<ProcessReading> {
        let Some(sys) = self.sys.as_mut() else {
            return Vec::new();
        };
        let refresh = ProcessRefreshKind::nothing().with_cpu().with_memory();
        sys.refresh_processes_specifics(ProcessesToUpdate::All, true, refresh);
        let mut rows: Vec<ProcessReading> = sys
            .processes()
            .values()
            .filter(|p| p.pid().as_u32() != std::process::id())
            .map(|p| ProcessReading {
                pid: p.pid().as_u32(),
                name: p.name().to_string_lossy().into_owned(),
                cpu_pct: normalize_cpu(p.cpu_usage(), self.logical_cpus),
                memory_bytes: p.memory(),
            })
            .collect();
        // Keep the heaviest apps in CPU and in memory, so both sort orders in the UI are honest.
        let mut keep: BTreeSet<u32> = BTreeSet::new();
        rows.sort_by(|a, b| {
            b.cpu_pct
                .total_cmp(&a.cpu_pct)
                .then_with(|| b.memory_bytes.cmp(&a.memory_bytes))
        });
        keep.extend(rows.iter().take(MAX_PROCESSES_BY_CPU).map(|r| r.pid));
        rows.sort_by(|a, b| {
            b.memory_bytes
                .cmp(&a.memory_bytes)
                .then_with(|| b.cpu_pct.total_cmp(&a.cpu_pct))
        });
        keep.extend(rows.iter().take(MAX_PROCESSES_BY_MEMORY).map(|r| r.pid));
        rows.retain(|r| keep.contains(&r.pid));
        rows.sort_by(|a, b| {
            b.cpu_pct
                .total_cmp(&a.cpu_pct)
                .then_with(|| b.memory_bytes.cmp(&a.memory_bytes))
        });
        rows
    }
}

impl Default for Collector {
    fn default() -> Self {
        Self::new()
    }
}

fn chip_identity(soc: &SocInfo) -> (String, String, u16, u8, Vec<(String, usize)>) {
    let tiers = soc
        .cpu_tiers
        .iter()
        .map(|t| (t.label.clone(), t.cores as usize))
        .collect();
    (
        soc.chip_name.clone(),
        soc.mac_model.clone(),
        soc.memory_gb,
        soc.gpu_cores,
        tiers,
    )
}

fn core_gaps(tiers: &[(String, usize)], core_map: &CoreMap) -> Vec<CoreGap> {
    tiers
        .iter()
        .filter_map(|(label, count)| {
            let kind = CoreKind::from_tier_label(label);
            if kind == CoreKind::Unknown || *count == 0 {
                return None;
            }
            let mapped = core_map.slots.iter().filter(|s| s.kind == kind).count();
            (mapped < *count).then_some(CoreGap {
                kind,
                cores: *count,
                mapped,
            })
        })
        .collect()
}

fn core_usage(metrics: &Metrics, kind: CoreKind, tier_index: usize) -> Option<CoreUsage> {
    let label = match kind {
        CoreKind::Performance => "P",
        CoreKind::Efficiency => "E",
        CoreKind::Super => "S",
        CoreKind::Unknown => return None,
    };
    let tier = metrics.cpu_tiers.iter().find(|t| t.label == label)?;
    let core = tier.cores.get(tier_index)?;
    // Scaled ratio weights usage by clock speed, so an idle core parked at 600 MHz reads near zero
    // instead of "active" just because it is awake.
    Some(CoreUsage {
        ratio: core.scaled_ratio.clamp(0.0, 1.0),
        freq_mhz: core.freq_mhz,
    })
}

#[derive(Clone, Copy)]
struct CoreUsage {
    ratio: f32,
    freq_mhz: u32,
}

fn power_reading(metrics: Option<&Metrics>) -> PowerReading {
    let Some(m) = metrics else {
        return PowerReading {
            battery_charging: false,
            ..Default::default()
        };
    };
    let tier_freq = |label: &str| {
        m.cpu_tiers
            .iter()
            .find(|t| t.label == label)
            .map(|t| t.freq_mhz)
            .filter(|f| *f > 0)
    };
    PowerReading {
        cpu_w: m.cpu_power,
        gpu_w: m.gpu_power,
        ane_w: m.ane_power,
        ram_w: m.ram_power,
        chip_w: m.chip_power,
        sys_w: m.sys_power,
        display_w: m.display_power,
        dc_in_w: m.dc_in_power,
        cpu_usage: m.cpu_scaled_ratio.clamp(0.0, 1.0),
        gpu_usage: m.gpu_scaled_ratio.clamp(0.0, 1.0),
        cpu_freq_mhz: m.cpu_tiers.iter().map(|t| t.freq_mhz).max().unwrap_or(0),
        gpu_freq_mhz: m.gpu_freq_mhz,
        perf_freq_mhz: tier_freq("P"),
        eff_freq_mhz: tier_freq("E"),
        super_freq_mhz: tier_freq("S"),
        mem_used: m.memory.ram_usage,
        mem_total: m.memory.ram_total,
        swap_used: m.memory.swap_usage,
        mem_pressure_pct: m.memory.pressure_percent.map(|p| p as f32),
        fans: m
            .fans
            .iter()
            .map(|f| FanReading {
                name: f.name.clone(),
                rpm: f.rpm,
                max_rpm: f.max_rpm,
            })
            .collect(),
        battery_percent: m.battery_percent,
        battery_charging: m.battery_charging.unwrap_or(false),
        battery_plugged: m.battery_plugged,
    }
}
