//! Post-render gate over a delivered explainer. See `render-gate --help`.
fn main() {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    match video_production_runtime::explainer::gate::run(args) {
        Ok(true) => {}
        Ok(false) => std::process::exit(1),
        Err(error) => {
            eprintln!("render-gate: {error}");
            std::process::exit(1);
        }
    }
}
