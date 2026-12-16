//! Tauri backend: sampler thread emits every telemetry snapshot to the web UI; tray mirrors the temperature.

mod format;
mod license;
mod settings;
mod telemetry;

use std::sync::Mutex;
use std::time::{Duration, Instant};

use crate::settings as prefs;
use tauri::image::Image;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_notification::NotificationExt;

use telemetry::{Snapshot, ThermalStatus};

const MENU_OPEN: &str = "kitsara-abrir";
const MENU_ALERTS: &str = "kitsara-avisos";
const MENU_QUIT: &str = "kitsara-sair";
const ALERT_COOLDOWN_SECS: u64 = 300;

// Ícones do menu bar: 36x36 RGBA (18pt @2x), gerados por scripts/generate-tray-frames.mjs.
const TRAY_PX: u32 = 36;
const TRAY_LEN: usize = (TRAY_PX * TRAY_PX * 4) as usize;

const TRAY_APP: &[u8; TRAY_LEN] = include_bytes!("../icons/tray/app.bin");
const FOX_NORMAL: [&[u8; TRAY_LEN]; 12] = [
    include_bytes!("../icons/tray/normal-0.bin"),
    include_bytes!("../icons/tray/normal-1.bin"),
    include_bytes!("../icons/tray/normal-2.bin"),
    include_bytes!("../icons/tray/normal-3.bin"),
    include_bytes!("../icons/tray/normal-4.bin"),
    include_bytes!("../icons/tray/normal-5.bin"),
    include_bytes!("../icons/tray/normal-6.bin"),
    include_bytes!("../icons/tray/normal-7.bin"),
    include_bytes!("../icons/tray/normal-8.bin"),
    include_bytes!("../icons/tray/normal-9.bin"),
    include_bytes!("../icons/tray/normal-10.bin"),
    include_bytes!("../icons/tray/normal-11.bin"),
];
const FOX_WARM: [&[u8; TRAY_LEN]; 10] = [
    include_bytes!("../icons/tray/warm-0.bin"),
    include_bytes!("../icons/tray/warm-1.bin"),
    include_bytes!("../icons/tray/warm-2.bin"),
    include_bytes!("../icons/tray/warm-3.bin"),
    include_bytes!("../icons/tray/warm-4.bin"),
    include_bytes!("../icons/tray/warm-5.bin"),
    include_bytes!("../icons/tray/warm-6.bin"),
    include_bytes!("../icons/tray/warm-7.bin"),
    include_bytes!("../icons/tray/warm-8.bin"),
    include_bytes!("../icons/tray/warm-9.bin"),
];
const FOX_HOT: [&[u8; TRAY_LEN]; 8] = [
    include_bytes!("../icons/tray/hot-0.bin"),
    include_bytes!("../icons/tray/hot-1.bin"),
    include_bytes!("../icons/tray/hot-2.bin"),
    include_bytes!("../icons/tray/hot-3.bin"),
    include_bytes!("../icons/tray/hot-4.bin"),
    include_bytes!("../icons/tray/hot-5.bin"),
    include_bytes!("../icons/tray/hot-6.bin"),
    include_bytes!("../icons/tray/hot-7.bin"),
];
const FOX_CRIT: [&[u8; TRAY_LEN]; 8] = [
    include_bytes!("../icons/tray/critical-0.bin"),
    include_bytes!("../icons/tray/critical-1.bin"),
    include_bytes!("../icons/tray/critical-2.bin"),
    include_bytes!("../icons/tray/critical-3.bin"),
    include_bytes!("../icons/tray/critical-4.bin"),
    include_bytes!("../icons/tray/critical-5.bin"),
    include_bytes!("../icons/tray/critical-6.bin"),
    include_bytes!("../icons/tray/critical-7.bin"),
];
/// Normal, warm, hot, critical.
const FOX_SETS: [&[&[u8; TRAY_LEN]]; 4] = [&FOX_NORMAL, &FOX_WARM, &FOX_HOT, &FOX_CRIT];
/// Duração de cada quadro por estado térmico (ms).
const FOX_FRAME_MS: [u128; 4] = [150, 110, 95, 75];

