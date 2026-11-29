//! Validate and compose explainer videos. See `explainer-compose --help`.
fn main() {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if let Err(error) = video_production_runtime::explainer::compose::run(args) {
        eprintln!("explainer-compose: {error}");
        std::process::exit(1);
    }
}
