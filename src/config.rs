//! Wired-only TOML configuration (`~/.config/cadence/v2.toml`).
//!
//! Every field here actively drives runtime behavior. Zero dead settings.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::calculus::{Activity, PaceConfig};
use crate::ledger::CorrectionMode;

/// Built-in terminal palette selection (Sanzo Wada / Strop / Alder family).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ThemeName {
    #[serde(alias = "dark")]
    Copper,
    #[serde(alias = "light")]
    CopperLight,
    Hone,
    Kiln,
    Slate,
    Terminal,
}

impl ThemeName {
    #[must_use]
    pub const fn short_name(self) -> &'static str {
        match self {
            Self::Copper => "Copper",
            Self::CopperLight => "Copper Light",
            Self::Hone => "Hone",
            Self::Kiln => "Kiln",
            Self::Slate => "Slate",
            Self::Terminal => "Terminal",
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Copper => "Copper (Wada dark)",
            Self::CopperLight => "Copper Light (Alder)",
            Self::Hone => "Hone (graphite · amber)",
            Self::Kiln => "Kiln (charcoal · terracotta)",
            Self::Slate => "Slate (low-chroma · brass)",
            Self::Terminal => "Terminal (native)",
        }
    }

    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Copper => Self::CopperLight,
            Self::CopperLight => Self::Hone,
            Self::Hone => Self::Kiln,
            Self::Kiln => Self::Slate,
            Self::Slate => Self::Terminal,
            Self::Terminal => Self::Copper,
        }
    }

    #[must_use]
    pub const fn prev(self) -> Self {
        match self {
            Self::Copper => Self::Terminal,
            Self::CopperLight => Self::Copper,
            Self::Hone => Self::CopperLight,
            Self::Kiln => Self::Hone,
            Self::Slate => Self::Kiln,
            Self::Terminal => Self::Slate,
        }
    }
}

/// Preferred practice text scale (2x native `DECDHL` when supported).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TextSize {
    Auto,
    Large,
    Normal,
}

impl TextSize {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Auto => "auto (2x when it fits)",
            Self::Large => "large (prefer 2x)",
            Self::Normal => "normal (1x)",
        }
    }

    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Auto => Self::Large,
            Self::Large => Self::Normal,
            Self::Normal => Self::Auto,
        }
    }

    #[must_use]
    pub const fn prev(self) -> Self {
        match self {
            Self::Auto => Self::Normal,
            Self::Large => Self::Auto,
            Self::Normal => Self::Large,
        }
    }
}

/// Local files/directories synced directly into daily activities and unified skill tracking.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SourcesConfig {
    pub code: Vec<String>,
    pub prose: Vec<String>,
    pub shell: Vec<String>,
}

/// Complete user configuration. Every field is wired to product behavior.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    /// Daily session target duration in minutes (`5..=60`).
    pub daily_minutes: u16,
    /// Enabled daily activities scheduled via Law IV deficit round-robin.
    pub activities: Vec<Activity>,
    /// Accuracy target percentage (`90..=100`) governing Law VI pace hysteresis.
    pub accuracy_target_pct: u8,
    /// Whether mistypes must be fixed before advancing (`required`) or flow forward (`flow`).
    pub correction_mode: CorrectionMode,
    /// Color palette (`dark`, `light`, `terminal`).
    pub theme: ThemeName,
    /// Practice canvas text size (`auto`, `large`, `normal`).
    pub text_size: TextSize,
    /// Show live net WPM & pace target during practice.
    pub show_live_pace: bool,
    /// Local code/prose/shell sources scanned into daily practice.
    pub sources: SourcesConfig,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            daily_minutes: 15,
            activities: Activity::ALL.to_vec(),
            accuracy_target_pct: 98,
            correction_mode: CorrectionMode::Required,
            theme: ThemeName::Copper,
            text_size: TextSize::Auto,
            show_live_pace: true,
            sources: SourcesConfig::default(),
        }
    }
}

/// Errors loading or saving configuration.
#[derive(Debug)]
pub enum ConfigError {
    Io(io::Error),
    Parse(String),
    Serialize(String),
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => write!(f, "config I/O error: {e}"),
            Self::Parse(e) => write!(f, "config parse error: {e}"),
            Self::Serialize(e) => write!(f, "config serialize error: {e}"),
        }
    }
}

impl std::error::Error for ConfigError {}

