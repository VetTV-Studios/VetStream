//! Scene-template generation: writes an OBS 33 scene collection plus
//! a minimal VetStream profile into a portable OBS config tree, so the
//! stripped OBS build starts preconfigured (Twitch Studio-style).
//!
//! The JSON shape mirrors a real OBS 33.0.1 scene collection.
//! Device-specific sources (webcam) are created without a device so
//! OBS prompts for the device on first selection; everything else is
//! ready to stream.

use crate::settings::Settings;
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

const MAIN_CANVAS_UUID: &str = "6c69626f-6273-4c00-9d88-c5136d61696e";

fn uuid(n: u32) -> String {
    format!("00000000-0000-4000-8000-{:012}", n)
}

fn source(n: u32, name: &str, id: &str, settings: Value) -> Value {
    json!({
        "prev_ver": 553648129,
        "name": name,
        "uuid": uuid(n),
        "id": id,
        "versioned_id": id,
        "settings": settings,
        "mixers": 255,
        "sync": 0,
        "flags": 0,
        "volume": 1.0,
        "balance": 0.5,
        "enabled": true,
        "muted": false,
        "push-to-mute": false,
        "push-to-mute-delay": 0,
        "push-to-talk": false,
        "push-to-talk-delay": 0,
        "hotkeys": {},
        "deinterlace_mode": 0,
        "deinterlace_field_order": 0,
        "monitoring_type": 0,
        "monitoring_enabled": false,
        "private_settings": {}
    })
}

fn item(id: u32, name: &str, source_uuid: &str, x: f64, y: f64, sx: f64, sy: f64, bounds_type: u32) -> Value {
    json!({
        "name": name,
        "source_uuid": source_uuid,
        "visible": true,
        "locked": false,
        "rot": 0.0,
        "scale_ref": {"x": 1920.0, "y": 1080.0},
        "align": 5,
        "bounds_type": bounds_type,
        "bounds_align": 0,
        "bounds_crop": false,
        "crop_left": 0, "crop_top": 0, "crop_right": 0, "crop_bottom": 0,
        "id": id,
        "group_item_backup": false,
        "pos": {"x": x, "y": y},
        "pos_rel": {"x": -1.7777777910232544, "y": -1.0},
        "scale": {"x": sx, "y": sy},
        "scale_rel": {"x": 1.0, "y": 1.0},
        "bounds": {"x": if bounds_type == 2 { 1920.0 } else { 0.0 }, "y": if bounds_type == 2 { 1080.0 } else { 0.0 }},
        "bounds_rel": {"x": 0.0, "y": 0.0},
        "scale_filter": "disable",
        "blend_method": "default",
        "blend_type": "normal",
        "show_transition": {"duration": 300},
        "hide_transition": {"duration": 300},
        "private_settings": {}
    })
}

fn scene(n: u32, name: &str, items: Vec<Value>) -> Value {
    let id_counter = items.len() as u32;
    json!({
        "prev_ver": 553648129,
        "name": name,
        "uuid": uuid(n),
        "id": "scene",
        "versioned_id": "scene",
        "settings": {"id_counter": id_counter, "custom_size": false, "items": items},
        "mixers": 0,
        "sync": 0,
        "flags": 0,
        "volume": 1.0,
        "balance": 0.5,
        "enabled": true,
        "muted": false,
        "push-to-mute": false,
        "push-to-mute-delay": 0,
        "push-to-talk": false,
        "push-to-talk-delay": 0,
        "hotkeys": {"OBSBasic.SelectScene": []},
        "deinterlace_mode": 0,
        "deinterlace_field_order": 0,
        "monitoring_type": 0,
        "monitoring_enabled": false,
        "canvas_uuid": MAIN_CANVAS_UUID,
        "private_settings": {}
    })
}

