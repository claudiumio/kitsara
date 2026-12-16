//! Preferências do Kitsara salvas em `settings.json`.
//!
//! O backend só interpreta a parte do menu bar (tray); aparência e layout do
//! Overview ficam guardados como JSON opaco e são validados pela interface.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct TraySettings {
    /// Mostra a temperatura ao lado do ícone na barra de menus.
    pub show_temperature: bool,
    /// Mostra a raposa do Kitsara na barra de menus.
    pub show_fox: bool,
    /// Anima a raposa em repouso.
    pub animate_fox: bool,
    /// Troca a animação conforme a temperatura (normal, morna, quente, crítica).
    pub reactive_fox: bool,
    /// Mostra um ponto colorido antes da temperatura conforme o estado térmico.
    pub reactive_temperature: bool,
}

impl Default for TraySettings {
    fn default() -> Self {
        Self {
            show_temperature: true,
            show_fox: true,
            animate_fox: true,
            reactive_fox: true,
            reactive_temperature: false,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub tray: TraySettings,
    /// Demais seções (appearance, overview) preservadas sem interpretação.
    #[serde(flatten)]
    pub rest: Map<String, Value>,
}

pub fn file_path(dir: &Path) -> PathBuf {
    dir.join("settings.json")
}

/// Lê o arquivo; qualquer falha ou JSON inválido cai nas configurações padrão.
pub fn load(dir: &Path) -> Settings {
    std::fs::read_to_string(file_path(dir))
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

pub fn save(dir: &Path, settings: &Settings) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|error| format!("couldn't create {}: {error}", dir.display()))?;
    let text = serde_json::to_string_pretty(settings).map_err(|error| format!("couldn't encode settings: {error}"))?;
    let path = file_path(dir);
    let temp = path.with_extension("json.tmp");
    std::fs::write(&temp, text).map_err(|error| format!("couldn't write {}: {error}", temp.display()))?;
    std::fs::rename(&temp, &path).map_err(|error| format!("couldn't save {}: {error}", path.display()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn defaults_show_temperature_and_static_fox() {
        let settings = Settings::default();
        assert!(settings.tray.show_temperature);
        assert!(settings.tray.show_fox);
        assert!(settings.tray.animate_fox);
        assert!(settings.tray.reactive_fox);
        assert!(!settings.tray.reactive_temperature);
    }

    #[test]
    fn missing_fields_fall_back_to_defaults() {
        let parsed: Settings = serde_json::from_value(json!({ "tray": { "animateFox": true } })).unwrap();
        assert!(parsed.tray.animate_fox);
        assert!(parsed.tray.show_temperature);
        assert_eq!(parsed.rest.len(), 0);
    }

    #[test]
    fn appearance_and_overview_are_preserved() {
        let raw = json!({
            "tray": { "showTemperature": false, "showFox": true, "animateFox": true, "reactiveFox": false },
            "appearance": { "accent": "#5c9fe0", "font": "technical" },
            "overview": { "customize": true, "blocks": [{ "id": "hero", "visible": true, "width": "full", "size": "lg" }] }
        });
        let parsed: Settings = serde_json::from_value(raw.clone()).unwrap();
        assert!(!parsed.tray.show_temperature);
        assert!(parsed.tray.animate_fox);
        assert!(!parsed.tray.reactive_fox);
        let encoded = serde_json::to_value(&parsed).unwrap();
        assert_eq!(encoded["appearance"], raw["appearance"]);
        assert_eq!(encoded["overview"], raw["overview"]);
    }

    #[test]
    fn save_and_load_round_trip() {
        let dir = std::env::temp_dir().join(format!("kitsara-settings-test-{}", std::process::id()));
        let mut settings = Settings::default();
        settings.tray.show_temperature = false;
        settings
            .rest
            .insert("appearance".into(), json!({ "accent": "#e3a33f" }));
        save(&dir, &settings).unwrap();
        let loaded = load(&dir);
        assert_eq!(loaded.tray, settings.tray);
        assert_eq!(loaded.rest.get("appearance"), Some(&json!({ "accent": "#e3a33f" })));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
