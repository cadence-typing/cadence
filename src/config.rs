//! Wired-only TOML configuration (`~/.config/cadence/v2.toml`).
//!
//! Every field here actively drives runtime behavior. Zero dead settings.

use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tauten::cap::{ReadDir, WriteDir};
use tauten::durable::{PublishStorage, StorageError, publish_atomic};

use crate::calculus::{Activity, PaceConfig};
use crate::ledger::CorrectionMode;

/// Validated daily session duration in minutes (`5..=60`).
#[tauten::refined(value >= 5 && value <= 60, serde)]
#[tauten::persisted]
pub struct DailyMinutes(u16);

impl DailyMinutes {
    pub const DEFAULT: Self = Self::lit::<15>();
    pub const MIN: Self = Self::lit::<5>();
    pub const MAX: Self = Self::lit::<60>();

    #[must_use]
    pub const fn clamped(raw: u16) -> Self {
        let bounded = if raw < 5 {
            5
        } else if raw > 60 {
            60
        } else {
            raw
        };
        match Self::try_new(bounded) {
            Some(v) => v,
            None => Self::DEFAULT,
        }
    }

    #[must_use]
    pub const fn step_up(self) -> Self {
        Self::clamped(self.get().saturating_add(5))
    }

    #[must_use]
    pub const fn step_down(self) -> Self {
        Self::clamped(self.get().saturating_sub(5))
    }
}

/// Validated accuracy target percentage (`90..=100`) governing Law VI pace hysteresis.
#[tauten::refined(value >= 90 && value <= 100, serde)]
#[tauten::persisted]
pub struct AccuracyTargetPct(u8);

impl AccuracyTargetPct {
    pub const DEFAULT: Self = Self::lit::<98>();
    pub const MIN: Self = Self::lit::<90>();
    pub const MAX: Self = Self::lit::<100>();

    #[must_use]
    pub const fn clamped(raw: u8) -> Self {
        let bounded = if raw < 90 {
            90
        } else if raw > 100 {
            100
        } else {
            raw
        };
        match Self::try_new(bounded) {
            Some(v) => v,
            None => Self::DEFAULT,
        }
    }

    #[must_use]
    pub const fn step_up(self) -> Self {
        Self::clamped(self.get().saturating_add(1))
    }

    #[must_use]
    pub const fn step_down(self) -> Self {
        Self::clamped(self.get().saturating_sub(1))
    }
}

/// Built-in terminal palette selection (Sanzo Wada / Strop / Alder family).
#[tauten::persisted]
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
#[tauten::persisted]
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
#[tauten::persisted]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SourcesConfig {
    pub code: Vec<String>,
    pub prose: Vec<String>,
    pub shell: Vec<String>,
}

/// Complete user configuration. Every field is wired to product behavior.
#[tauten::persisted]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    /// Daily session target duration in minutes (`5..=60`).
    pub daily_minutes: DailyMinutes,
    /// Enabled daily activities scheduled via Law IV deficit round-robin.
    pub activities: Vec<Activity>,
    /// Accuracy target percentage (`90..=100`) governing Law VI pace hysteresis.
    pub accuracy_target_pct: AccuracyTargetPct,
    /// Whether mistypes must be fixed before advancing (`required`) or flow forward (`flow`).
    pub correction_mode: CorrectionMode,
    /// Color palette (`copper`, `copper-light`, `hone`, `kiln`, `slate`, `terminal`).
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
            daily_minutes: DailyMinutes::DEFAULT,
            activities: Activity::ALL.to_vec(),
            accuracy_target_pct: AccuracyTargetPct::DEFAULT,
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
        u64::from(self.daily_minutes.get()).saturating_mul(60)
    }

    #[must_use]
    pub const fn pace_config(&self) -> PaceConfig {
        PaceConfig::from_target_pct(self.accuracy_target_pct.get())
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

    /// Load config confined to a startup-minted [`ReadDir`], returning defaults if absent.
    pub fn load_or_default_in(dir: &ReadDir, file_name: &str) -> Result<Self, ConfigError> {
        let candidate = dir.root().join(file_name);
        if !candidate.exists() {
            return Ok(Self::default());
        }
        let raw = dir
            .read_to_string(file_name)
            .map_err(|e| ConfigError::Io(io::Error::other(e.to_string())))?;
        let mut cfg: Self = toml::from_str(&raw).map_err(|e| ConfigError::Parse(e.to_string()))?;
        cfg.normalize();
        Ok(cfg)
    }

    /// Crash-safe atomic config save confined to a startup-minted [`WriteDir`] via
    /// `tauten::durable::publish_atomic` (`write_temp -> sync_temp -> rename -> sync_dir`).
    pub fn save_in(&self, dir: &WriteDir, file_name: &str) -> Result<(), ConfigError> {
        let encoded =
            toml::to_string_pretty(self).map_err(|e| ConfigError::Serialize(e.to_string()))?;
        let temp_name = format!("{file_name}.tmp");
        let storage = WriteDirPublishStorage { dir };
        publish_atomic(&storage, &temp_name, file_name, encoded.as_bytes())
            .map_err(|e| ConfigError::Io(io::Error::other(e.to_string())))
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

    /// Synchronously save config atomically via temp file + fsync + rename.
    pub fn save(&self, path: &Path) -> Result<(), ConfigError> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(ConfigError::Io)?;
        }
        let encoded =
            toml::to_string_pretty(self).map_err(|e| ConfigError::Serialize(e.to_string()))?;
        let tmp = path.with_extension("toml.tmp");
        fs::write(&tmp, encoded).map_err(ConfigError::Io)?;
        if let Ok(f) = File::open(&tmp) {
            let _ = f.sync_all();
        }
        fs::rename(&tmp, path).map_err(ConfigError::Io)?;
        Ok(())
    }
}

