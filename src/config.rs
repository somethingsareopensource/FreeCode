use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use crate::error::FreeCodeError;
use crate::logging::Level;

const DEFAULT_MAX_AGENT_ITERATIONS: usize = 12;
const DEFAULT_MAX_OUTPUT_BYTES: usize = 256 * 1024;
const MAX_AGENT_ITERATIONS: usize = 64;
const MAX_OUTPUT_BYTES: usize = 8 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub log_level: Level,
    pub lightweight_mode: bool,
    pub max_agent_iterations: usize,
    pub max_output_bytes: usize,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            log_level: Level::Info,
            lightweight_mode: false,
            max_agent_iterations: DEFAULT_MAX_AGENT_ITERATIONS,
            max_output_bytes: DEFAULT_MAX_OUTPUT_BYTES,
        }
    }
}

impl Config {
    pub fn default_path() -> Result<PathBuf, FreeCodeError> {
        #[cfg(target_os = "windows")]
        let base = env::var_os("APPDATA").map(PathBuf::from).or_else(|| {
            env::var_os("USERPROFILE").map(|home| PathBuf::from(home).join("AppData/Roaming"))
        });

        #[cfg(not(target_os = "windows"))]
        let base = env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")));

        base.map(|path| path.join("freecode").join("config.conf"))
            .ok_or(FreeCodeError::MissingConfigDirectory)
    }

    pub fn load(path: &Path) -> Result<Self, FreeCodeError> {
        let contents = match fs::read_to_string(path) {
            Ok(contents) => contents,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Ok(Self::default());
            }
            Err(source) => {
                return Err(FreeCodeError::Io {
                    operation: "read configuration",
                    source,
                });
            }
        };
        Self::parse(&contents)
    }

    fn parse(contents: &str) -> Result<Self, FreeCodeError> {
        let mut config = Self::default();
        for (index, line) in contents.lines().enumerate() {
            let line_number = index + 1;
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }

            let Some((key, value)) = line.split_once('=') else {
                return Err(FreeCodeError::InvalidConfig {
                    line: line_number,
                    message: "expected key = value".to_owned(),
                });
            };
            let key = key.trim();
            let value = value.trim();

            match key {
                "log_level" => {
                    config.log_level = value.parse().map_err(|_| FreeCodeError::InvalidConfig {
                        line: line_number,
                        message: "log_level must be error, warn, info, debug, or trace".to_owned(),
                    })?;
                }
                "lightweight_mode" => {
                    config.lightweight_mode =
                        value.parse().map_err(|_| FreeCodeError::InvalidConfig {
                            line: line_number,
                            message: "lightweight_mode must be true or false".to_owned(),
                        })?;
                }
                "max_agent_iterations" => {
                    config.max_agent_iterations =
                        parse_bounded_usize(value, 1, MAX_AGENT_ITERATIONS, line_number, key)?;
                }
                "max_output_bytes" => {
                    config.max_output_bytes =
                        parse_bounded_usize(value, 1024, MAX_OUTPUT_BYTES, line_number, key)?;
                }
                _ => {
                    return Err(FreeCodeError::InvalidConfig {
                        line: line_number,
                        message: format!("unknown setting '{key}'"),
                    });
                }
            }
        }
        Ok(config)
    }
}

fn parse_bounded_usize(
    value: &str,
    minimum: usize,
    maximum: usize,
    line: usize,
    key: &str,
) -> Result<usize, FreeCodeError> {
    let parsed = value
        .parse::<usize>()
        .map_err(|_| FreeCodeError::InvalidConfig {
            line,
            message: format!("{key} must be an integer"),
        })?;
    if !(minimum..=maximum).contains(&parsed) {
        return Err(FreeCodeError::InvalidConfig {
            line,
            message: format!("{key} must be between {minimum} and {maximum}"),
        });
    }
    Ok(parsed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_resource_bounded() {
        let config = Config::default();
        assert_eq!(config.max_agent_iterations, DEFAULT_MAX_AGENT_ITERATIONS);
        assert_eq!(config.max_output_bytes, DEFAULT_MAX_OUTPUT_BYTES);
    }

    #[test]
    fn parses_supported_settings_and_comments() {
        let config = Config::parse(
            "# FreeCode settings\nlog_level = debug\nlightweight_mode = true\nmax_agent_iterations = 4\nmax_output_bytes = 4096\n",
        )
        .unwrap();

        assert_eq!(config.log_level, Level::Debug);
        assert!(config.lightweight_mode);
        assert_eq!(config.max_agent_iterations, 4);
        assert_eq!(config.max_output_bytes, 4096);
    }

    #[test]
    fn rejects_unknown_settings_and_out_of_range_limits() {
        assert!(Config::parse("unexpected = true").is_err());
        assert!(Config::parse("max_agent_iterations = 0").is_err());
        assert!(Config::parse("max_output_bytes = 9000000").is_err());
    }
}