struct Shared {
    snapshot: Mutex<Option<Snapshot>>,
    status: Mutex<ThermalStatus>,
    alerts: Mutex<bool>,
    last_alert: Mutex<Option<Instant>>,
    tray: Mutex<Option<TrayIcon>>,
    settings: Mutex<prefs::Settings>,
    temp_c: Mutex<Option<f32>>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TrayIconKey {
    App,
    Static,
    Frame(usize, usize),
}

fn tray_image(bytes: &[u8; TRAY_LEN]) -> Image<'static> {
    Image::new_owned(bytes.to_vec(), TRAY_PX, TRAY_PX)
}

/// Qual quadro mostrar agora e com quais bytes.
fn tray_icon_for(
    cfg: &prefs::TraySettings,
    status: ThermalStatus,
    elapsed_ms: u128,
) -> (TrayIconKey, &'static [u8; TRAY_LEN]) {
    if !cfg.show_fox {
        return (TrayIconKey::App, TRAY_APP);
    }
    if !cfg.animate_fox {
        return (TrayIconKey::Static, &FOX_NORMAL[0]);
    }
    let set = if cfg.reactive_fox {
        match status {
            ThermalStatus::Normal => 0,
            ThermalStatus::Atencao => 1,
            ThermalStatus::Quente => 2,
            ThermalStatus::Critico => 3,
        }
    } else {
        0
    };
    let frames = FOX_SETS[set];
    let frame = ((elapsed_ms / FOX_FRAME_MS[set]) as usize) % frames.len();
    (TrayIconKey::Frame(set, frame), frames[frame])
}

/// Ponto colorido que acompanha o estado térmico (a barra de menus não aceita texto colorido).
fn status_dot(status: ThermalStatus) -> &'static str {
    match status {
        ThermalStatus::Normal => "🟢",
        ThermalStatus::Atencao => "🟡",
        ThermalStatus::Quente => "🟠",
        ThermalStatus::Critico => "🔴",
    }
}

fn set_tray_title(
    tray: &TrayIcon,
    show_temperature: bool,
    reactive_temperature: bool,
    status: ThermalStatus,
    temp_c: Option<f32>,
) {
    let title = if show_temperature {
        let temp = format::tray_temp(temp_c);
        if reactive_temperature {
            format!("{} {}", status_dot(status), temp)
        } else {
            temp
        }
    } else {
        String::new()
    };
    let _ = tray.set_title(Some(title.as_str()));
}

fn sync_tray_title(app: &AppHandle, temp_c: Option<f32>) {
    let state = app.state::<Shared>();
    let tray_cfg = state.settings.lock().unwrap().tray.clone();
    let status = *state.status.lock().unwrap();
    if let Some(tray) = state.tray.lock().unwrap().as_ref() {
        set_tray_title(
            tray,
            tray_cfg.show_temperature,
            tray_cfg.reactive_temperature,
            status,
            temp_c,
        );
    }
}

#[tauri::command]
fn latest_snapshot(state: State<'_, Shared>) -> Option<Snapshot> {
    state.snapshot.lock().ok()?.clone()
}

#[tauri::command]
fn get_settings(state: State<'_, Shared>) -> prefs::Settings {
    state.settings.lock().unwrap().clone()
}

#[tauri::command]
fn save_settings(app: AppHandle, settings: prefs::Settings) -> Result<prefs::Settings, String> {
    let dir = app
        .path()
        .app_config_dir()
        .map_err(|error| format!("Couldn't find the Kitsara config folder: {error}"))?;
    prefs::save(&dir, &settings)?;
    {
        let state = app.state::<Shared>();
        *state.settings.lock().unwrap() = settings.clone();
    }
    let temp = *app.state::<Shared>().temp_c.lock().unwrap();
    sync_tray_title(&app, temp);
    Ok(settings)
}

#[tauri::command]
fn toggle_alerts(app: AppHandle) -> bool {
    let state = app.state::<Shared>();
    let next = {
        let mut alerts = state.alerts.lock().unwrap();
        *alerts = !*alerts;
        *alerts
    };
    sync_alerts_menu(&app, next);
    next
}