/// [`PublishStorage`] adapter backed by a startup-minted [`WriteDir`] capability.
struct WriteDirPublishStorage<'a> {
    dir: &'a WriteDir,
}

impl PublishStorage for WriteDirPublishStorage<'_> {
    fn write_temp(&self, temp_name: &str, bytes: &[u8]) -> Result<(), StorageError> {
        self.dir
            .write(temp_name, bytes)
            .map_err(|e| StorageError::Io(e.to_string()))
    }

    fn sync_temp(&self, temp_name: &str) -> Result<(), StorageError> {
        let path = self.dir.root().join(temp_name);
        let file = File::open(&path).map_err(|e| StorageError::Io(e.to_string()))?;
        file.sync_all().map_err(|e| StorageError::Io(e.to_string()))
    }

    fn rename(&self, temp_name: &str, target_name: &str) -> Result<(), StorageError> {
        let src = self.dir.root().join(temp_name);
        let dst = self.dir.root().join(target_name);
        fs::rename(&src, &dst).map_err(|e| StorageError::Io(e.to_string()))
    }

    fn sync_dir(&self) -> Result<(), StorageError> {
        let dir_handle =
            File::open(self.dir.root()).map_err(|e| StorageError::Io(e.to_string()))?;
        dir_handle
            .sync_all()
            .map_err(|e| StorageError::Io(e.to_string()))
    }

    fn read(&self, name: &str) -> Result<Vec<u8>, StorageError> {
        self.dir
            .read(name)
            .map_err(|e| StorageError::Io(e.to_string()))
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
    use tauten::durable::{FailPoint, FakeFs};
    use tempfile::TempDir;

    #[test]
    fn config_round_trip_and_normalization() {
        let dir = TempDir::new().unwrap();
        let write_dir = WriteDir::open(dir.path()).unwrap();
        let mut cfg = Config {
            daily_minutes: DailyMinutes::lit::<20>(),
            accuracy_target_pct: AccuracyTargetPct::lit::<97>(),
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
        cfg.save_in(&write_dir, "v2.toml").unwrap();
        let loaded = Config::load_or_default_in(&write_dir.as_read_dir(), "v2.toml").unwrap();
        assert_eq!(cfg, loaded);

        cfg.daily_minutes = DailyMinutes::clamped(1);
        cfg.accuracy_target_pct = AccuracyTargetPct::clamped(50);
        cfg.activities.clear();
        cfg.normalize();
        assert_eq!(cfg.daily_minutes.get(), 5);
        assert_eq!(cfg.accuracy_target_pct.get(), 90);
        assert_eq!(cfg.activities.len(), 6);

        // Sovel #[tauten::refined] Serde deserialization rejects out-of-range config values.
        assert!(toml::from_str::<Config>("daily_minutes = 1\n").is_err());
        assert!(toml::from_str::<Config>("accuracy_target_pct = 50\n").is_err());
        assert_eq!(DailyMinutes::PREDICATE_LEAN, "((value ≥ 5) ∧ (value ≤ 60))");
        assert_eq!(
            AccuracyTargetPct::PREDICATE_LEAN,
            "((value ≥ 90) ∧ (value ≤ 100))"
        );

        // Legacy v2.0.0 "dark"/"light" theme aliases still deserialize cleanly.
        let legacy: Config = toml::from_str("theme = \"dark\"\n").unwrap();
        assert_eq!(legacy.theme, ThemeName::Copper);
        let legacy_light: Config = toml::from_str("theme = \"light\"\n").unwrap();
        assert_eq!(legacy_light.theme, ThemeName::CopperLight);
    }

    #[test]
    fn durable_atomic_config_publish_conformance_and_fault_injection() {
        let encoded = toml::to_string_pretty(&Config::default()).unwrap();
        let fake_fs = FakeFs::new();
        publish_atomic(&fake_fs, "v2.toml.tmp", "v2.toml", encoded.as_bytes()).unwrap();
        assert_eq!(fake_fs.verify_publish_conformance(true), Ok(()));
        let round_tripped: Config =
            toml::from_str(&String::from_utf8(fake_fs.read("v2.toml").unwrap()).unwrap()).unwrap();
        assert_eq!(round_tripped, Config::default());

        for fp in [
            FailPoint::WriteTemp,
            FailPoint::SyncTemp,
            FailPoint::Rename,
            FailPoint::SyncDir,
        ] {
            let f = FakeFs::new();
            f.fail_next(fp);
            let res = publish_atomic(&f, "v2.toml.tmp", "v2.toml", encoded.as_bytes());
            assert!(res.is_err());
            assert_eq!(f.verify_publish_conformance(false), Ok(()));
        }
    }
}
