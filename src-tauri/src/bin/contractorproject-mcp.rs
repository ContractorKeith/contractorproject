use std::process::ExitCode;

fn main() -> ExitCode {
    match contractorproject_lib::mcp::run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}
