#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod obs_ws;
mod settings;
mod stream_keys;
mod templates;

use settings::Settings;
use std::net::{SocketAddr, TcpStream};
use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;
use tauri::{Manager, State};

struct AppState {
    settings_path: PathBuf,
    config_dir: PathBuf,
}

fn key_store(state: &AppState) -> stream_keys::KeyStore {
    stream_keys::KeyStore::new(state.config_dir.clone())
}

const WS_PASSWORD_KEY: &str = "__obs_websocket";

/// Per-install obs-websocket password, stored DPAPI-encrypted like
/// stream keys and written into the generated OBS profile config.
fn ensure_ws_password(state: &AppState) -> Result<String, String> {
    let store = key_store(state);
    if let Some(existing) = store.get(WS_PASSWORD_KEY) {
        return Ok(existing);
    }
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0);
    let mut x = nanos ^ ((std::process::id() as u64) << 32) ^ 0x9e37_79b9_7f4a_7c15;
    let mut password = String::from("vs-");
    for _ in 0..3 {
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        password.push_str(&format!("{:016x}", x.wrapping_mul(0x2545_f491_4f6c_dd1d)));
    }
    store.set(WS_PASSWORD_KEY, &password)?;
    Ok(password)
}

fn ws_password(state: &AppState) -> Result<String, String> {
    key_store(state).get(WS_PASSWORD_KEY).ok_or_else(|| "no obs-websocket password yet - generate the OBS setup first".to_string())
}

/// Find the stripped OBS executable: explicit setting, then the dev
/// rundir next to the projects, then a stock OBS install.
fn detect_obs(s: &Settings) -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if !s.obs_path.trim().is_empty() {
        candidates.push(PathBuf::from(s.obs_path.trim()));
    }
    // Packaged layout: launcher exe at package root, engine beside it.
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("engine/bin/64bit/obs64.exe"));
            candidates.push(dir.join("bin/64bit/obs64.exe"));
        }
    }
    if let Some(home) = std::env::var_os("USERPROFILE") {
        let home = PathBuf::from(home);
        candidates.push(home.join("vetstream-obs/build_vetstream/rundir/RelWithDebInfo/bin/64bit/obs64.exe"));
        candidates.push(home.join("vetstream/engine/bin/64bit/obs64.exe"));
    }
    candidates.push(PathBuf::from(r"C:\Program Files\obs-studio\bin\64bit\obs64.exe"));
    candidates.into_iter().find(|p| p.is_file())
}

/// Portable config root for an obs64.exe at <root>/bin/64bit/obs64.exe:
/// OBS --portable reads <root>/config/obs-studio.
fn portable_config_root(obs_exe: &PathBuf) -> Option<PathBuf> {
    obs_exe.ancestors().nth(3).map(|root| root.join("config"))
}

#[tauri::command]
fn get_settings(state: State<'_, AppState>) -> Settings {
    Settings::load(&state.settings_path)
}

#[tauri::command]
fn save_settings(state: State<'_, AppState>, settings: Settings) -> Result<(), String> {
    settings.save(&state.settings_path)
}

#[tauri::command]
fn set_stream_key(state: State<'_, AppState>, destination: String, key: String) -> Result<(), String> {
    if key.trim().is_empty() {
        key_store(&state).clear(&destination)
    } else {
        key_store(&state).set(&destination, key.trim())
    }
}

#[tauri::command]
fn stream_keys_present(state: State<'_, AppState>) -> Vec<String> {
    let s = Settings::load(&state.settings_path);
    let store = key_store(&state);
    s.destinations.iter().filter(|d| store.has(&d.name)).map(|d| d.name.clone()).collect()
}

#[tauri::command]
fn detect_obs_path(state: State<'_, AppState>) -> Option<String> {
    let s = Settings::load(&state.settings_path);
    detect_obs(&s).map(|p| p.to_string_lossy().into_owned())
}

/// Generate the VetStream profile + scene templates into the portable
/// config next to the OBS binary. The first enabled destination with
/// a saved key becomes the profile stream service; additional
/// destinations are a v1.x multistream step (OBS outputs plugin).
#[tauri::command]
fn generate_config(state: State<'_, AppState>) -> Result<Vec<String>, String> {
    let s = Settings::load(&state.settings_path);
    let exe = detect_obs(&s).ok_or("OBS executable not found - set its path in Settings")?;
    let root = portable_config_root(&exe).ok_or("cannot derive portable config path from OBS path")?;
    let store = key_store(&state);
    let first = s.enabled_destinations().into_iter()
        .find_map(|d| store.get(&d.name).map(|k| (d.server.clone(), k)));
    let ws_password = ensure_ws_password(&state)?;
    let written = templates::write_portable_config(
        &root, &s, first.as_ref().map(|(srv, k)| (srv.as_str(), k.as_str())), Some(&ws_password),
    )?;
    Ok(written.iter().map(|p| p.to_string_lossy().into_owned()).collect())
}

