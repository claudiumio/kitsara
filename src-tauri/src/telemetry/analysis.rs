//! Turns raw SMC key readings into what the app shows: the headline temperature, one value per
//! core, component groups and the labelled sensor list.

use std::collections::{BTreeMap, BTreeSet};

use super::chips::{CoreMap, family_for_brand, gpu_keys};
use super::labels::describe;
use super::{GroupTemp, SensorGroup, SensorReading};

#[derive(Clone, Debug)]
pub struct SensorMeta {
    pub key: String,
    pub label: Option<&'static str>,
    pub group: SensorGroup,
    /// Index into `CoreMap::slots` when this sensor belongs to a core.
    pub core_slot: Option<usize>,
}

#[derive(Clone, Debug)]
pub struct SensorCatalog {
    pub metas: Vec<SensorMeta>,
    pub platforms: Vec<&'static str>,
    pub gpu_keys: BTreeSet<String>,
}

#[derive(Clone, Debug)]
pub struct TempReport {
    pub general_c: Option<f32>,
    pub cpu_c: Option<f32>,
    pub gpu_c: Option<f32>,
    pub core_temps: Vec<Option<f32>>,
    pub groups: Vec<GroupTemp>,
    pub sensors: Vec<SensorReading>,
}

impl SensorCatalog {
    pub fn build(
        keys: &BTreeSet<String>,
        core_map: &CoreMap,
        brand: &str,
        tiers: &[(String, usize)],
    ) -> Self {
        let platforms = platform_candidates(brand, tiers);
        let gpu = gpu_keys(keys, core_map.family);
        let gpu_set: BTreeSet<String> = gpu.iter().cloned().collect();

        let mut metas = Vec::with_capacity(keys.len());
        for key in keys {
            let label = describe(key, &platforms);
            let core_slot = core_map
                .slots
                .iter()
                .position(|slot| slot.keys.iter().any(|k| k == key));
            let group = classify(key, label, &gpu_set, core_slot.is_some());
            metas.push(SensorMeta {
                key: key.clone(),
                label,
                group,
                core_slot,
            });
        }
        metas.sort_by(|a, b| {
            group_rank(a.group)
                .cmp(&group_rank(b.group))
                .then_with(|| a.key.cmp(&b.key))
        });

        Self {
            metas,
            platforms,
            gpu_keys: gpu_set,
        }
    }

    pub fn evaluate(&self, raw: &BTreeMap<String, f32>, core_map: &CoreMap) -> TempReport {
        let mut core_temps = Vec::with_capacity(core_map.slots.len());
        for slot in &core_map.slots {
            core_temps.push(mean_of(
                slot.keys.iter().filter_map(|k| raw.get(k).copied()),
            ));
        }

        let mut cpu_from_cores = mean_of(core_temps.iter().flatten().copied());
        if cpu_from_cores.is_none() {
            cpu_from_cores = mean_of(
                self.metas
                    .iter()
                    .filter(|m| m.group == SensorGroup::Cpu)
                    .filter_map(|m| raw.get(&m.key).copied()),
            );
        }
        let gpu_c = mean_of(
            self.metas
                .iter()
                .filter(|m| m.group == SensorGroup::Gpu)
                .filter_map(|m| raw.get(&m.key).copied()),
        );
        let general_c = match (cpu_from_cores, gpu_c) {
            (Some(a), Some(b)) => Some(a.max(b)),
            (a, b) => a.or(b),
        };

        let mut acc: BTreeMap<u8, GroupAcc> = BTreeMap::new();
        let mut sensors = Vec::new();
        for meta in &self.metas {
            let Some(&temp) = raw.get(&meta.key) else {
                continue;
            };
            let entry = acc.entry(group_rank(meta.group)).or_default();
            entry.sum += temp;
            entry.count += 1;
            if entry.max.is_none_or(|m| temp > m) {
                entry.max = Some(temp);
                entry.hottest = Some(meta.key.clone());
            }
            sensors.push(SensorReading {
                key: meta.key.clone(),
                temp_c: temp,
                label: meta.label,
                group: meta.group,
                core_label: meta.core_slot.map(|i| core_map.slots[i].label()),
            });
        }

        let groups = SensorGroup::ALL
            .iter()
            .map(|&group| {
                let a = acc.get(&group_rank(group)).cloned().unwrap_or_default();
                GroupTemp {
                    group,
                    avg_c: (a.count > 0).then(|| a.sum / a.count as f32),
                    max_c: a.max,
                    hottest_key: a.hottest,
                    count: a.count,
                }
            })
            .collect();

        TempReport {
            general_c,
            cpu_c: cpu_from_cores,
            gpu_c,
            core_temps,
            groups,
            sensors,
        }
    }
}

#[derive(Clone, Default)]
struct GroupAcc {
    sum: f32,
    count: usize,
    max: Option<f32>,
    hottest: Option<String>,
}

