//! Configuration system for UBUNDENT.

use crate::error::{CoreError, CoreResult};
use crate::investigation::CollectionConfig;
use directories::ProjectDirs;
use dirs;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use toml;

/// Global configuration instance.
static GLOBAL_CONFIG: OnceLock<Config> = OnceLock::new();

/// Main configuration structure.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Database configuration.
    pub database: DatabaseConfig,
    /// Collection configuration.
    pub collection: CollectionConfig,
    /// Retention configuration.
    pub retention: RetentionConfig,
    /// Output configuration.
    pub output: OutputConfig,
    /// TUI configuration.
    pub tui: TuiConfig,
    /// Logging configuration.
    pub logging: LoggingConfig,
}

/// Database configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseConfig {
    /// Database file path.
    pub path: PathBuf,
    /// Enable WAL mode.
    pub wal_mode: bool,
    /// Enforce foreign keys.
    pub foreign_keys: bool,
    /// Busy timeout (milliseconds).
    pub busy_timeout_ms: u32,
    /// Cache size (pages, negative = KB).
    pub cache_size: i32,
    /// Synchronous mode (0=OFF, 1=NORMAL, 2=FULL).
    pub synchronous: i32,
}

impl Default for DatabaseConfig {
    fn default() -> Self {
        Self {
            path: default_database_path(),
            wal_mode: true,
            foreign_keys: true,
            busy_timeout_ms: 5000,
            cache_size: -32768, // 32MB
            synchronous: 1,     // NORMAL
        }
    }
}

/// Retention configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetentionConfig {
    /// Maximum number of investigations to keep.
    pub max_investigations: usize,
    /// Maximum age of investigations (days).
    pub max_age_days: u32,
    /// Automatically cleanup old investigations.
    pub auto_cleanup: bool,
    /// Cleanup interval (hours).
    pub cleanup_interval_hours: u32,
}

impl Default for RetentionConfig {
    fn default() -> Self {
        Self {
            max_investigations: 100,
            max_age_days: 30,
            auto_cleanup: true,
            cleanup_interval_hours: 24,
        }
    }
}

/// Output configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutputConfig {
    /// Default output format.
    pub default_format: OutputFormat,
    /// Enable colored output.
    pub color: ColorMode,
    /// JSON compact output.
    pub json_compact: bool,
    /// Table max column width.
    pub table_max_width: usize,
}

impl Default for OutputConfig {
    fn default() -> Self {
        Self {
            default_format: OutputFormat::Table,
            color: ColorMode::Auto,
            json_compact: false,
            table_max_width: 120,
        }
    }
}

/// Output format options.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OutputFormat {
    Table,
    Json,
    Csv,
    JsonLines,
}

impl std::str::FromStr for OutputFormat {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "table" => Ok(OutputFormat::Table),
            "json" => Ok(OutputFormat::Json),
            "csv" => Ok(OutputFormat::Csv),
            "jsonl" | "json-lines" => Ok(OutputFormat::JsonLines),
            _ => Err(format!("invalid output format: {} (expected: table, json, csv, jsonl)", s)),
        }
    }
}

/// Color mode options.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ColorMode {
    Auto,
    Always,
    Never,
}

impl ColorMode {
    /// Check if color should be used.
    pub fn should_colorize(&self) -> bool {
        match self {
            ColorMode::Always => true,
            ColorMode::Never => false,
            ColorMode::Auto => {
                // Check NO_COLOR env var
                if std::env::var("NO_COLOR").is_ok() {
                    return false;
                }
                // Check if stdout is a TTY
                atty::is(atty::Stream::Stdout)
            }
        }
    }
}

/// TUI configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TuiConfig {
    /// Theme name.
    pub theme: String,
    /// Refresh rate (Hz).
    pub refresh_rate_hz: u32,
    /// Enable mouse support.
    pub mouse_enabled: bool,
    /// Show line numbers in lists.
    pub show_line_numbers: bool,
    /// Default tab on startup.
    pub default_tab: String,
}

impl Default for TuiConfig {
    fn default() -> Self {
        Self {
            theme: "dark".to_string(),
            refresh_rate_hz: 10,
            mouse_enabled: false,
            show_line_numbers: true,
            default_tab: "overview".to_string(),
        }
    }
}

