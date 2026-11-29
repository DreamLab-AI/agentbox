//! One programme mix of voice segments and an optional constant music bed.
//!
//! Run `programme-mix --help` for usage; the implementation is in [`video_production_runtime::explainer::mix`].
use std::process::ExitCode;

fn main() -> ExitCode {
    match video_production_runtime::explainer::mix::run_cli(std::env::args_os().skip(1).collect()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("programme-mix: {error}");
            ExitCode::FAILURE
        }
    }
}
