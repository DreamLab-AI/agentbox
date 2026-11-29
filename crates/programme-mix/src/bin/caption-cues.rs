//! WebVTT and SRT captions from measured sentence times.
//!
//! Run `caption-cues --help` for usage; the implementation is [`programme_mix::captions::run_cli`].
use std::process::ExitCode;

fn main() -> ExitCode {
    match programme_mix::captions::run_cli(
        std::env::args_os().skip(1).collect(),
        programme_mix::paths::ROOT_ENV,
    ) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("caption-cues: {error}");
            ExitCode::FAILURE
        }
    }
}
