//! Reads the temperature keys the Apple System Management Controller exposes.
//!
//! macmon already opens its own SMC connection for fans and fallbacks; this reader keeps a
//! dedicated connection so the full sensor list can be read every tick without touching macmon.

use std::collections::BTreeMap;

use macmon::sources::SMC;

/// Same plausibility window macmon uses: sensors that return 0, single digits or absurd values
/// right after boot are not real readings.
pub const MIN_PLAUSIBLE_C: f32 = 10.0;
pub const MAX_PLAUSIBLE_C: f32 = 150.0;

const FLOAT_TYPE: u32 = u32::from_be_bytes(*b"flt ");

pub struct SmcReader {
    smc: SMC,
    keys: Vec<String>,
}

impl SmcReader {
    pub fn open() -> Result<Self, String> {
        let mut smc = SMC::new().map_err(|e| format!("serviço AppleSMC indisponível: {e}"))?;
        let all = smc.read_all_keys().map_err(|e| e.to_string())?;
        let mut keys = Vec::new();
        for key in all {
            if !is_temperature_key(&key) {
                continue;
            }
            if let Ok(info) = smc.read_key_info(&key)
                && info.data_size == 4
                && info.data_type == FLOAT_TYPE
            {
                keys.push(key);
            }
        }
        keys.sort();
        keys.dedup();
        if keys.is_empty() {
            return Err("nenhuma chave de temperatura em ponto flutuante encontrada".to_string());
        }
        Ok(Self { smc, keys })
    }

    pub fn keys(&self) -> &[String] {
        &self.keys
    }

    /// One reading per plausible sensor. A key that fails this tick is simply absent.
    pub fn read_temps(&mut self) -> BTreeMap<String, f32> {
        let mut out = BTreeMap::new();
        for key in &self.keys {
            if let Ok(value) = self.smc.read_float_val(key)
                && is_plausible(value)
            {
                out.insert(key.clone(), value);
            }
        }
        out
    }
}

pub fn is_temperature_key(key: &str) -> bool {
    key.len() == 4 && key.starts_with('T') && key.bytes().all(|b| b.is_ascii_alphanumeric())
}

pub fn is_plausible(value: f32) -> bool {
    value.is_finite() && value > MIN_PLAUSIBLE_C && value <= MAX_PLAUSIBLE_C
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_four_character_t_keys_are_temperatures() {
        assert!(is_temperature_key("Tp01"));
        assert!(is_temperature_key("TCMz"));
        assert!(!is_temperature_key("F0Ac"));
        assert!(!is_temperature_key("Tp0"));
        assert!(!is_temperature_key("Tp0-"));
    }

    #[test]
    fn implausible_values_are_dropped() {
        assert!(is_plausible(58.4));
        assert!(is_plausible(150.0));
        assert!(!is_plausible(0.0));
        assert!(!is_plausible(5.0));
        assert!(!is_plausible(150.5));
        assert!(!is_plausible(f32::NAN));
    }
}
