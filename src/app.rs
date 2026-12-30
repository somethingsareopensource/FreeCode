use std::ffi::OsString;

use crate::config::Config;
use crate::error::FreeCodeError;
use crate::logging;

const HELP: &str = "\
FreeCode - a lightweight, provider-agnostic AI coding agent

Usage:
  freecode [--help | --version]

Starts the FreeCode desktop interface. No AI provider or model is bundled.";

pub fn run(args: impl IntoIterator<Item = OsString>) -> Result<(), FreeCodeError> {
    let mut args = args.into_iter();
    if let Some(argument) = args.next() {
        match argument.to_str() {
            Some("--help" | "-h") => {
                println!("{HELP}");
                return Ok(());
            }
            Some("--version" | "-V") => {
                println!("freecode {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            _ => {
                return Err(FreeCodeError::InvalidArgument(
                    argument.to_string_lossy().into_owned(),
                ));
            }
        }
    }

    if args.next().is_some() {
        return Err(FreeCodeError::InvalidArgument(
            "unexpected additional argument".to_owned(),
        ));
    }

    let config_path = Config::default_path()?;
    let config = Config::load(&config_path)?;
    logging::log(
        config.log_level,
        logging::Level::Info,
        &format!("FreeCode {} initialized", env!("CARGO_PKG_VERSION")),
    );
    logging::log(
        config.log_level,
        logging::Level::Info,
        "Desktop interface started; provider and agent features are not implemented yet.",
    );
    crate::ui::run()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn help_is_available_without_loading_configuration() {
        let args = [OsString::from("--help")];
        assert!(run(args).is_ok());
    }

    #[test]
    fn unknown_arguments_are_rejected() {
        let args = [OsString::from("--execute")];
        assert!(matches!(run(args), Err(FreeCodeError::InvalidArgument(_))));
    }
}