pub fn mean_of(values: impl Iterator<Item = f32>) -> Option<f32> {
    let (sum, count) = values.fold((0.0f32, 0usize), |(s, c), v| (s + v, c + 1));
    (count > 0).then(|| sum / count as f32)
}

/// Share of the whole machine, 0-100, from sysinfo's per-core reading (100 = one core saturated).
pub fn normalize_cpu(raw_percent: f32, logical_cpus: usize) -> f32 {
    if !raw_percent.is_finite() || raw_percent <= 0.0 {
        return 0.0;
    }
    (raw_percent / logical_cpus.max(1) as f32).min(100.0)
}

fn group_rank(group: SensorGroup) -> u8 {
    match group {
        SensorGroup::Cpu => 0,
        SensorGroup::Gpu => 1,
        SensorGroup::Ssd => 2,
        SensorGroup::Battery => 3,
        SensorGroup::Board => 4,
        SensorGroup::Other => 5,
    }
}

fn classify(
    key: &str,
    label: Option<&str>,
    gpu_keys: &BTreeSet<String>,
    is_core: bool,
) -> SensorGroup {
    if is_core {
        return SensorGroup::Cpu;
    }
    if gpu_keys.contains(key) {
        return SensorGroup::Gpu;
    }
    let lower = label.unwrap_or("").to_ascii_lowercase();
    if key.starts_with("Ts")
        || key == "TH0x"
        || key == "TH0T"
        || lower.contains("ssd")
        || lower.contains("nand")
    {
        return SensorGroup::Ssd;
    }
    if key.starts_with("TB") || lower.contains("battery") || lower.contains("gas gauge") {
        return SensorGroup::Battery;
    }
    if key.starts_with("Tp")
        || key.starts_with("Te")
        || key.starts_with("Tf")
        || key.starts_with("TCM")
        || key == "TCHP"
    {
        return SensorGroup::Cpu;
    }
    if label.is_some() {
        return SensorGroup::Board;
    }
    let prefix: String = key.chars().take(2).collect();
    match prefix.as_str() {
        "TP" | "TR" | "TW" | "TV" | "TI" | "TS" | "TD" | "TH" | "Ta" | "Tm" => SensorGroup::Board,
        _ => SensorGroup::Other,
    }
}

fn base_platform(family: &str) -> Option<&'static str> {
    match family {
        "M1" => Some("M1 Base"),
        "M2" => Some("M2 Base"),
        "M3" => Some("M3 Base"),
        "M4" => Some("M4 Base"),
        "M5" => Some("M5 Base"),
        _ => None,
    }
}

