//! Per-sentence speech synthesis, retiming and timing.json for explainer videos.
//!
//! Run `explainer-narrate --help` for usage; the implementation is in [`video_production_runtime::explainer::narrate`].
use std::process::ExitCode;

fn main() -> ExitCode {
    match video_production_runtime::explainer::narrate::run_cli(
        std::env::args_os().skip(1).collect(),
    ) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("explainer-narrate: {error}");
            ExitCode::FAILURE
        }
    }
}
