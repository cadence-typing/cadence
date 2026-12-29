//! Wired-only TOML configuration (`~/.config/cadence/v2.toml`).
//!
//! Every field here actively drives runtime behavior. Zero dead settings.

use std::io::{self, Write};
use std::path::Path;

use cap_std::fs::{Dir, OpenOptions};
use serde::{Deserialize, Serialize};
use tauten::cap::WriteDir;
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
}

/// One config file, bound at startup. Tauten 2.1's WriteDir doesn't expose
/// rename or fsync, so retain a directory handle rooted at that capability.
pub struct ConfigFile {
    storage: WriteDirPublishStorage,
    name: String,
    temp_name: String,
}

impl ConfigFile {
    #[tauten::startup]
    pub fn open(root: &WriteDir, name: String) -> io::Result<Self> {
        if Path::new(&name).file_name() != Some(name.as_ref()) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "expected a config filename",
            ));
        }
        let dir = Dir::open_ambient_dir(root.root(), cap_std::ambient_authority())?;
        Ok(Self {
            storage: WriteDirPublishStorage { dir },
            temp_name: format!("{name}.{}.tmp", std::process::id()),
            name,
        })
    }

    pub fn load_or_default(&self) -> Result<Config, ConfigError> {
        let raw = match self.storage.dir.read_to_string(&self.name) {
            Ok(raw) => raw,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Config::default()),
            Err(e) => return Err(ConfigError::Io(e)),
        };
        let mut cfg: Config =
            toml::from_str(&raw).map_err(|e| ConfigError::Parse(e.to_string()))?;
        cfg.normalize();
        Ok(cfg)
    }

    pub fn save(&self, config: &Config) -> Result<(), ConfigError> {
        let encoded =
            toml::to_string_pretty(config).map_err(|e| ConfigError::Serialize(e.to_string()))?;
        publish_atomic(
            &self.storage,
            &self.temp_name,
            &self.name,
            encoded.as_bytes(),
        )
        .map_err(|e| ConfigError::Io(io::Error::other(e.to_string())))
    }
}

/// [`PublishStorage`] adapter backed by a startup-minted [`WriteDir`] capability.
struct WriteDirPublishStorage {
    dir: Dir,
}

impl PublishStorage for WriteDirPublishStorage {
    fn write_temp(&self, temp_name: &str, bytes: &[u8]) -> Result<(), StorageError> {
        // Never truncate a pre-existing link, even one pointing at the live config.
        self.dir
            .open_with(temp_name, OpenOptions::new().write(true).create_new(true))
            .and_then(|mut file| file.write_all(bytes))
            .map_err(|e| StorageError::Io(e.to_string()))
    }

    fn sync_temp(&self, temp_name: &str) -> Result<(), StorageError> {
        self.dir
            .open(temp_name)
            .and_then(|file| file.sync_all())
            .map_err(|e| StorageError::Io(e.to_string()))
    }

    fn rename(&self, temp_name: &str, target_name: &str) -> Result<(), StorageError> {
        self.dir
            .rename(temp_name, &self.dir, target_name)
            .map_err(|e| StorageError::Io(e.to_string()))
    }

    fn sync_dir(&self) -> Result<(), StorageError> {
        self.dir
            .open(".")
            .and_then(|dir| dir.sync_all())
            .map_err(|e| StorageError::Io(e.to_string()))
    }

    fn read(&self, name: &str) -> Result<Vec<u8>, StorageError> {
        self.dir
            .read(name)
            .map_err(|e| StorageError::Io(e.to_string()))
    }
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
        assert!(ConfigFile::open(&write_dir, "../v2.toml".into()).is_err());
        let file = ConfigFile::open(&write_dir, "v2.toml".into()).unwrap();
        assert_eq!(file.load_or_default().unwrap(), Config::default());
        file.save(&cfg).unwrap();
        let loaded = file.load_or_default().unwrap();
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

    #[cfg(unix)]
    #[test]
    fn publish_never_truncates_the_live_config_through_a_temp_link() {
        let dir = TempDir::new().unwrap();
        let root = WriteDir::open(dir.path()).unwrap();
        let file = ConfigFile::open(&root, "v2.toml".into()).unwrap();
        file.save(&Config::default()).unwrap();
        let temp = dir.path().join(&file.temp_name);
        std::os::unix::fs::symlink("v2.toml", &temp).unwrap();
        let updated = Config {
            daily_minutes: DailyMinutes::lit::<30>(),
            ..Config::default()
        };
        assert!(file.save(&updated).is_err());
        assert_eq!(file.load_or_default().unwrap(), Config::default());
        std::fs::remove_file(temp).unwrap();
        file.save(&updated).unwrap();
        assert_eq!(file.load_or_default().unwrap(), updated);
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