/// Build the VetStream scene collection value (OBS 33 format).
pub fn scene_collection(s: &Settings) -> Value {
    // Shared sources (ids stable across templates).
    let game = source(1, "Game Capture", "game_capture", json!({"capture_mode": "any_fullscreen"}));
    let webcam = source(2, "Webcam (choose device)", "dshow_input", json!({}));
    let display = source(3, "Display Capture", "monitor_capture", json!({}));
    let mic = source(4, "Microphone", "wasapi_input_capture", json!({"device_id": "default"}));
    let desktop = source(5, "Desktop Audio", "wasapi_output_capture", json!({"device_id": "default"}));

    let bg = |n: u32, name: &str, color: u64| {
        source(n, name, "color_source", json!({"color": color, "width": 1920, "height": 1080}))
    };
    let text = |n: u32, name: &str, value: &str| {
        source(n, name, "text_ft2_source_v2", json!({
            "text": value,
            "font": {"face": "Arial", "size": 96, "style": "Bold", "flags": 0},
            "color1": 4294967295u64, "color2": 4294967295u64
        }))
    };

    let starting_bg = bg(10, "Background - Starting", 0xFF1E1F22);
    let starting_tx = text(11, "Starting Text", &s.starting_text);
    let brb_bg = bg(12, "Background - BRB", 0xFF1E1F22);
    let brb_tx = text(13, "BRB Text", &s.brb_text);
    let ending_bg = bg(14, "Background - Ending", 0xFF1E1F22);
    let ending_tx = text(15, "Ending Text", &s.ending_text);

    let info_scene = |n: u32, name: &str, bg_src: &Value, tx_src: &Value| {
        scene(n, name, vec![
            item(1, bg_src["name"].as_str().unwrap(), bg_src["uuid"].as_str().unwrap(), 0.0, 0.0, 1.0, 1.0, 2),
            item(2, tx_src["name"].as_str().unwrap(), tx_src["uuid"].as_str().unwrap(), 660.0, 490.0, 1.0, 1.0, 0),
            item(3, "Microphone", &uuid(4), 0.0, 0.0, 1.0, 1.0, 0),
            item(4, "Desktop Audio", &uuid(5), 0.0, 0.0, 1.0, 1.0, 0),
        ])
    };

    let scenes = vec![
        info_scene(20, "Starting Soon", &starting_bg, &starting_tx),
        scene(21, "Game + Webcam", vec![
            item(1, "Game Capture", &uuid(1), 0.0, 0.0, 1.0, 1.0, 2),
            item(2, "Webcam (choose device)", &uuid(2), 1480.0, 760.0, 0.4, 0.4, 0),
            item(3, "Microphone", &uuid(4), 0.0, 0.0, 1.0, 1.0, 0),
            item(4, "Desktop Audio", &uuid(5), 0.0, 0.0, 1.0, 1.0, 0),
        ]),
        scene(22, "Just Chatting", vec![
            item(1, "Display Capture", &uuid(3), 0.0, 0.0, 1.0, 1.0, 2),
            item(2, "Webcam (choose device)", &uuid(2), 480.0, 270.0, 0.9, 0.9, 0),
            item(3, "Microphone", &uuid(4), 0.0, 0.0, 1.0, 1.0, 0),
            item(4, "Desktop Audio", &uuid(5), 0.0, 0.0, 1.0, 1.0, 0),
        ]),
        info_scene(23, "Be Right Back", &brb_bg, &brb_tx),
        info_scene(24, "Ending", &ending_bg, &ending_tx),
    ];

    let names = ["Starting Soon", "Game + Webcam", "Just Chatting", "Be Right Back", "Ending"];
    let mut sources = vec![game, webcam, display, mic, desktop, starting_bg, starting_tx, brb_bg, brb_tx, ending_bg, ending_tx];
    sources.extend(scenes);

    json!({
        "name": "VetStream",
        "sources": sources,
        "groups": [],
        "scene_order": names.iter().map(|n| json!({"name": n})).collect::<Vec<_>>(),
        "current_scene": "Starting Soon",
        "current_program_scene": "Starting Soon",
        "canvases": [],
        "current_transition": "Fade",
        "transition_duration": 300,
        "transitions": [],
        "quick_transitions": [
            {"name": "Cut", "duration": 300, "hotkeys": [], "id": 1, "fade_to_black": false},
            {"name": "Fade", "duration": 300, "hotkeys": [], "id": 2, "fade_to_black": false}
        ],
        "saved_projectors": [],
        "preview_locked": false,
        "scaling_enabled": false,
        "scaling_level": 0,
        "scaling_off_x": 0,
        "scaling_off_y": 0,
        "modules": {},
        "resolution": {"x": s.base_width, "y": s.base_height},
        "version": 2
    })
}

/// OBS profile stream service file for the first enabled destination.
/// Returns None when no destination is enabled or no key is saved -
/// the caller reports that instead of writing a broken service.
pub fn service_json(server: &str, key: &str) -> Value {
    json!({
        "type": "rtmp_custom",
        "settings": { "server": server, "key": key, "use_auth": false }
    })
}

/// Minimal basic.ini for the VetStream profile (encoder-agnostic bits;
/// OBS fills the rest on first run).
pub fn basic_ini(s: &Settings) -> String {
    format!(
        "[General]\nName=VetStream\n[Video]\nBaseCX={}\nBaseCY={}\nOutputCX={}\nOutputCY={}\nFPSCommon={}\n[Output]\nMode=Simple\n[SimpleOutput]\nVBitrate={}\n",
        s.base_width, s.base_height, s.base_width, s.base_height, s.fps, s.bitrate_kbps
    )
}