/// Logging configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingConfig {
    /// Log level.
    pub level: String,
    /// Log file path.
    pub file: Option<PathBuf>,
    /// Maximum log file size (MB).
    pub max_file_size_mb: u64,
    /// Maximum number of rotated log files.
    pub max_files: u32,
    /// Enable JSON logging.
    pub json_format: bool,
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            level: "info".to_string(),
            file: Some(default_log_path()),
            max_file_size_mb: 10,
            max_files: 5,
            json_format: false,
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            database: DatabaseConfig::default(),
            collection: CollectionConfig::default(),
            retention: RetentionConfig::default(),
            output: OutputConfig::default(),
            tui: TuiConfig::default(),
            logging: LoggingConfig::default(),
        }
    }
}

impl Config {
    /// Load configuration from file.
    pub fn load(path: Option<&Path>) -> CoreResult<Self> {
        let config_path = path
            .map(|p| p.to_path_buf())
            .unwrap_or_else(default_config_path);

        if !config_path.exists() {
            // Return default config if file doesn't exist
            return Ok(Self::default());
        }

        let content =
            std::fs::read_to_string(&config_path).map_err(|e| CoreError::Io { source: e })?;

        let config: Config = toml::from_str(&content)
            .map_err(|e| CoreError::configuration(format!("failed to parse config: {}", e)))?;

        // Validate
        config.validate()?;

        Ok(config)
    }

    /// Load configuration with environment variable overrides.
    pub fn load_with_env(path: Option<&Path>) -> CoreResult<Self> {
        let mut config = Self::load(path)?;

        // Apply environment variable overrides
        config.apply_env_overrides()?;

        Ok(config)
    }

    /// Apply environment variable overrides.
    fn apply_env_overrides(&mut self) -> CoreResult<()> {
        // Database path
        if let Ok(path) = std::env::var("UBUNDENT_DB_PATH") {
            self.database.path = PathBuf::from(path);
        }

        // Collection interval
        if let Ok(interval) = std::env::var("UBUNDENT_COLLECTION_INTERVAL_MS") {
            self.collection.interval_ms = interval
                .parse()
                .map_err(|_| CoreError::configuration("invalid UBUNDENT_COLLECTION_INTERVAL_MS"))?;
        }

        // Log level
        if let Ok(level) = std::env::var("UBUNDENT_LOG_LEVEL") {
            self.logging.level = level;
        }

        // Output format
        if let Ok(format) = std::env::var("UBUNDENT_OUTPUT_FORMAT") {
            self.output.default_format = match format.to_lowercase().as_str() {
                "json" => OutputFormat::Json,
                "csv" => OutputFormat::Csv,
                "jsonl" | "json-lines" => OutputFormat::JsonLines,
                _ => OutputFormat::Table,
            };
        }

        // Color mode
        if let Ok(color) = std::env::var("UBUNDENT_COLOR") {
            self.output.color = match color.to_lowercase().as_str() {
                "always" => ColorMode::Always,
                "never" => ColorMode::Never,
                _ => ColorMode::Auto,
            };
        }

        Ok(())
    }

    /// Validate configuration.
    pub fn validate(&self) -> CoreResult<()> {
        self.collection.validate()?;

        if self.retention.max_investigations == 0 {
            return Err(CoreError::configuration("max_investigations must be > 0"));
        }
        if self.retention.max_age_days == 0 {
            return Err(CoreError::configuration("max_age_days must be > 0"));
        }
        if self.retention.cleanup_interval_hours == 0 {
            return Err(CoreError::configuration("cleanup_interval_hours must be > 0"));
        }
        if self.database.busy_timeout_ms == 0 {
            return Err(CoreError::configuration("busy_timeout_ms must be > 0"));
        }
        if self.tui.refresh_rate_hz == 0 || self.tui.refresh_rate_hz > 60 {
            return Err(CoreError::configuration("refresh_rate_hz must be between 1 and 60"));
        }

        Ok(())
    }

    /// Save configuration to file.
    pub fn save(
        &self,
        path: Option<&Path>,
    ) -> CoreResult<()> {
        let config_path = path
            .map(|p| p.to_path_buf())
            .unwrap_or_else(default_config_path);

        // Create parent directory if needed
        if let Some(parent) = config_path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| CoreError::Io { source: e })?;
        }

        let content = toml::to_string_pretty(self)
            .map_err(|e| CoreError::configuration(format!("failed to serialize config: {}", e)))?;

        std::fs::write(&config_path, content).map_err(|e| CoreError::Io { source: e })?;

        Ok(())
    }

    /// Get the global configuration instance (initialized on first call).
    pub fn global() -> &'static Config {
        GLOBAL_CONFIG.get_or_init(|| Self::load_with_env(None).unwrap_or_else(|_| Self::default()))
    }

    /// Initialize global configuration.
    pub fn init_global(config: Config) -> Result<(), Config> {
        GLOBAL_CONFIG.set(config)
    }
}