fn sync_alerts_menu(app: &AppHandle, enabled: bool) {
    if let Some(item) = app
        .menu()
        .and_then(|menu| menu.get(MENU_ALERTS))
        .and_then(|item| item.as_check_menuitem().cloned())
    {
        let _ = item.set_checked(enabled);
    }
}

const LICENSE_FILE: &str = "license.key";

fn license_path(app: &AppHandle) -> Option<std::path::PathBuf> {
    app.path()
        .app_config_dir()
        .ok()
        .map(|dir| dir.join(LICENSE_FILE))
}

fn saved_license(app: &AppHandle) -> Option<String> {
    license_path(app).and_then(|path| std::fs::read_to_string(path).ok())
}

fn license_status_now(app: &AppHandle) -> license::Status {
    license::status_from_key(saved_license(app).as_deref(), license::now())
}

#[tauri::command]
fn license_status(app: AppHandle) -> license::Status {
    license_status_now(&app)
}

#[tauri::command]
fn activate_license(app: AppHandle, key: String) -> Result<license::Status, String> {
    match license::verify(&key) {
        Ok(payload) => {
            let path =
                license_path(&app).ok_or("Couldn't find the Kitsara config folder")?;
            if let Some(dir) = path.parent() {
                std::fs::create_dir_all(dir)
                    .map_err(|error| format!("couldn't create {}: {error}", dir.display()))?;
            }
            std::fs::write(&path, key.trim())
                .map_err(|error| format!("couldn't save the license: {error}"))?;
            Ok(license::status_for(&payload, license::now()))
        }
        Err(license::VerifyError::Expired(_)) => {
            Err("This license has expired. Renew it and try again.".to_string())
        }
        Err(_) => {
            Err("Invalid key. Make sure you copied the whole key, including the end.".to_string())
        }
    }
}

