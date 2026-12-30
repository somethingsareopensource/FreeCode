use std::fmt;

#[derive(Debug)]
pub enum FreeCodeError {
    InvalidArgument(String),
    InvalidConfig {
        line: usize,
        message: String,
    },
    Io {
        operation: &'static str,
        source: std::io::Error,
    },
    MissingConfigDirectory,
    Ui(String),
}

impl fmt::Display for FreeCodeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidArgument(argument) => {
                write!(formatter, "unsupported argument: {argument} (try --help)")
            }
            Self::InvalidConfig { line, message } => {
                write!(formatter, "invalid configuration on line {line}: {message}")
            }
            Self::Io { operation, source } => write!(formatter, "failed to {operation}: {source}"),
            Self::MissingConfigDirectory => {
                write!(
                    formatter,
                    "could not determine the user configuration directory"
                )
            }
            Self::Ui(message) => write!(formatter, "{message}"),
        }
    }
}

impl std::error::Error for FreeCodeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            _ => None,
        }
    }
}
