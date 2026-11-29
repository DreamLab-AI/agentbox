//! One programme mix of voice segments and an optional constant music bed.
//!
//! Run `programme-mix --help` for usage; the implementation is [`programme_mix::mix::run_cli`].
use std::process::ExitCode;

fn main() -> ExitCode {
    match programme_mix::mix::run_cli(
        std::env::args_os().skip(1).collect(),
        programme_mix::paths::ROOT_ENV,
        serde_json::Map::new(),
    ) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("programme-mix: {error}");
            ExitCode::FAILURE
        }
    }
}