#[tauri::command]
fn remove_license(app: AppHandle) -> Result<license::Status, String> {
    if let Some(path) = license_path(&app) {
        match std::fs::remove_file(&path) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(format!("couldn't remove the license: {error}")),
        }
    }
    Ok(license_status_now(&app))
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .manage(Shared {
            snapshot: Mutex::new(None),
            status: Mutex::new(ThermalStatus::Normal),
            alerts: Mutex::new(true),
            last_alert: Mutex::new(None),
            tray: Mutex::new(None),
            settings: Mutex::new(prefs::Settings::default()),
            temp_c: Mutex::new(None),
        })
        .invoke_handler(tauri::generate_handler![
            latest_snapshot,
            toggle_alerts,
            license_status,
            activate_license,
            remove_license,
            get_settings,
            save_settings
        ])
        .setup(|app| {
            // Accessory app: no Dock icon, lives in the menu bar.
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            let handle = app.handle().clone();

            // Preferências salvas: o menu bar já nasce com o que o usuário escolheu.
            let config_dir = handle.path().app_config_dir().ok();
            let initial = config_dir.as_deref().map(prefs::load).unwrap_or_default();
            let initial_tray = initial.tray.clone();
            {
                let state = handle.state::<Shared>();
                *state.settings.lock().unwrap() = initial;
            }

            let alerts = *handle.state::<Shared>().alerts.lock().unwrap();
            let open_item = MenuItem::with_id(&handle, MENU_OPEN, "Open Kitsara", true, None::<&str>)?;
            let alerts_item = CheckMenuItem::with_id(&handle, MENU_ALERTS, "Critical temperature alerts", true, alerts, None::<&str>)?;
            let quit_item = MenuItem::with_id(&handle, MENU_QUIT, "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(&handle, &[&open_item, &PredefinedMenuItem::separator(&handle)?, &alerts_item, &PredefinedMenuItem::separator(&handle)?, &quit_item])?;

            let (_, initial_bytes) = tray_icon_for(&initial_tray, ThermalStatus::Normal, 0);
            let tray = TrayIconBuilder::new()
                .icon(tray_image(initial_bytes))
                .menu(&menu)
                .show_menu_on_left_click(false)
                .tooltip("Kitsara")
                .on_menu_event(|app, event| match event.id().as_ref() {
                    MENU_OPEN => {
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                    }
                    MENU_ALERTS => {
                        let state = app.state::<Shared>();
                        let next = {
                            let mut alerts = state.alerts.lock().unwrap();
                            *alerts = !*alerts;
                            *alerts
                        };
                        sync_alerts_menu(app, next);
                    }
                    MENU_QUIT => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
                        let app = tray.app_handle();
                        if let Some(window) = app.get_webview_window("main") {
                            if window.is_visible().unwrap_or(false) && window.is_focused().unwrap_or(false) {
                                let _ = window.hide();
                            } else {
                                let _ = window.show();
                                let _ = window.set_focus();
                            }
                        }
                    }
                })
                .build(&handle)?;
            set_tray_title(
                &tray,
                initial_tray.show_temperature,
                initial_tray.reactive_temperature,
                ThermalStatus::Normal,
                None,
            );
            *handle.state::<Shared>().tray.lock().unwrap() = Some(tray);

            // Close hides to the menu bar instead of quitting.
            let close_handle = handle.clone();
            handle.get_webview_window("main").unwrap().on_window_event(move |event| {
                if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                    api.prevent_close();
                    if let Some(window) = close_handle.get_webview_window("main") {
                        let _ = window.hide();
                    }
                }
            });

            // Anima a raposa do menu bar: quadro a quadro, seguindo o estado térmico e as preferências.
            let anim_handle = handle.clone();
            std::thread::spawn(move || {
                let start = Instant::now();
                let mut last: Option<TrayIconKey> = None;
                loop {
                    let state = anim_handle.state::<Shared>();
                    let cfg = state.settings.lock().unwrap().tray.clone();
                    let status = *state.status.lock().unwrap();
                    let (key, bytes) = tray_icon_for(&cfg, status, start.elapsed().as_millis());
                    if last != Some(key) {
                        if let Some(tray) = state.tray.lock().unwrap().as_ref() {
                            let _ = tray.set_icon(Some(tray_image(bytes)));
                        }
                        last = Some(key);
                    }
                    drop(state);
                    std::thread::sleep(Duration::from_millis(50));
                }
            });

            // One thread receives every snapshot: updates shared state, the tray,
            // the critical-temperature notification and the web UI event stream.
            let rx = telemetry::sampler::spawn(|| {});
            let emit_handle = handle.clone();
            std::thread::spawn(move || {
                while let Ok(snapshot) = rx.recv() {
                    let state = emit_handle.state::<Shared>();
                    let previous = *state.status.lock().unwrap();
                    let next = ThermalStatus::classify(previous, snapshot.general_c, snapshot.pressure);
                    *state.status.lock().unwrap() = next;

                    if next == ThermalStatus::Critico
                        && previous != ThermalStatus::Critico
                        && *state.alerts.lock().unwrap()
                    {
                        let now = Instant::now();
                        let due = state
                            .last_alert
                            .lock()
                            .unwrap()
                            .map(|at| now.duration_since(at).as_secs() >= ALERT_COOLDOWN_SECS)
                            .unwrap_or(true);
                        if due {
                            *state.last_alert.lock().unwrap() = Some(now);
                            let body = match snapshot.general_c {
                                Some(t) => format!(
                                    "General temperature is {}. Quit the heaviest apps and let your Mac cool down.",
                                    format::temp_c(t)
                                ),
                                None => "Dangerous temperature. Quit the heaviest apps and let your Mac cool down.".to_string(),
                            };
                            let _ = emit_handle
                                .notification()
                                .builder()
                                .title("Kitsara: critical temperature")
                                .body(body)
                                .show();
                        }
                    }

                    let temp = snapshot.general_c;
                    *state.temp_c.lock().unwrap() = temp;
                    sync_tray_title(&emit_handle, temp);
                    *state.snapshot.lock().unwrap() = Some(snapshot.clone());
                    let _ = emit_handle.emit("snapshot", &snapshot);
                }
            });

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("failed to run Kitsara");
}
