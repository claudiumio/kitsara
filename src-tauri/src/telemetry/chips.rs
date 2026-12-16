//! Maps each CPU core reported by macmon to the SMC temperature sensors that sit next to it.
//!
//! Apple Silicon has no documented per-core thermal diode. The community mapping used here
//! (exelban/stats, MIT) lists the die sensors the SMC exposes for each core, chip by chip.
//! Unknown chips fall back to grouping the SMC keys by their address layout.

use std::collections::BTreeSet;

pub type CoreKeys = &'static [&'static str];

#[derive(Debug)]
pub struct ChipFamily {
    pub name: &'static str,
    /// A chip is the base variant when it has this many performance-tier cores or fewer.
    pub base_max_perf: usize,
    pub base_perf: &'static [CoreKeys],
    pub base_eff: &'static [CoreKeys],
    pub pro_perf: &'static [CoreKeys],
    pub pro_eff: &'static [CoreKeys],
    /// M5 and M6 report a "super" tier (`S`); M6 also reports a middle "performance" tier (`P`).
    pub super_cores: &'static [CoreKeys],
    pub mid_perf: &'static [CoreKeys],
    pub gpu: &'static [&'static str],
}

static M1_PERF: &[CoreKeys] = &[
    &["Tp01"],
    &["Tp05"],
    &["Tp0D"],
    &["Tp0H"],
    &["Tp0L"],
    &["Tp0P"],
    &["Tp0X"],
    &["Tp0b"],
];
static M1_EFF: &[CoreKeys] = &[&["Tp09"], &["Tp0T"]];

static M2_BASE_PERF: &[CoreKeys] = &[
    &["Tp00", "Tp01", "Tp02"],
    &["Tp04", "Tp05", "Tp06"],
    &["Tp08", "Tp09", "Tp0A"],
    &["Tp0C", "Tp0D", "Tp0E"],
];
static M2_BASE_EFF: &[CoreKeys] = &[
    &["Tp0e", "Tp0f", "Tp0g"],
    &["Tp0i", "Tp0j", "Tp0k"],
    &["Tp0m", "Tp0n", "Tp0o"],
    &["Tp0q", "Tp0r", "Tp0s"],
];
static M2_PRO_PERF: &[CoreKeys] = &[
    &["Tp00", "Tp01", "Tp02"],
    &["Tp04", "Tp05", "Tp06"],
    &["Tp08", "Tp09", "Tp0A"],
    &["Tp0C", "Tp0D", "Tp0E"],
    &["Tp0W", "Tp0X", "Tp0Y"],
    &["Tp0a", "Tp0b", "Tp0c"],
    &["Tp0e", "Tp0f", "Tp0g"],
    &["Tp0i", "Tp0j", "Tp0k"],
];
static M2_PRO_EFF: &[CoreKeys] = &[&["Tp1h"], &["Tp1t"], &["Tp1p"], &["Tp1l"]];

static M3_PERF: &[CoreKeys] = &[
    &["Tf04"],
    &["Tf09"],
    &["Tf0A"],
    &["Tf0B"],
    &["Tf0D"],
    &["Tf0E"],
    &["Tf44"],
    &["Tf49"],
    &["Tf4A"],
    &["Tf4B"],
    &["Tf4D"],
    &["Tf4E"],
];
static M3_EFF: &[CoreKeys] = &[&["Te05"], &["Te0L"], &["Te0P"], &["Te0S"]];

static M4_PERF: &[CoreKeys] = &[
    &["Tp01"],
    &["Tp05"],
    &["Tp09"],
    &["Tp0D"],
    &["Tp0V"],
    &["Tp0Y"],
    &["Tp0b"],
    &["Tp0e"],
];
static M4_EFF: &[CoreKeys] = &[&["Te05"], &["Te0S"], &["Te09"], &["Te0H"]];

static M5_SUPER: &[CoreKeys] = &[
    &["Tp00"],
    &["Tp04"],
    &["Tp08"],
    &["Tp0C"],
    &["Tp0G"],
    &["Tp0K"],
];
static M5_PERF: &[CoreKeys] = &[
    &["Tp0O"],
    &["Tp0R"],
    &["Tp0U"],
    &["Tp0X"],
    &["Tp0a"],
    &["Tp0d"],
    &["Tp0g"],
    &["Tp0j"],
    &["Tp0m"],
    &["Tp0p"],
    &["Tp0u"],
    &["Tp0y"],
];