/// obs-websocket server config so the launcher can control OBS
/// (start/stop streaming, scene switching) after launch.
pub fn websocket_config(password: &str) -> Value {
    json!({
        "alerts_enabled": false,
        "auth_required": true,
        "first_load": false,
        "server_enabled": true,
        "server_password": password,
        "server_port": 4455
    })
}

/// Write profile + scene collection into a portable OBS config tree:
/// `<config_root>/obs-studio/basic/{profiles/VetStream,scenes}`.
/// Returns the paths written.
pub fn write_portable_config(config_root: &Path, s: &Settings, first_service: Option<(&str, &str)>, websocket_password: Option<&str>) -> Result<Vec<PathBuf>, String> {
    let basic = config_root.join("obs-studio").join("basic");
    let profile = basic.join("profiles").join("VetStream");
    let scenes = basic.join("scenes");
    std::fs::create_dir_all(&profile).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&scenes).map_err(|e| e.to_string())?;

    let mut written = Vec::new();
    let scenes_path = scenes.join("VetStream.json");
    std::fs::write(&scenes_path, serde_json::to_string_pretty(&scene_collection(s)).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    written.push(scenes_path);

    let ini_path = profile.join("basic.ini");
    std::fs::write(&ini_path, basic_ini(s)).map_err(|e| e.to_string())?;
    written.push(ini_path);

    if let Some((server, key)) = first_service {
        let svc_path = profile.join("service.json");
        std::fs::write(&svc_path, serde_json::to_string_pretty(&service_json(server, key)).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
        written.push(svc_path);
    }

    if let Some(password) = websocket_password {
        let ws_dir = config_root.join("obs-studio").join("plugin_config").join("obs-websocket");
        std::fs::create_dir_all(&ws_dir).map_err(|e| e.to_string())?;
        let ws_path = ws_dir.join("config.json");
        std::fs::write(&ws_path, serde_json::to_string_pretty(&websocket_config(password)).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
        written.push(ws_path);
    }

    // OBS "portable mode" marker lives next to the binaries; the
    // launcher passes --portable explicitly, so no marker file here.
    let mut map = Map::new();
    map.insert("written".into(), json!(written.len()));
    Ok(written)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collection_has_five_scenes_in_order() {
        let c = scene_collection(&Settings::default());
        let order: Vec<&str> = c["scene_order"].as_array().unwrap().iter().map(|v| v["name"].as_str().unwrap()).collect();
        assert_eq!(order, ["Starting Soon", "Game + Webcam", "Just Chatting", "Be Right Back", "Ending"]);
        assert_eq!(c["current_scene"], "Starting Soon");
        let scenes: Vec<&Value> = c["sources"].as_array().unwrap().iter().filter(|s| s["id"] == "scene").collect();
        assert_eq!(scenes.len(), 5);
    }

    #[test]
    fn collection_sources_cover_capture_and_audio() {
        let c = scene_collection(&Settings::default());
        let ids: Vec<&str> = c["sources"].as_array().unwrap().iter().map(|s| s["id"].as_str().unwrap()).collect();
        for needed in ["game_capture", "dshow_input", "monitor_capture", "wasapi_input_capture", "wasapi_output_capture", "color_source", "text_ft2_source_v2"] {
            assert!(ids.contains(&needed), "missing source id {needed}");
        }
        // Template texts come from settings.
        let texts: Vec<&str> = c["sources"].as_array().unwrap().iter()
            .filter_map(|s| s["settings"]["text"].as_str()).collect();
        assert!(texts.contains(&"Starting Soon"));
        assert!(texts.contains(&"Be Right Back"));
    }

    #[test]
    fn write_portable_config_writes_expected_files() {
        let dir = std::env::temp_dir().join("vetstream-test-portable");
        let s = Settings::default();
        let written = write_portable_config(&dir, &s, Some(("rtmp://rtmp.rumble.com/live", "TESTKEY")), Some("ws-test-password")).unwrap();
        assert_eq!(written.len(), 4);
        let ws = std::fs::read_to_string(dir.join("obs-studio/plugin_config/obs-websocket/config.json")).unwrap();
        assert!(ws.contains("\"server_enabled\": true") && ws.contains("ws-test-password"));
        let scenes = std::fs::read_to_string(dir.join("obs-studio/basic/scenes/VetStream.json")).unwrap();
        let parsed: Value = serde_json::from_str(&scenes).unwrap();
        assert_eq!(parsed["name"], "VetStream");
        let svc = std::fs::read_to_string(dir.join("obs-studio/basic/profiles/VetStream/service.json")).unwrap();
        assert!(svc.contains("rtmp_custom") && svc.contains("TESTKEY"));
        let _ = std::fs::remove_dir_all(dir);
    }
}
