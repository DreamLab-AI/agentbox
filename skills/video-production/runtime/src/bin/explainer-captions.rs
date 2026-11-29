//! WebVTT and SRT captions from sentence timing.
//!
//! Run `explainer-captions --help` for usage; the implementation is in [`video_production_runtime::explainer::captions`].
use std::process::ExitCode;

fn main() -> ExitCode {
    match video_production_runtime::explainer::captions::run_cli(
        std::env::args_os().skip(1).collect(),
        video_production_runtime::paths::ROOT_ENV,
    ) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("explainer-captions: {error}");
            ExitCode::FAILURE
        }
    }
}
