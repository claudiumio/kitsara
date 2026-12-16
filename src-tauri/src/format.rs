//! Number formatting used by the tray and notifications (dot decimals, °C, W, GB).

pub fn number(value: f32, decimals: usize) -> String {
    format!("{value:.decimals$}")
}

pub fn temp_number(value: f32) -> String {
    number(value, 1)
}

pub fn temp_c(value: f32) -> String {
    format!("{} °C", temp_number(value))
}

pub fn temp_opt(value: Option<f32>) -> String {
    match value {
        Some(v) => temp_c(v),
        None => "—".to_string(),
    }
}

/// Compact value for the menu bar: rounded to the nearest degree.
pub fn tray_temp(value: Option<f32>) -> String {
    match value {
        Some(v) if v.is_finite() => format!("{:.0}°C", v),
        _ => "—°C".to_string(),
    }
}

pub fn watts(value: f32) -> String {
    if value < 10.0 {
        format!("{} W", number(value, 1))
    } else {
        format!("{} W", number(value, 0))
    }
}

pub fn percent(value: f32) -> String {
    format!("{}%", number(value, 0))
}

pub fn percent_1(value: f32) -> String {
    format!("{}%", number(value, 1))
}

pub fn frequency(mhz: u32) -> String {
    if mhz >= 1000 {
        format!("{} GHz", number(mhz as f32 / 1000.0, 2))
    } else {
        format!("{mhz} MHz")
    }
}

/// Binary units labelled the way macOS labels memory: an 8 GB Mac shows "8,0 GB" in total.
pub fn memory(bytes: u64) -> String {
    const GIB: f64 = 1024.0 * 1024.0 * 1024.0;
    let gb = bytes as f64 / GIB;
    if gb >= 1.0 {
        format!("{} GB", number(gb as f32, 1))
    } else {
        format!("{} MB", (bytes as f64 / (1024.0 * 1024.0)).round() as u64)
    }
}

pub fn memory_gb(gb: u16) -> String {
    format!("{gb} GB")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decimals_use_a_dot() {
        assert_eq!(temp_number(61.42), "61.4");
        assert_eq!(temp_c(61.42), "61.4 °C");
        assert_eq!(temp_opt(None), "—");
    }

    #[test]
    fn tray_rounds_to_whole_degrees() {
        assert_eq!(tray_temp(Some(61.6)), "62°C");
        assert_eq!(tray_temp(Some(58.2)), "58°C");
        assert_eq!(tray_temp(None), "—°C");
        assert_eq!(tray_temp(Some(f32::NAN)), "—°C");
    }

    #[test]
    fn watts_keep_one_decimal_only_below_ten() {
        assert_eq!(watts(3.24), "3.2 W");
        assert_eq!(watts(12.4), "12 W");
    }

    #[test]
    fn frequency_switches_to_ghz() {
        assert_eq!(frequency(3460), "3.46 GHz");
        assert_eq!(frequency(912), "912 MHz");
    }

    #[test]
    fn memory_reads_in_binary_units_like_the_ram_stick_size() {
        assert_eq!(memory(8_589_934_592), "8.0 GB");
        assert_eq!(memory(1_500_000_000), "1.4 GB");
        assert_eq!(memory(420_000_000), "401 MB");
        assert_eq!(memory_gb(8), "8 GB");
    }
}