pub fn platform_candidates(brand: &str, tiers: &[(String, usize)]) -> Vec<&'static str> {
    let Some(family) = family_for_brand(brand) else {
        return vec!["Apple", "All"];
    };
    let perf_total: usize = tiers
        .iter()
        .filter(|(l, _)| l == "P")
        .map(|(_, n)| *n)
        .sum();
    let mut out = Vec::new();
    if perf_total <= family.base_max_perf
        && let Some(base) = base_platform(family.name)
    {
        out.push(base);
    }
    out.push(family.name);
    out.push("Apple");
    out.push("All");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::telemetry::chips::build_core_map;
    use std::collections::BTreeMap;

    fn m2_fixture() -> (BTreeSet<String>, BTreeMap<String, f32>, CoreMap) {
        let mut keys = BTreeSet::new();
        let mut raw = BTreeMap::new();
        // P1: 60/62/64, P2: 56/58/60. E1..E4 (triples) around 50. GPU pair at 70 and 72.
        for (i, v) in [60.0, 62.0, 64.0, 56.0, 58.0, 60.0].iter().enumerate() {
            let code = [0x00u8, 0x01, 0x02, 0x04, 0x05, 0x06][i];
            let key = format!("Tp{code:02X}");
            keys.insert(key.clone());
            raw.insert(key, *v);
        }
        for (i, v) in [
            49.0, 50.0, 51.0, 52.0, 53.0, 54.0, 47.0, 48.0, 49.0, 50.0, 51.0, 52.0,
        ]
        .iter()
        .enumerate()
        {
            let key = [
                "Tp0e", "Tp0f", "Tp0g", "Tp0i", "Tp0j", "Tp0k", "Tp0m", "Tp0n", "Tp0o", "Tp0q",
                "Tp0r", "Tp0s",
            ][i];
            keys.insert(key.to_string());
            raw.insert(key.to_string(), *v);
        }
        for (k, v) in [
            ("Tg0e", 70.0f32),
            ("Tg0f", 72.0),
            ("TCMz", 66.0),
            ("Ts0K", 45.0),
            ("Ts0L", 47.0),
            ("TB0T", 30.0),
            ("TPD0", 58.0),
            ("TZ0P", 41.0),
        ] {
            keys.insert(k.to_string());
            raw.insert(k.to_string(), v);
        }
        let tiers = vec![("E".to_string(), 4usize), ("P".to_string(), 4usize)];
        let map = build_core_map("Apple M2", &tiers, &keys);
        (keys, raw, map)
    }

    #[test]
    fn headline_is_the_hottest_of_cpu_and_gpu_while_cpu_is_the_mean_of_cores() {
        let (keys, raw, map) = m2_fixture();
        let catalog =
            SensorCatalog::build(&keys, &map, "Apple M2", &[("E".into(), 4), ("P".into(), 4)]);
        let report = catalog.evaluate(&raw, &map);

        // P1 = 62, P2 = 58, E1 = 50, E2 = 51, E3 = 50, E4 = 51 -> mean 53.67
        let cpu = report.cpu_c.unwrap();
        assert!(
            (cpu - (62.0 + 58.0 + 50.0 + 51.0 + 50.0 + 51.0) / 6.0).abs() < 0.001,
            "cpu={cpu}"
        );
        // Slots follow macmon's tier order: efficiency cores first, then performance cores.
        assert_eq!(report.core_temps[0], Some(50.0));
        assert_eq!(report.core_temps[4], Some(62.0));
        assert_eq!(report.core_temps[5], Some(58.0));
        assert_eq!(report.gpu_c, Some(71.0));
        assert_eq!(
            report.general_c,
            Some(71.0),
            "GPU hotter than CPU wins the headline"
        );
    }

    #[test]
    fn groups_collect_average_max_and_hottest_key() {
        let (keys, raw, map) = m2_fixture();
        let catalog =
            SensorCatalog::build(&keys, &map, "Apple M2", &[("E".into(), 4), ("P".into(), 4)]);
        let report = catalog.evaluate(&raw, &map);
        let ssd = report
            .groups
            .iter()
            .find(|g| g.group == SensorGroup::Ssd)
            .unwrap();
        assert_eq!(ssd.count, 2);
        assert_eq!(ssd.avg_c, Some(46.0));
        assert_eq!(ssd.max_c, Some(47.0));
        assert_eq!(ssd.hottest_key.as_deref(), Some("Ts0L"));
        let battery = report
            .groups
            .iter()
            .find(|g| g.group == SensorGroup::Battery)
            .unwrap();
        assert_eq!(battery.avg_c, Some(30.0));
    }

    #[test]
    fn sensor_rows_carry_labels_and_core_names() {
        let (keys, raw, map) = m2_fixture();
        let catalog =
            SensorCatalog::build(&keys, &map, "Apple M2", &[("E".into(), 4), ("P".into(), 4)]);
        let report = catalog.evaluate(&raw, &map);
        let p1 = report.sensors.iter().find(|s| s.key == "Tp00").unwrap();
        assert_eq!(p1.core_label.as_deref(), Some("P1"));
        assert_eq!(p1.label, Some("CPU Performance Core 1"));
        assert_eq!(p1.group, SensorGroup::Cpu);
        let die = report.sensors.iter().find(|s| s.key == "TCMz").unwrap();
        assert_eq!(die.label, Some("CPU Die Max"));
        assert_eq!(die.group, SensorGroup::Cpu);
        let ssd = report.sensors.iter().find(|s| s.key == "Ts0K").unwrap();
        assert_eq!(ssd.group, SensorGroup::Ssd);
        assert_eq!(ssd.label, Some("SSD 1"));
    }

    #[test]
    fn a_core_drops_out_when_one_of_its_sensors_stops_answering() {
        let (keys, mut raw, map) = m2_fixture();
        raw.remove("Tp00");
        let catalog =
            SensorCatalog::build(&keys, &map, "Apple M2", &[("E".into(), 4), ("P".into(), 4)]);
        let report = catalog.evaluate(&raw, &map);
        // P1 keeps the mean of the two remaining sensors: (62 + 64) / 2 = 63
        let p1 = report.sensors.iter().find(|s| s.key == "Tp01").unwrap();
        assert_eq!(p1.temp_c, 62.0);
        assert_eq!(report.core_temps[4], Some(63.0));
        assert!(report.core_temps.iter().all(|t| t.is_some()));
    }

    #[test]
    fn cpu_usage_is_reported_as_share_of_the_whole_machine() {
        assert_eq!(normalize_cpu(200.0, 8), 25.0);
        assert_eq!(normalize_cpu(50.0, 8), 6.25);
        assert_eq!(normalize_cpu(-3.0, 8), 0.0);
        assert_eq!(normalize_cpu(900.0, 8), 100.0);
        assert_eq!(normalize_cpu(10.0, 0), 10.0);
    }

    #[test]
    fn platform_prefers_the_base_variant_for_base_chips() {
        assert_eq!(
            platform_candidates("Apple M2", &[("E".into(), 4), ("P".into(), 4)]),
            ["M2 Base", "M2", "Apple", "All"]
        );
        assert_eq!(
            platform_candidates("Apple M2 Pro", &[("E".into(), 4), ("P".into(), 8)]),
            ["M2", "Apple", "All"]
        );
        assert_eq!(platform_candidates("Apple M9", &[]), ["Apple", "All"]);
    }
}
