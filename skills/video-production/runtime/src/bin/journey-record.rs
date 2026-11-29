//! Record a `journey/1` walkthrough from the sidecar Chrome into `capture.mp4`
//! plus `events.json` (`journey-events/1`) and `journey-receipt.json`.
//!
//! Usage: see `--help`.
use std::{ffi::OsString, path::PathBuf};
use video_production_runtime::{
    explainer::record::{FrameFormat, Mode, Options, run},
    paths::take_root_option,
};

const HELP: &str = "usage: journey-record [--root DIR] --journey FILE --output DIR [options]\n\
\n\
Run a journey/1 step list against a NEW tab of the one Chrome in the browsercontainer\n\
sidecar (DevTools over CDP) and write DIR/capture.mp4, DIR/events.json and\n\
DIR/journey-receipt.json. Paths are relative to the production root (--root,\n\
$BLENDER_SHARE, cwd). Only that tab is driven; it is closed afterwards.\n\
\n\
options:\n\
  --cdp URL            DevTools endpoint (default http://browsercontainer:9223)\n\
  --fps N              constant output frame rate (default 15)\n\
  --mode M             screenshot (default; polls Page.captureScreenshot) or screencast\n\
                       (Page.startScreencast; for animated canvas/WebGL)\n\
  --frame-format F     png (default, lossless) or jpeg (screenshot mode)\n\
  --allow-origin URL   also allow this exact http origin (repeatable)\n\
  --keep-tab           leave the recording tab open\n\
\n\
SAFETY: only local builds with synthetic or seeded data are recorded, never\n\
production, signed-in or customer pages. A journey URL (and every goto, and the\n\
page origin at each mark) must be plain http:// on a loopback, private-range or\n\
docker-network host, or an origin given with --allow-origin; anything else is refused.";

fn take_value(args: &mut Vec<OsString>, flag: &str) -> Result<Option<String>, String> {
    let Some(i) = args.iter().position(|a| a == flag) else {
        return Ok(None);
    };
    if i + 1 >= args.len() {
        return Err(format!("{flag} needs a value"));
    }
    let value = args.remove(i + 1);
    args.remove(i);
    value
        .into_string()
        .map(Some)
        .map_err(|_| format!("{flag}: value is not UTF-8"))
}

fn execute() -> Result<(), String> {
    let mut args: Vec<OsString> = std::env::args_os().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("{HELP}");
        return Ok(());
    }
    let root = take_root_option(&mut args).map_err(|e| e.to_string())?;
    let journey =
        take_value(&mut args, "--journey")?.ok_or("--journey FILE is required (see --help)")?;
    let output =
        take_value(&mut args, "--output")?.ok_or("--output DIR is required (see --help)")?;
    let cdp =
        take_value(&mut args, "--cdp")?.unwrap_or_else(|| "http://browsercontainer:9223".into());
    let fps = match take_value(&mut args, "--fps")? {
        None => 15,
        Some(v) => v
            .parse::<u32>()
            .ok()
            .filter(|f| (1..=60).contains(f))
            .ok_or("--fps must be 1..=60")?,
    };
    let mode = match take_value(&mut args, "--mode")?.as_deref() {
        None | Some("screenshot") => Mode::Screenshot,
        Some("screencast") => Mode::Screencast,
        Some(_) => return Err("--mode must be screenshot or screencast".into()),
    };
    let format = match take_value(&mut args, "--frame-format")?.as_deref() {
        None | Some("png") => FrameFormat::Png,
        Some("jpeg") => FrameFormat::Jpeg,
        Some(_) => return Err("--frame-format must be png or jpeg".into()),
    };
    let mut allow_origins = Vec::new();
    while let Some(origin) = take_value(&mut args, "--allow-origin")? {
        allow_origins.push(origin);
    }
    let keep_tab = if let Some(i) = args.iter().position(|a| a == "--keep-tab") {
        args.remove(i);
        true
    } else {
        false
    };
    if let Some(extra) = args.first() {
        return Err(format!("unexpected argument {extra:?} (see --help)"));
    }
    let report = run(&Options {
        root,
        journey: PathBuf::from(journey),
        output: PathBuf::from(output),
        cdp,
        fps,
        keep_tab,
        mode,
        format,
        allow_origins,
        extra_receipt_fields: video_production_runtime::acceptance::fields(),
    })?;
    println!(
        "journey-record: {} ({:.1} s, {}x{}, {:.2} captured frames/s); {}, {}",
        report.capture,
        report.duration,
        report.frame_size.0,
        report.frame_size.1,
        report.poll_fps,
        report.events,
        report.receipt
    );
    Ok(())
}

fn main() {
    if let Err(e) = execute() {
        eprintln!("journey-record: {e}");
        std::process::exit(1);
    }
}
