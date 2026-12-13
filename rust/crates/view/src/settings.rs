//! Persistent game settings for `sky-view`.
//!
//! The file is a tiny `key=value` config so the view does not need another
//! dependency. The default frame cap is 60 FPS.

use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FpsCap {
    Fps30,
    Fps60,
    Fps90,
    Fps120,
    Unlimited,
}

impl FpsCap {
    const ALL: [FpsCap; 5] = [
        FpsCap::Fps30,
        FpsCap::Fps60,
        FpsCap::Fps90,
        FpsCap::Fps120,
        FpsCap::Unlimited,
    ];

    pub fn label(self) -> &'static str {
        match self {
            FpsCap::Fps30 => "30",
            FpsCap::Fps60 => "60",
            FpsCap::Fps90 => "90",
            FpsCap::Fps120 => "120",
            FpsCap::Unlimited => "Unlimited",
        }
    }

    pub fn limit(self) -> Option<u32> {
        match self {
            FpsCap::Fps30 => Some(30),
            FpsCap::Fps60 => Some(60),
            FpsCap::Fps90 => Some(90),
            FpsCap::Fps120 => Some(120),
            FpsCap::Unlimited => None,
        }
    }

    pub fn cycle(self, delta: i32) -> Self {
        let index = Self::ALL.iter().position(|&cap| cap == self).unwrap_or(1) as i32;
        let next = (index + delta).rem_euclid(Self::ALL.len() as i32) as usize;
        Self::ALL[next]
    }

    fn as_str(self) -> &'static str {
        match self {
            FpsCap::Fps30 => "30",
            FpsCap::Fps60 => "60",
            FpsCap::Fps90 => "90",
            FpsCap::Fps120 => "120",
            FpsCap::Unlimited => "unlimited",
        }
    }

    fn from_str(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|cap| cap.as_str() == value)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Quality {
    Low,
    Medium,
    High,
}

impl Quality {
    const ALL: [Quality; 3] = [Quality::Low, Quality::Medium, Quality::High];

    pub fn label(self) -> &'static str {
        match self {
            Quality::Low => "Low",
            Quality::Medium => "Medium",
            Quality::High => "High",
        }
    }

    pub fn cycle(self, delta: i32) -> Self {
        let index = Self::ALL
            .iter()
            .position(|&quality| quality == self)
            .unwrap_or(2) as i32;
        let next = (index + delta).rem_euclid(Self::ALL.len() as i32) as usize;
        Self::ALL[next]
    }

    fn as_str(self) -> &'static str {
        match self {
            Quality::Low => "low",
            Quality::Medium => "medium",
            Quality::High => "high",
        }
    }

    fn from_str(value: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|quality| quality.as_str() == value)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Settings {
    pub fps_cap: FpsCap,
    pub quality: Quality,
    pub vision: bool,
    pub memory: bool,
    pub fullscreen: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            fps_cap: FpsCap::Fps60,
            quality: Quality::High,
            vision: true,
            memory: true,
            fullscreen: false,
        }
    }
}

impl Settings {
    pub fn glows(&self) -> bool {
        self.quality != Quality::Low
    }

    pub fn vignette(&self) -> bool {
        self.quality == Quality::High
    }

    pub fn contact_shadows(&self) -> bool {
        self.quality != Quality::Low
    }

    pub fn dynamic_lights(&self) -> bool {
        self.quality != Quality::Low
    }

    pub fn load() -> Self {
        Self::load_from(&settings_path())
    }

    pub fn load_from(path: &Path) -> Self {
        let mut settings = Self::default();
        let Ok(text) = fs::read_to_string(path) else {
            return settings;
        };

        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            match key.trim() {
                "fps_cap" => {
                    if let Some(cap) = FpsCap::from_str(value.trim()) {
                        settings.fps_cap = cap;
                    }
                }
                "quality" => {
                    if let Some(quality) = Quality::from_str(value.trim()) {
                        settings.quality = quality;
                    }
                }
                "vision" => settings.vision = parse_bool(value.trim()),
                "memory" => settings.memory = parse_bool(value.trim()),
                "fullscreen" => settings.fullscreen = parse_bool(value.trim()),
                _ => {}
            }
        }
        settings
    }

    pub fn save(&self) {
        self.save_to(&settings_path());
    }

    pub fn save_to(&self, path: &Path) {
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let text = format!(
            "fps_cap={}\nquality={}\nvision={}\nmemory={}\nfullscreen={}\n",
            self.fps_cap.as_str(),
            self.quality.as_str(),
            self.vision,
            self.memory,
            self.fullscreen
        );
        let _ = fs::write(path, text);
    }
}

fn parse_bool(value: &str) -> bool {
    matches!(
        value.to_ascii_lowercase().as_str(),
        "1" | "true" | "yes" | "on"
    )
}

fn settings_path() -> PathBuf {
    if let Some(dir) = std::env::var_os("XDG_CONFIG_HOME") {
        return PathBuf::from(dir).join("sky-hopper").join("settings.ini");
    }
    if let Some(home) = std::env::var_os("HOME") {
        return PathBuf::from(home)
            .join(".config")
            .join("sky-hopper")
            .join("settings.ini");
    }
    if let Some(appdata) = std::env::var_os("APPDATA") {
        return PathBuf::from(appdata)
            .join("sky-hopper")
            .join("settings.ini");
    }
    PathBuf::from("sky-hopper-settings.ini")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fps_cap_cycles_and_keeps_a_60_default() {
        assert_eq!(Settings::default().fps_cap, FpsCap::Fps60);
        assert_eq!(FpsCap::Fps60.cycle(1), FpsCap::Fps90);
        assert_eq!(FpsCap::Fps60.cycle(-1), FpsCap::Fps30);
        assert_eq!(FpsCap::Unlimited.cycle(1), FpsCap::Fps30);
        assert_eq!(FpsCap::Fps60.limit(), Some(60));
        assert_eq!(FpsCap::Unlimited.limit(), None);
    }

    #[test]
    fn quality_cycles_between_presets() {
        assert_eq!(Quality::High.cycle(1), Quality::Low);
        assert_eq!(Quality::Low.cycle(-1), Quality::High);
        assert_eq!(Quality::Medium.cycle(1), Quality::High);
    }

    #[test]
    fn settings_round_trip_through_a_file() {
        let mut path = std::env::temp_dir();
        path.push(format!("sky-hopper-settings-{}.ini", std::process::id()));

        let settings = Settings {
            fps_cap: FpsCap::Fps120,
            quality: Quality::Medium,
            vision: false,
            memory: true,
            fullscreen: true,
        };
        settings.save_to(&path);
        let loaded = Settings::load_from(&path);

        assert_eq!(loaded.fps_cap, FpsCap::Fps120);
        assert_eq!(loaded.quality, Quality::Medium);
        assert!(!loaded.vision);
        assert!(loaded.memory);
        assert!(loaded.fullscreen);

        let _ = std::fs::remove_file(path);
    }
}