/// Get default configuration directory.
fn config_dir() -> PathBuf {
    ProjectDirs::from("dev", "ubundent", "ubundent")
        .map(|dirs| dirs.config_dir().to_path_buf())
        .unwrap_or_else(|| {
            // Fallback to ~/.config/ubundent
            dirs::home_dir()
                .map(|home| home.join(".config").join("ubundent"))
                .unwrap_or_else(|| PathBuf::from("/tmp/ubundent"))
        })
}

/// Get default data directory.
fn data_dir() -> PathBuf {
    ProjectDirs::from("dev", "ubundent", "ubundent")
        .map(|dirs| dirs.data_dir().to_path_buf())
        .unwrap_or_else(|| {
            // Fallback to ~/.local/share/ubundent
            dirs::home_dir()
                .map(|home| home.join(".local").join("share").join("ubundent"))
                .unwrap_or_else(|| PathBuf::from("/tmp/ubundent"))
        })
}

/// Get default config path.
fn default_config_path() -> PathBuf {
    config_dir().join("config.toml")
}

/// Get default database path.
fn default_database_path() -> PathBuf {
    data_dir().join("ubundent.db")
}

/// Get default log path.
fn default_log_path() -> PathBuf {
    data_dir().join("ubundent.log")
}

/// Configuration builder for programmatic construction.
#[derive(Debug, Default)]
pub struct ConfigBuilder {
    config: Config,
}

impl ConfigBuilder {
    /// Create a new builder with defaults.
    pub fn new() -> Self {
        Self::default()
    }

    /// Set database path.
    pub fn database_path(
        mut self,
        path: impl Into<PathBuf>,
    ) -> Self {
        self.config.database.path = path.into();
        self
    }

    /// Set collection interval.
    pub fn collection_interval_ms(
        mut self,
        ms: u32,
    ) -> Self {
        self.config.collection.interval_ms = ms;
        self
    }

    /// Set max events.
    pub fn max_events(
        mut self,
        max: u64,
    ) -> Self {
        self.config.collection.max_events = max;
        self
    }

    /// Set log level.
    pub fn log_level(
        mut self,
        level: impl Into<String>,
    ) -> Self {
        self.config.logging.level = level.into();
        self
    }

    /// Set output format.
    pub fn output_format(
        mut self,
        format: OutputFormat,
    ) -> Self {
        self.config.output.default_format = format;
        self
    }

    /// Build the configuration.
    pub fn build(self) -> CoreResult<Config> {
        self.config.validate()?;
        Ok(self.config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_default_config() {
        let config = Config::default();
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_config_builder() {
        let config = ConfigBuilder::new()
            .collection_interval_ms(200)
            .max_events(50000)
            .log_level("debug")
            .output_format(OutputFormat::Json)
            .build()
            .unwrap();

        assert_eq!(config.collection.interval_ms, 200);
        assert_eq!(config.collection.max_events, 50000);
        assert_eq!(config.logging.level, "debug");
        assert_eq!(config.output.default_format, OutputFormat::Json);
    }

    #[test]
    fn test_config_save_load() {
        let temp_dir = TempDir::new().unwrap();
        let config_path = temp_dir.path().join("test-config.toml");

        let config = ConfigBuilder::new()
            .collection_interval_ms(150)
            .build()
            .unwrap();

        config.save(Some(&config_path)).unwrap();

        let loaded = Config::load(Some(&config_path)).unwrap();
        assert_eq!(loaded.collection.interval_ms, 150);
    }

    #[test]
    fn test_color_mode() {
        assert!(ColorMode::Always.should_colorize());
        assert!(!ColorMode::Never.should_colorize());

        // Test with NO_COLOR
        std::env::set_var("NO_COLOR", "1");
        assert!(!ColorMode::Auto.should_colorize());
        std::env::remove_var("NO_COLOR");
    }

    #[test]
    fn test_default_paths() {
        let config_path = default_config_path();
        assert!(config_path.ends_with("config.toml"));

        let db_path = default_database_path();
        assert!(db_path.ends_with("ubundent.db"));

        let log_path = default_log_path();
        assert!(log_path.ends_with("ubundent.log"));
    }
}
