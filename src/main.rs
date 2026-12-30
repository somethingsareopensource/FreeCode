mod app;
mod config;
mod error;
mod logging;
mod ui;

use std::process::ExitCode;

fn main() -> ExitCode {
    match app::run(std::env::args_os().skip(1)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            logging::error(&error.to_string());
            ExitCode::FAILURE
        }
    }
}
