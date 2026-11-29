//! Key, look up and store generated assets by request hash.
//!
//! Run `generation-cache --help` for usage; the implementation is in
//! [`video_production_runtime::explainer::generation`]. Exit status 1 with no message on stderr
//! other than `miss ...` means a cache miss.
use std::process::ExitCode;

fn main() -> ExitCode {
    match video_production_runtime::explainer::generation::run_cli(
        std::env::args_os().skip(1).collect(),
        video_production_runtime::paths::ROOT_ENV,
    ) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(error) => {
            eprintln!("generation-cache: {error}");
            ExitCode::from(2)
        }
    }
}
