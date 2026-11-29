//! Key, look up and store generated assets by request hash.
//!
//! Run `generation-cache --help` for usage; the implementation is
//! [`generation_cache::run_cli`]. The root is `--root DIR`, else `$GENERATION_ROOT`, else the
//! current directory. Exit status 0 is success or a hit, 1 is a lookup miss (with `miss ...`
//! on standard error), and 2 is an error.
use std::process::ExitCode;

fn main() -> ExitCode {
    match generation_cache::run_cli(
        std::env::args_os().skip(1).collect(),
        generation_cache::ROOT_ENV,
    ) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(error) => {
            eprintln!("generation-cache: {error}");
            ExitCode::from(2)
        }
    }
}
