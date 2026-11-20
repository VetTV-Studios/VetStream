use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// VetStream launcher settings. Stream keys are NOT stored here; they
/// live in the DPAPI-encrypted key file (see stream_keys.rs).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Settings {
    pub wizard_done: bool,
    /// Path to the stripped OBS executable (obs64.exe). Empty = auto-detect.
    pub obs_path: String,
    /// Video bitrate for streaming, kbps.
    pub bitrate_kbps: u32,
    /// Encoder preference: "auto" (NVENC > QSV > x264), "nvenc", "qsv", "x264".
    pub encoder: String,
    pub base_width: u32,
    pub base_height: u32,
    pub fps: u32,
    /// Overlay headline texts used by the scene templates.
    pub starting_text: String,
    pub brb_text: String,
    pub ending_text: String,
    pub destinations: Vec<Destination>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct Destination {
    pub name: String,
    /// "x", "rumble", "twitch", or "custom".
    pub kind: String,
    /// Ingest server URL (rtmp:// or rtmps://), without the stream key.
    pub server: String,
    pub enabled: bool,
}

impl Destination {
    pub fn presets() -> Vec<Self> {
        vec![
            Self { name: "X".into(), kind: "x".into(), server: "rtmps://rtmp-ams.pscp.tv:443/x".into(), enabled: false },
            Self { name: "Rumble".into(), kind: "rumble".into(), server: "rtmp://rtmp.rumble.com/live".into(), enabled: false },
            Self { name: "Twitch".into(), kind: "twitch".into(), server: "rtmp://live.twitch.tv/app".into(), enabled: false },
        ]
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            wizard_done: false,
            obs_path: String::new(),
            bitrate_kbps: 6000,
            encoder: "auto".into(),
            base_width: 1920,
            base_height: 1080,
            fps: 60,
            starting_text: "Starting Soon".into(),
            brb_text: "Be Right Back".into(),
            ending_text: "Thanks for Watching".into(),
            destinations: Destination::presets(),
        }
    }
}

impl Settings {
    pub fn validate(&self) -> Result<(), String> {
        if !(1000..=20000).contains(&self.bitrate_kbps) {
            return Err("bitrate_kbps must be between 1000 and 20000".into());
        }
        if !matches!(self.encoder.as_str(), "auto" | "nvenc" | "qsv" | "x264") {
            return Err("encoder must be auto, nvenc, qsv, or x264".into());
        }
        if !(15..=240).contains(&self.fps) {
            return Err("fps must be between 15 and 240".into());
        }
        for d in &self.destinations {
            if d.name.trim().is_empty() {
                return Err("destination name must not be empty".into());
            }
            if d.enabled && !d.server.starts_with("rtmp://") && !d.server.starts_with("rtmps://") {
                return Err(format!("destination '{}' has an invalid server URL", d.name));
            }
        }
        Ok(())
    }

    pub fn enabled_destinations(&self) -> Vec<&Destination> {
        self.destinations.iter().filter(|d| d.enabled).collect()
    }

    pub fn load(path: &PathBuf) -> Self {
        let mut settings = match std::fs::read_to_string(path) {
            Ok(text) => serde_json::from_str(&text).unwrap_or_default(),
            Err(_) => Self::default(),
        };
        if settings.destinations.is_empty() {
            settings.destinations = Destination::presets();
        }
        settings
    }

    pub fn save(&self, path: &PathBuf) -> Result<(), String> {
        self.validate()?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(path, text).map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_sane_and_valid() {
        let s = Settings::default();
        assert_eq!(s.bitrate_kbps, 6000);
        assert_eq!(s.destinations.len(), 3);
        assert!(s.destinations.iter().all(|d| !d.enabled));
        assert!(s.validate().is_ok());
    }

    #[test]
    fn rejects_bad_values() {
        let mut s = Settings::default();
        s.encoder = "quantum".into();
        assert!(s.validate().is_err());
        let mut s = Settings::default();
        s.destinations[0].enabled = true;
        s.destinations[0].server = "https://example.com".into();
        assert!(s.validate().is_err());
    }

    #[test]
    fn empty_destinations_backfilled_on_load() {
        let dir = std::env::temp_dir().join("vetstream-test-settings");
        let path = dir.join("settings.json");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(&path, r#"{"destinations":[]}"#).unwrap();
        let s = Settings::load(&path);
        assert_eq!(s.destinations.len(), 3);
        assert_eq!(s.destinations[1].name, "Rumble");
        let _ = std::fs::remove_dir_all(dir);
    }
}