#[tauri::command]
fn launch_obs(state: State<'_, AppState>, start_streaming: bool) -> Result<(), String> {
    let s = Settings::load(&state.settings_path);
    let exe = detect_obs(&s).ok_or("OBS executable not found - set its path in Settings")?;
    generate_config(state)?;
    let mut args = vec![
        "--portable".to_string(),
        "--profile".into(), "VetStream".into(),
        "--collection".into(), "VetStream".into(),
        "--disable-updater".into(),
    ];
    if start_streaming {
        args.push("--startstreaming".into());
    }
    Command::new(&exe)
        .args(&args)
        .current_dir(exe.parent().ok_or("bad OBS path")?)
        .spawn()
        .map_err(|e| format!("failed to launch OBS: {e}"))?;
    Ok(())
}

/// Cheap liveness probe: is an obs-websocket server listening locally?
#[tauri::command]
fn obs_websocket_reachable() -> bool {
    let addr: SocketAddr = ([127, 0, 0, 1], 4455).into();
    TcpStream::connect_timeout(&addr, Duration::from_millis(300)).is_ok()
}

#[tauri::command]
fn obs_stream_status(state: State<'_, AppState>) -> Result<serde_json::Value, String> {
    obs_ws::request(&ws_password(&state)?, "GetStreamStatus", None)
}

#[tauri::command]
fn obs_start_stream(state: State<'_, AppState>) -> Result<(), String> {
    obs_ws::request(&ws_password(&state)?, "StartStream", None)?;
    Ok(())
}

#[tauri::command]
fn obs_stop_stream(state: State<'_, AppState>) -> Result<(), String> {
    obs_ws::request(&ws_password(&state)?, "StopStream", None)?;
    Ok(())
}

#[tauri::command]
fn obs_set_scene(state: State<'_, AppState>, scene_name: String) -> Result<(), String> {
    obs_ws::request(
        &ws_password(&state)?,
        "SetCurrentProgramScene",
        Some(serde_json::json!({ "sceneName": scene_name })),
    )?;
    Ok(())
}

/// Headless config generation (`vetstream --generate-config [obs64.exe]`),
/// used by installers and benchmarks. Returns true when handled.
fn cli_generate_config(args: &[String]) -> bool {
    let Some(pos) = args.iter().position(|a| a == "--generate-config") else { return false };
    let config_dir = std::env::var_os("APPDATA")
        .map(|p| PathBuf::from(p).join("app.vetstream.desktop"))
        .unwrap_or_else(std::env::temp_dir);
    std::fs::create_dir_all(&config_dir).ok();
    let mut s = Settings::load(&config_dir.join("settings.json"));
    if let Some(exe) = args.get(pos + 1) {
        s.obs_path = exe.clone();
        let _ = s.save(&config_dir.join("settings.json"));
    }
    let state = AppState {
        settings_path: config_dir.join("settings.json"),
        config_dir,
    };
    let exe = match detect_obs(&s) {
        Some(p) => p,
        None => { eprintln!("OBS executable not found"); std::process::exit(2); }
    };
    let root = match portable_config_root(&exe) {
        Some(r) => r,
        None => { eprintln!("cannot derive portable config path"); std::process::exit(2); }
    };
    let store = key_store(&state);
    let first = s.enabled_destinations().into_iter()
        .find_map(|d| store.get(&d.name).map(|k| (d.server.clone(), k)));
    let result = ensure_ws_password(&state).and_then(|ws| {
        templates::write_portable_config(&root, &s, first.as_ref().map(|(a, b)| (a.as_str(), b.as_str())), Some(&ws))
    });
    match result {
        Ok(files) => files.iter().for_each(|f| println!("{}", f.display())),
        Err(e) => { eprintln!("{e}"); std::process::exit(1); }
    }
    true
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if cli_generate_config(&args) {
        return;
    }
    tauri::Builder::default()
        .setup(|app| {
            let config_dir = app.path().app_config_dir().unwrap_or_else(|_| std::env::temp_dir());
            std::fs::create_dir_all(&config_dir).ok();
            app.manage(AppState {
                settings_path: config_dir.join("settings.json"),
                config_dir,
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_settings,
            save_settings,
            set_stream_key,
            stream_keys_present,
            detect_obs_path,
            generate_config,
            launch_obs,
            obs_websocket_reachable,
            obs_stream_status,
            obs_start_stream,
            obs_stop_stream,
            obs_set_scene
        ])
        .build(tauri::generate_context!())
        .expect("error while building VetStream")
        .run(|_, _| {});
}
