//! Persistent settings and storage directories for PerchWalls.
//! Always kept under %APPDATA%\PerchWalls (never inside the add-on install folder).

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::wallpaper::sources::Section;

pub fn data_dir() -> PathBuf {
    let base = std::env::var_os("PERCHWALLS_DATA_DIR")
        .or_else(|| std::env::var_os("APPDATA"))
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir());
    let dir = if std::env::var_os("PERCHWALLS_DATA_DIR").is_some() {
        base
    } else {
        base.join("PerchWalls")
    };
    let _ = std::fs::create_dir_all(&dir);
    dir
}

pub fn wallpapers_dir() -> PathBuf {
    let dir = data_dir().join("wallpapers");
    let _ = std::fs::create_dir_all(dir.join("small"));
    dir
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub section: Section,
    /// When set, the app automatically applies the day's first wallpaper from this section.
    pub daily: Option<Section>,
    pub width: i32,
    pub height: i32,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            section: Section::Calm,
            daily: None,
            width: 980,
            height: 640,
        }
    }
}

pub fn load() -> AppConfig {
    let path = data_dir().join("config.json");
    std::fs::read(path)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

pub fn save(cfg: &AppConfig) {
    let path = data_dir().join("config.json");
    let part = path.with_extension("json.part");
    if let Ok(bytes) = serde_json::to_vec_pretty(cfg)
        && std::fs::write(&part, bytes).is_ok()
    {
        let _ = std::fs::rename(&part, &path);
    }
}
