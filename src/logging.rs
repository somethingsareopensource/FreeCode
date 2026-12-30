use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Error,
    Warn,
    Info,
    Debug,
    Trace,
}

impl Level {
    fn as_str(self) -> &'static str {
        match self {
            Self::Error => "ERROR",
            Self::Warn => "WARN",
            Self::Info => "INFO",
            Self::Debug => "DEBUG",
            Self::Trace => "TRACE",
        }
    }
}

impl std::str::FromStr for Level {
    type Err = ();

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "error" => Ok(Self::Error),
            "warn" => Ok(Self::Warn),
            "info" => Ok(Self::Info),
            "debug" => Ok(Self::Debug),
            "trace" => Ok(Self::Trace),
            _ => Err(()),
        }
    }
}

impl fmt::Display for Level {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

pub fn log(configured_level: Level, level: Level, message: &str) {
    if level <= configured_level {
        eprintln!("[{}] {message}", level.as_str());
    }
}

pub fn error(message: &str) {
    log(Level::Error, Level::Error, message);
}

pub fn info(message: &str) {
    log(Level::Info, Level::Info, message);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn level_ordering_filters_messages_by_severity() {
        assert!(Level::Error <= Level::Info);
        assert!(Level::Warn <= Level::Info);
        assert!(Level::Debug > Level::Info);
    }

    #[test]
    fn parses_only_known_levels() {
        assert_eq!("debug".parse::<Level>().unwrap(), Level::Debug);
        assert!("verbose".parse::<Level>().is_err());
    }
}