static M6_SUPER: &[CoreKeys] = &[&["Tp0j"], &["Tp0g"], &["Tp09"], &["Tp07"]];
static M6_PERF: &[CoreKeys] = &[
    &["Tp0m"],
    &["Tp0L"],
    &["Tp0I"],
    &["Tp0d"],
    &["Tp0E"],
    &["Tp0G"],
    &["Tp0b"],
    &["Tp05"],
];
static M6_EFF: &[CoreKeys] = &[
    &["Te07"],
    &["Te08"],
    &["Te09"],
    &["Te0c"],
    &["Te0h"],
    &["Te0i"],
];

pub static CHIP_FAMILIES: &[ChipFamily] = &[
    ChipFamily {
        name: "M1",
        base_max_perf: 4,
        base_perf: M1_PERF,
        base_eff: M1_EFF,
        pro_perf: M1_PERF,
        pro_eff: M1_EFF,
        super_cores: &[],
        mid_perf: &[],
        gpu: &["Tg05", "Tg0D", "Tg0L", "Tg0T"],
    },
    ChipFamily {
        name: "M2",
        base_max_perf: 4,
        base_perf: M2_BASE_PERF,
        base_eff: M2_BASE_EFF,
        pro_perf: M2_PRO_PERF,
        pro_eff: M2_PRO_EFF,
        super_cores: &[],
        mid_perf: &[],
        gpu: &["Tg0f", "Tg0j"],
    },
    ChipFamily {
        name: "M3",
        base_max_perf: 4,
        base_perf: &[&["Tf04"], &["Tf09"], &["Tf0A"], &["Tf0B"]],
        base_eff: M3_EFF,
        pro_perf: M3_PERF,
        pro_eff: M3_EFF,
        super_cores: &[],
        mid_perf: &[],
        gpu: &[
            "Tf14", "Tf18", "Tf19", "Tf1A", "Tf24", "Tf28", "Tf29", "Tf2A",
        ],
    },
    ChipFamily {
        name: "M4",
        base_max_perf: 4,
        base_perf: &[&["Tp01"], &["Tp05"], &["Tp09"], &["Tp0D"]],
        base_eff: M4_EFF,
        pro_perf: M4_PERF,
        pro_eff: M4_EFF,
        super_cores: &[],
        mid_perf: &[],
        gpu: &[
            "Tg0G", "Tg0H", "Tg0K", "Tg0L", "Tg0d", "Tg0e", "Tg0j", "Tg0k",
        ],
    },
    ChipFamily {
        name: "M5",
        base_max_perf: 4,
        base_perf: M5_SUPER,
        base_eff: &[],
        pro_perf: M5_SUPER,
        pro_eff: &[],
        super_cores: M5_SUPER,
        mid_perf: M5_PERF,
        gpu: &[
            "Tg0U", "Tg0X", "Tg0d", "Tg0g", "Tg0j", "Tg1Y", "Tg1c", "Tg1g",
        ],
    },
    ChipFamily {
        name: "M6",
        base_max_perf: 4,
        base_perf: M6_SUPER,
        base_eff: M6_EFF,
        pro_perf: M6_SUPER,
        pro_eff: M6_EFF,
        super_cores: M6_SUPER,
        mid_perf: M6_PERF,
        gpu: &[
            "Tg1e", "Tg0d", "Tg0c", "Tg0b", "Tg1c", "Tg1d", "Tg07", "Tg1f", "Tg09", "Tg0a", "Tg1g",
            "Tg1h",
        ],
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub enum CoreKind {
    Performance,
    Efficiency,
    Super,
    Unknown,
}

impl CoreKind {
    pub fn from_tier_label(label: &str) -> Self {
        match label {
            "P" => Self::Performance,
            "E" => Self::Efficiency,
            "S" => Self::Super,
            _ => Self::Unknown,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::Performance => "P",
            Self::Efficiency => "E",
            Self::Super => "S",
            Self::Unknown => "N",
        }
    }

    pub fn title_pt(self) -> &'static str {
        match self {
            Self::Performance => "Performance",
            Self::Efficiency => "Eficiência",
            Self::Super => "Super",
            Self::Unknown => "Núcleo",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CoreSlot {
    pub kind: CoreKind,
    /// Position inside macmon's core list for this tier, used to attach usage and frequency.
    pub tier_index: usize,
    /// 1-based number shown to the person ("P1", "E2").
    pub number: usize,
    pub keys: Vec<String>,
}

impl CoreSlot {
    pub fn label(&self) -> String {
        format!("{}{}", self.kind.code(), self.number)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MappingSource {
    ChipTable(&'static str),
    Heuristic,
    None,
}

#[derive(Clone, Debug)]
pub struct CoreMap {
    pub slots: Vec<CoreSlot>,
    pub source: MappingSource,
    pub family: Option<&'static ChipFamily>,
}

impl CoreMap {
    pub fn is_empty(&self) -> bool {
        self.slots.is_empty()
    }
}

pub fn family_for_brand(brand: &str) -> Option<&'static ChipFamily> {
    let token = brand.split_whitespace().nth(1)?;
    CHIP_FAMILIES.iter().find(|f| f.name == token)
}

/// Builds the core list for this machine from the tier labels and core counts macmon reports.
pub fn build_core_map(
    brand: &str,
    tiers: &[(String, usize)],
    available: &BTreeSet<String>,
) -> CoreMap {
    let family = family_for_brand(brand);
    let perf_total: usize = tiers
        .iter()
        .filter(|(label, _)| CoreKind::from_tier_label(label) == CoreKind::Performance)
        .map(|(_, n)| *n)
        .sum();
    let has_super = tiers.iter().any(|(label, _)| label == "S");
    let mut slots = Vec::new();
    let mut counters = [0usize; 4];
    let mut used_table = false;
    let mut used_heuristic = false;

    for (label, count) in tiers {
        let kind = CoreKind::from_tier_label(label);
        if *count == 0 || kind == CoreKind::Unknown {
            continue;
        }
        let mut tier_slots: Vec<(usize, Vec<String>)> = Vec::new();

        if let Some(f) = family {
            let candidates = table_candidates(f, kind, perf_total, has_super);
            for (index, keys) in candidates.iter().take(*count).enumerate() {
                let present: Vec<String> = keys
                    .iter()
                    .filter(|k| available.contains(**k))
                    .map(|k| k.to_string())
                    .collect();
                if !present.is_empty() {
                    tier_slots.push((index, present));
                }
            }
            if !tier_slots.is_empty() {
                used_table = true;
            }
        }

        if tier_slots.is_empty() {
            let found = heuristic_cores(kind, *count, available, &slots);
            if !found.is_empty() {
                used_heuristic = true;
            }
            tier_slots = found.into_iter().enumerate().collect();
        }

        for (tier_index, keys) in tier_slots {
            let c = &mut counters[kind as usize];
            *c += 1;
            slots.push(CoreSlot {
                kind,
                tier_index,
                number: *c,
                keys,
            });
        }
    }

    let source = if used_table {
        MappingSource::ChipTable(family.map(|f| f.name).unwrap_or(""))
    } else if used_heuristic {
        MappingSource::Heuristic
    } else {
        MappingSource::None
    };
    CoreMap {
        slots,
        source,
        family,
    }
}

fn table_candidates(
    f: &ChipFamily,
    kind: CoreKind,
    perf_total: usize,
    has_super: bool,
) -> &'static [CoreKeys] {
    let base = perf_total <= f.base_max_perf;
    match kind {
        CoreKind::Performance => {
            if has_super && !f.mid_perf.is_empty() {
                f.mid_perf
            } else if base {
                f.base_perf
            } else {
                f.pro_perf
            }
        }
        CoreKind::Super => f.super_cores,
        CoreKind::Efficiency => {
            if base {
                f.base_eff
            } else {
                f.pro_eff
            }
        }
        CoreKind::Unknown => &[],
    }
}

/// Sensor keys that belong to the GPU on this chip, limited to keys the SMC actually exposes.
pub fn gpu_keys(available: &BTreeSet<String>, family: Option<&ChipFamily>) -> Vec<String> {
    let mut keys: BTreeSet<String> = available
        .iter()
        .filter(|k| k.starts_with("Tg"))
        .cloned()
        .collect();
    if let Some(f) = family {
        for key in f.gpu {
            if available.contains(*key) {
                keys.insert((*key).to_string());
            }
        }
    }
    keys.into_iter().collect()
}

fn is_upper_hex(c: char) -> bool {
    c.is_ascii_digit() || ('A'..='F').contains(&c)
}

fn tp_code(key: &str) -> Option<(char, char, char)> {
    let mut chars = key.chars();
    if chars.next()? != 'T' || chars.next()? != 'p' {
        return None;
    }
    let a = chars.next()?;
    let b = chars.next()?;
    if chars.next().is_some() {
        return None;
    }
    Some(('T', a, b))
}

fn heuristic_cores(
    kind: CoreKind,
    count: usize,
    available: &BTreeSet<String>,
    already: &[CoreSlot],
) -> Vec<Vec<String>> {
    let taken = |k: &String| already.iter().any(|s| s.keys.contains(k));
    let free: Vec<&String> = available.iter().filter(|k| !taken(k)).collect();

    match kind {
        CoreKind::Performance => {
            // Uppercase bank: triples aligned on 4-code boundaries (00-02, 04-06, 08-0A, 0C-0E, ...).
            let mut groups: std::collections::BTreeMap<(char, u8), Vec<String>> =
                Default::default();
            for key in &free {
                if let Some((_, a, b)) = tp_code(key)
                    && is_upper_hex(a)
                    && is_upper_hex(b)
                {
                    let value = b.to_digit(16).unwrap_or(0) as u8;
                    groups
                        .entry((a, value & !3))
                        .or_default()
                        .push((*key).clone());
                }
            }
            groups
                .into_values()
                .filter(|g| g.len() >= 2)
                .take(count)
                .collect()
        }
        CoreKind::Efficiency => {
            // Lowercase bank: runs of consecutive letters (e, f, g) / (i, j, k) / (m, n, o) / (q, r, s).
            let mut runs: Vec<Vec<String>> = Vec::new();
            let mut previous: Option<char> = None;
            for key in &free {
                if let Some((_, a, b)) = tp_code(key)
                    && a.is_ascii_digit()
                    && b.is_ascii_lowercase()
                {
                    let continues = previous.is_some_and(|p| (p as u32) + 1 == (b as u32));
                    if continues {
                        runs.last_mut().unwrap().push((*key).clone());
                    } else {
                        runs.push(vec![(*key).clone()]);
                    }
                    previous = Some(b);
                }
            }
            runs.retain(|r| r.len() >= 2);
            if runs.len() > count {
                // The lowest run is usually the cluster aggregate, not a core.
                runs.drain(..runs.len() - count);
            }
            if !runs.is_empty() {
                return runs;
            }
            free.iter()
                .filter(|k| k.starts_with("Te"))
                .map(|k| vec![(*k).clone()])
                .take(count)
                .collect()
        }
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(list: &[&str]) -> BTreeSet<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    fn m2_base_keys() -> BTreeSet<String> {
        let mut k = keys(&[
            "Tp00", "Tp01", "Tp02", "Tp04", "Tp05", "Tp06", "Tp08", "Tp09", "Tp0A", "Tp0C", "Tp0D",
            "Tp0E", "Tp0a", "Tp0b", "Tp0c", "Tp0e", "Tp0f", "Tp0g", "Tp0i", "Tp0j", "Tp0k", "Tp0m",
            "Tp0n", "Tp0o", "Tp0q", "Tp0r", "Tp0s", "Te04", "Te05", "Te06", "Tg0e", "Tg0f", "Tg0m",
            "Tg0n", "Tg0q", "Tg0r", "TCMz",
        ]);
        k.insert("Tz00".into());
        k
    }

    fn tier(label: &str, n: usize) -> (String, usize) {
        (label.to_string(), n)
    }

    #[test]
    fn m2_base_uses_the_base_layout_with_three_sensors_per_core() {
        let map = build_core_map("Apple M2", &[tier("E", 4), tier("P", 4)], &m2_base_keys());
        assert_eq!(map.source, MappingSource::ChipTable("M2"));
        let labels: Vec<String> = map.slots.iter().map(|s| s.label()).collect();
        assert_eq!(labels, ["E1", "E2", "E3", "E4", "P1", "P2", "P3", "P4"]);
        let p1 = map.slots.iter().find(|s| s.label() == "P1").unwrap();
        assert_eq!(p1.keys, ["Tp00", "Tp01", "Tp02"]);
        let e4 = map.slots.iter().find(|s| s.label() == "E4").unwrap();
        assert_eq!(e4.keys, ["Tp0q", "Tp0r", "Tp0s"]);
        assert_eq!(p1.tier_index, 0);
        let e2 = map.slots.iter().find(|s| s.label() == "E2").unwrap();
        assert_eq!(e2.tier_index, 1);
        // The performance cluster aggregate (Tp0a..c) is not a core.
        assert!(
            map.slots
                .iter()
                .all(|s| !s.keys.contains(&"Tp0a".to_string()))
        );
    }

    #[test]
    fn m2_pro_picks_the_extended_performance_bank() {
        let mut available = m2_base_keys();
        for k in ["Tp0W", "Tp0X", "Tp0Y", "Tp1h", "Tp1t", "Tp1p", "Tp1l"] {
            available.insert(k.into());
        }
        let map = build_core_map("Apple M2 Pro", &[tier("E", 4), tier("P", 8)], &available);
        let p5 = map.slots.iter().find(|s| s.label() == "P5").unwrap();
        assert_eq!(p5.keys, ["Tp0W", "Tp0X", "Tp0Y"]);
        let p6 = map.slots.iter().find(|s| s.label() == "P6").unwrap();
        assert_eq!(p6.keys, ["Tp0a", "Tp0b", "Tp0c"]);
        let e1 = map.slots.iter().find(|s| s.label() == "E1").unwrap();
        assert_eq!(e1.keys, ["Tp1h"]);
    }

    #[test]
    fn pro_chip_truncates_to_the_cores_macmon_reports() {
        let available: BTreeSet<String> = [
            "Tf04", "Tf09", "Tf0A", "Tf0B", "Tf0D", "Tf0E", "Tf44", "Tf49", "Tf4A", "Tf4B", "Tf4D",
            "Tf4E",
        ]
        .iter()
        .map(|k| k.to_string())
        .collect();
        let map = build_core_map("Apple M3 Pro", &[tier("E", 6), tier("P", 6)], &available);
        let p: Vec<_> = map
            .slots
            .iter()
            .filter(|s| s.kind == CoreKind::Performance)
            .collect();
        assert_eq!(p.len(), 6);
        assert_eq!(p[5].keys, ["Tf0E"]);
    }

    #[test]
    fn m5_maps_super_cores_and_skips_absent_efficiency_sensors() {
        let available = keys(&[
            "Tp00", "Tp04", "Tp08", "Tp0C", "Tp0O", "Tp0R", "Te05", "Te06",
        ]);
        let map = build_core_map("Apple M5", &[tier("E", 6), tier("S", 4)], &available);
        let s: Vec<_> = map
            .slots
            .iter()
            .filter(|s| s.kind == CoreKind::Super)
            .collect();
        assert_eq!(s.len(), 4);
        assert_eq!(s[3].keys, ["Tp0C"]);
    }

    #[test]
    fn unknown_chip_falls_back_to_the_key_layout_heuristic() {
        let map = build_core_map("Apple M9", &[tier("E", 4), tier("P", 4)], &m2_base_keys());
        assert_eq!(map.source, MappingSource::Heuristic);
        let labels: Vec<String> = map.slots.iter().map(|s| s.label()).collect();
        assert_eq!(labels, ["E1", "E2", "E3", "E4", "P1", "P2", "P3", "P4"]);
        let e1 = map.slots.iter().find(|s| s.label() == "E1").unwrap();
        assert_eq!(e1.keys, ["Tp0e", "Tp0f", "Tp0g"]);
        let p4 = map.slots.iter().find(|s| s.label() == "P4").unwrap();
        assert_eq!(p4.keys, ["Tp0C", "Tp0D", "Tp0E"]);
    }

    #[test]
    fn virtual_machines_get_no_cores() {
        let map = build_core_map("Apple M2", &[tier("_", 4)], &m2_base_keys());
        assert!(map.is_empty());
        assert_eq!(map.source, MappingSource::None);
    }

    #[test]
    fn gpu_keys_include_generic_and_table_keys() {
        let available = m2_base_keys();
        let fam = family_for_brand("Apple M2").unwrap();
        let gpu = gpu_keys(&available, Some(fam));
        assert!(gpu.contains(&"Tg0e".to_string()));
        assert!(gpu.contains(&"Tg0f".to_string()));
        assert!(!gpu.contains(&"Tp00".to_string()));
    }
}
