//! Record a `journey/1` walkthrough from Chrome into `capture.mp4` plus
//! `events.json` (`journey-events/1`) and `journey-receipt.json`.
//!
//! Usage: see `--help`.
use cdp_journey::record::{FrameFormat, Mode, Options, run};
use std::{ffi::OsString, path::PathBuf};

const HELP: &str = "usage: journey-record [--root DIR] --journey FILE --output DIR [--cdp URL] [options]\n\
\n\
Run a journey/1 step list in a NEW tab, in its own browser context, of the Chrome\n\
behind the DevTools endpoint, and write DIR/capture.mp4, DIR/events.json and\n\
DIR/journey-receipt.json. FILE and DIR are relative to the root (--root, default\n\
the current directory) and may not leave it. Only that tab is driven; it is\n\
closed afterwards. Needs curl and ffmpeg on PATH.\n\
\n\
options:\n\
  --root DIR           root directory (default .)\n\
  --cdp URL            DevTools HTTP endpoint, e.g. http://127.0.0.1:9222\n\
                       (required unless CDP_URL is set; --cdp wins)\n\
  --fps N              constant output frame rate, 1..=60 (default 15)\n\
  --mode M             screenshot (default; polls Page.captureScreenshot) or screencast\n\
                       (Page.startScreencast; for animated canvas/WebGL)\n\
  --frame-format F     png (default, lossless) or jpeg (screenshot mode)\n\
  --allow-origin URL   also allow this exact http origin (repeatable)\n\
  --keep-tab           skip the explicit tab close (the tab still goes with its\n\
                       isolated context when the recorder exits)\n\
\n\
environment:\n\
  CDP_URL              DevTools HTTP endpoint when --cdp is not given\n\
\n\
SAFETY: record only local builds with synthetic or seeded data, never\n\
production, signed-in or customer pages. A journey URL (and every goto, and the\n\
page origin before each step) must be plain http:// on a loopback, private-range,\n\
link-local or single-label host, or an origin given with --allow-origin; anything\n\
else is refused, and requests the tab makes to other origins are blocked.";

/// The DevTools endpoint: `--cdp` first, then a non-empty `CDP_URL`.
fn cdp_endpoint(flag: Option<String>, env: Option<OsString>) -> Result<String, String> {
    if let Some(url) = flag {
        return Ok(url);
    }
    match env.filter(|v| !v.is_empty()) {
        Some(v) => v
            .into_string()
            .map_err(|_| "CDP_URL is not UTF-8".to_owned()),
        None => Err(
            "no DevTools endpoint: pass --cdp URL or set CDP_URL (e.g. http://127.0.0.1:9222)"
                .to_owned(),
        ),
    }
}

/// Remove `flag VALUE` from `args` and return the value.
fn take_os_value(args: &mut Vec<OsString>, flag: &str) -> Result<Option<OsString>, String> {
    let Some(i) = args.iter().position(|a| a == flag) else {
        return Ok(None);
    };
    if i + 1 >= args.len() {
        return Err(format!("{flag} needs a value"));
    }
    let value = args.remove(i + 1);
    args.remove(i);
    Ok(Some(value))
}

/// [`take_os_value`] for values that must be UTF-8.
fn take_value(args: &mut Vec<OsString>, flag: &str) -> Result<Option<String>, String> {
    take_os_value(args, flag)?
        .map(|v| {
            v.into_string()
                .map_err(|_| format!("{flag}: value is not UTF-8"))
        })
        .transpose()
}

fn execute() -> Result<(), String> {
    let mut args: Vec<OsString> = std::env::args_os().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("{HELP}");
        return Ok(());
    }
    let root =
        take_os_value(&mut args, "--root")?.map_or_else(|| PathBuf::from("."), PathBuf::from);
    let journey =
        take_value(&mut args, "--journey")?.ok_or("--journey FILE is required (see --help)")?;
    let output =
        take_value(&mut args, "--output")?.ok_or("--output DIR is required (see --help)")?;
    let cdp_flag = take_value(&mut args, "--cdp")?;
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
    let cdp = cdp_endpoint(cdp_flag, std::env::var_os("CDP_URL"))?;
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
        extra_receipt_fields: serde_json::Map::new(),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_flag_wins_then_a_non_empty_environment_value() {
        let env = || Some(OsString::from("http://env:9222"));
        assert_eq!(
            cdp_endpoint(Some("http://flag:9222".into()), env()).unwrap(),
            "http://flag:9222"
        );
        assert_eq!(cdp_endpoint(None, env()).unwrap(), "http://env:9222");
        let err = cdp_endpoint(None, Some(OsString::new())).unwrap_err();
        assert!(err.contains("--cdp") && err.contains("CDP_URL"), "{err}");
        assert!(cdp_endpoint(None, None).is_err());
    }

    #[test]
    fn take_value_removes_the_pair_and_rejects_a_dangling_flag() {
        let mut args: Vec<OsString> = ["a", "--root", "r", "b"].map(Into::into).into();
        assert_eq!(
            take_value(&mut args, "--root").unwrap().as_deref(),
            Some("r")
        );
        assert_eq!(args, ["a", "b"].map(OsString::from));
        let mut dangling: Vec<OsString> = vec!["--root".into()];
        assert!(take_value(&mut dangling, "--root").is_err());
    }
}
