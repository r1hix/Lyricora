use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// Shell-owned desktop UI view modes (never cross FFI into `lyricora-core`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ViewMode {
    #[default]
    MiniHud,
    FullOverlay,
    AmbientCanvas,
}

impl ViewMode {
    pub fn window_size(self) -> (f32, f32) {
        match self {
            Self::MiniHud => (480.0, 96.0),
            Self::FullOverlay => (460.0, 640.0),
            Self::AmbientCanvas => (900.0, 620.0),
        }
    }

    pub fn is_resizable(self) -> bool {
        matches!(self, Self::FullOverlay | Self::AmbientCanvas)
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Self::MiniHud => "Mini",
            Self::FullOverlay => "Full",
            Self::AmbientCanvas => "Amb",
        }
    }
}

/// Shell-owned user preferences persisted as JSON (per spec, `lyricora-core` holds no settings).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct DesktopSettings {
    pub always_on_top: bool,
    pub use_native_blur: bool,
    pub view_mode: ViewMode,
    pub prevent_sleep: bool,
}

impl Default for DesktopSettings {
    fn default() -> Self {
        Self {
            always_on_top: true,
            use_native_blur: false,
            view_mode: ViewMode::MiniHud,
            prevent_sleep: false,
        }
    }
}

impl DesktopSettings {
    pub fn load() -> Self {
        Self::load_from(&settings_path())
    }

    pub fn load_from(path: &Path) -> Self {
        fs::read_to_string(path)
            .ok()
            .and_then(|raw| serde_json::from_str::<Self>(&raw).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) -> std::io::Result<()> {
        self.save_to(&settings_path())
    }

    pub fn save_to(&self, path: &Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let payload = serde_json::to_string_pretty(self)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        let tmp = path.with_extension("json.tmp");
        fs::write(&tmp, payload)?;
        fs::rename(tmp, path)?;
        Ok(())
    }
}

/// Host-provided persistent cache directory passed to `LyricoraCore::new(cache_dir)`.
pub fn cache_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            return PathBuf::from(local).join("Lyricora").join("cache");
        }
    }

    #[cfg(target_os = "macos")]
    {
        if let Some(home) = std::env::var_os("HOME") {
            return PathBuf::from(home)
                .join("Library")
                .join("Caches")
                .join("Lyricora");
        }
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        if let Some(xdg) = std::env::var_os("XDG_CACHE_HOME").filter(|v| !v.is_empty()) {
            return PathBuf::from(xdg).join("lyricora");
        }
        if let Some(home) = std::env::var_os("HOME") {
            return PathBuf::from(home).join(".cache").join("lyricora");
        }
    }

    std::env::temp_dir().join("lyricora-cache")
}

/// Shell-owned settings file path.
pub fn settings_path() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        if let Some(appdata) = std::env::var_os("APPDATA") {
            return PathBuf::from(appdata).join("Lyricora").join("settings.json");
        }
    }

    #[cfg(target_os = "macos")]
    {
        if let Some(home) = std::env::var_os("HOME") {
            return PathBuf::from(home)
                .join("Library")
                .join("Application Support")
                .join("Lyricora")
                .join("settings.json");
        }
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME").filter(|v| !v.is_empty()) {
            return PathBuf::from(xdg).join("lyricora").join("settings.json");
        }
        if let Some(home) = std::env::var_os("HOME") {
            return PathBuf::from(home)
                .join(".config")
                .join("lyricora")
                .join("settings.json");
        }
    }

    std::env::temp_dir().join("lyricora-settings.json")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_roundtrip_and_missing_file_default() {
        let dir = std::env::temp_dir().join(format!(
            "lyricora-desktop-settings-test-{}",
            std::process::id()
        ));
        let path = dir.join("settings.json");
        let _ = fs::remove_dir_all(&dir);

        assert_eq!(DesktopSettings::load_from(&path), DesktopSettings::default());

        let custom = DesktopSettings {
            always_on_top: false,
            use_native_blur: true,
            view_mode: ViewMode::AmbientCanvas,
            prevent_sleep: true,
        };
        custom.save_to(&path).unwrap();
        assert_eq!(DesktopSettings::load_from(&path), custom);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn cache_and_settings_paths_are_non_empty() {
        assert!(!cache_dir().as_os_str().is_empty());
        assert!(!settings_path().as_os_str().is_empty());
    }
}
