use std::process::ExitCode;

use contractorproject_lib::handoff_import::{self, USAGE};

fn main() -> ExitCode {
    let arguments = std::env::args().skip(1).collect::<Vec<_>>();
    let options = match handoff_import::parse_arguments(&arguments) {
        Ok(Some(options)) => options,
        Ok(None) => {
            print!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        Err(message) => {
            eprintln!("handoff-import: {message}\n\n{USAGE}");
            return ExitCode::FAILURE;
        }
    };

    match handoff_import::import(&options) {
        Ok(job) => match serde_json::to_string(&job) {
            Ok(line) => {
                println!("{line}");
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("handoff-import: could not report the result: {error}");
                ExitCode::FAILURE
            }
        },
        Err(message) => {
            eprintln!("handoff-import: {message}");
            ExitCode::FAILURE
        }
    }
}