impl Config {
    /// Normalize bounds so loaded configs are always safe for all Calculus laws.
    pub fn normalize(&mut self) {
        self.daily_minutes = self.daily_minutes.clamp(5, 60);
        self.accuracy_target_pct = self.accuracy_target_pct.clamp(90, 100);
        if self.activities.is_empty() {
            self.activities = Activity::ALL.to_vec();
        } else {
            let mut dedup = Vec::with_capacity(self.activities.len());
            for &a in &self.activities {
                if !dedup.contains(&a) {
                    dedup.push(a);
                }
            }
            self.activities = dedup;
        }
    }

    #[must_use]
    pub fn daily_seconds(&self) -> u64 {
        u64::from(self.daily_minutes).saturating_mul(60)
    }

    #[must_use]
    pub const fn pace_config(&self) -> PaceConfig {
        PaceConfig::from_target_pct(self.accuracy_target_pct)
    }

    /// Toggle an activity in the enabled set (never leaves the list empty).
    pub fn toggle_activity(&mut self, activity: Activity) {
        if let Some(pos) = self.activities.iter().position(|&a| a == activity) {
            if self.activities.len() > 1 {
                self.activities.remove(pos);
            }
        } else {
            self.activities.push(activity);
            self.activities.sort_by_key(|a| a.id());
        }
    }

    /// Load config from `path`, returning defaults if the file does not exist yet.
    pub fn load_or_default(path: &Path) -> Result<Self, ConfigError> {
        match fs::read_to_string(path) {
            Ok(raw) => {
                let mut cfg: Self =
                    toml::from_str(&raw).map_err(|e| ConfigError::Parse(e.to_string()))?;
                cfg.normalize();
                Ok(cfg)
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(ConfigError::Io(e)),
        }
    }

    /// Synchronously save config atomically via temp file + rename.
    pub fn save(&self, path: &Path) -> Result<(), ConfigError> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(ConfigError::Io)?;
        }
        let encoded =
            toml::to_string_pretty(self).map_err(|e| ConfigError::Serialize(e.to_string()))?;
        let tmp = path.with_extension("toml.tmp");
        fs::write(&tmp, encoded).map_err(ConfigError::Io)?;
        fs::rename(&tmp, path).map_err(ConfigError::Io)?;
        Ok(())
    }
}

/// Default config path (`~/.config/cadence/v2.toml`).
#[must_use]
pub fn default_config_path() -> PathBuf {
    if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME")
        && !xdg.is_empty()
    {
        return PathBuf::from(xdg).join("cadence/v2.toml");
    }
    home_dir().join(".config/cadence/v2.toml")
}

/// Default SQLite profile path (`~/.local/share/cadence/v2.sqlite`).
#[must_use]
pub fn default_db_path() -> PathBuf {
    if let Some(xdg) = std::env::var_os("XDG_DATA_HOME")
        && !xdg.is_empty()
    {
        return PathBuf::from(xdg).join("cadence/v2.sqlite");
    }
    home_dir().join(".local/share/cadence/v2.sqlite")
}

/// Expand leading `~/` against `$HOME`.
#[must_use]
pub fn expand_tilde(raw: &str) -> PathBuf {
    if let Some(rest) = raw.strip_prefix("~/") {
        home_dir().join(rest)
    } else if raw == "~" {
        home_dir()
    } else {
        PathBuf::from(raw)
    }
}

fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .filter(|v| !v.is_empty())
        .map_or_else(|| PathBuf::from("."), PathBuf::from)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn config_round_trip_and_normalization() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("v2.toml");
        let mut cfg = Config {
            daily_minutes: 20,
            accuracy_target_pct: 97,
            show_live_pace: false,
            theme: ThemeName::CopperLight,
            text_size: TextSize::Large,
            correction_mode: CorrectionMode::Flow,
            activities: vec![Activity::Code, Activity::Shell],
            sources: SourcesConfig {
                code: vec!["~/workspace/demo/src".into()],
                prose: vec![],
                shell: vec![],
            },
        };
        cfg.save(&path).unwrap();
        let loaded = Config::load_or_default(&path).unwrap();
        assert_eq!(cfg, loaded);

        cfg.daily_minutes = 1;
        cfg.accuracy_target_pct = 50;
        cfg.activities.clear();
        cfg.normalize();
        assert_eq!(cfg.daily_minutes, 5);
        assert_eq!(cfg.accuracy_target_pct, 90);
        assert_eq!(cfg.activities.len(), 6);

        // Legacy v2.0.0 "dark"/"light" theme aliases still deserialize cleanly.
        let legacy: Config = toml::from_str("theme = \"dark\"\n").unwrap();
        assert_eq!(legacy.theme, ThemeName::Copper);
        let legacy_light: Config = toml::from_str("theme = \"light\"\n").unwrap();
        assert_eq!(legacy_light.theme, ThemeName::CopperLight);
    }
}
