//! Live smoke test for the recorder against a real Chrome.
//!
//! Ignored by default:
//! `CDP_URL=http://127.0.0.1:9222 cargo test --test journey_live -- --ignored --nocapture`.
//! It serves `tests/fixtures/journey/index.html` from this process on a free
//! port on all interfaces, records `tour.json` and checks the outputs.
//! `JOURNEY_LIVE_HOST` is the name the browser uses to reach this process
//! (default `agentbox`, the name of the development container this test was
//! written in; use `localhost` for a browser on the same host). The host must
//! pass the recorder's local-origin rules.
use cdp_journey::{
    cdp::http_get,
    record::{FrameFormat, Mode, Options, run},
};
use std::{
    fs,
    io::{Read, Write},
    net::TcpListener,
    path::PathBuf,
    process::Command,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};

const PAGE: &str = include_str!("fixtures/journey/index.html");
const TOUR: &str = include_str!("fixtures/journey/tour.json");

fn pages(cdp: &str) -> usize {
    let list: serde_json::Value =
        serde_json::from_str(&http_get(&format!("{cdp}/json/list")).unwrap()).unwrap();
    list.as_array()
        .unwrap()
        .iter()
        .filter(|t| t["type"] == "page")
        .count()
}

#[test]
#[ignore = "needs a Chrome DevTools endpoint in CDP_URL"]
fn records_the_fixture_tour() {
    let cdp = std::env::var("CDP_URL")
        .ok()
        .filter(|v| !v.is_empty())
        .expect("set CDP_URL to the DevTools HTTP endpoint, e.g. http://127.0.0.1:9222");
    let cdp = cdp.trim_end_matches('/').to_owned();
    let host = std::env::var("JOURNEY_LIVE_HOST").unwrap_or_else(|_| "agentbox".into());
    let listener = TcpListener::bind("0.0.0.0:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let port = listener.local_addr().unwrap().port();
    let stop = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&stop);
    let server = thread::spawn(move || {
        while !flag.load(Ordering::SeqCst) {
            match listener.accept() {
                Ok((mut stream, _)) => {
                    // One thread per connection: Chrome opens idle preconnect sockets
                    // that must not block the next request.
                    thread::spawn(move || {
                        stream.set_nonblocking(false).ok();
                        stream.set_read_timeout(Some(Duration::from_secs(2))).ok();
                        let mut buf = [0u8; 2048];
                        if stream.read(&mut buf).unwrap_or(0) == 0 {
                            return;
                        }
                        let head = format!(
                            "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                            PAGE.len()
                        );
                        let _ = stream.write_all(head.as_bytes());
                        let _ = stream.write_all(PAGE.as_bytes());
                    });
                }
                Err(_) => thread::sleep(Duration::from_millis(20)),
            }
        }
    });

    let root: PathBuf = std::env::temp_dir().join(format!("journey-live-{}", std::process::id()));
    fs::create_dir_all(root.join("journeys")).unwrap();
    fs::write(
        root.join("journeys/tour.json"),
        TOUR.replace("HOST", &host)
            .replace("PORT", &port.to_string()),
    )
    .unwrap();
    let before = pages(&cdp);
    let result = run(&Options {
        root: root.clone(),
        journey: "journeys/tour.json".into(),
        output: "assets/tour".into(),
        cdp: cdp.clone(),
        fps: 15,
        keep_tab: false,
        mode: Mode::Screenshot,
        format: FrameFormat::Png,
        allow_origins: vec![],
        extra_receipt_fields: serde_json::Map::new(),
    });
    stop.store(true, Ordering::SeqCst);
    server.join().unwrap();
    let after = pages(&cdp);
    let report = result.unwrap();
    assert_eq!(before, after, "the recorder must close its own tab");
    assert_eq!(report.frame_size, (2400, 1350));

    let events: serde_json::Value =
        serde_json::from_slice(&fs::read(root.join("assets/tour/events.json")).unwrap()).unwrap();
    assert_eq!(events["schema"], "journey-events/1");
    assert_eq!(events["marks"].as_array().unwrap().len(), 3);
    // The fixture asks for an off-site image; the request must be refused, and the record
    // names the origin only.
    assert_eq!(
        events["blocked_origins"],
        serde_json::json!(["http://offsite.example.com"])
    );
    let cuts = events["cuts"].as_array().unwrap();
    assert_eq!(cuts.len(), 2);
    assert_eq!(cuts[0]["reason"], "skip_until");
    assert!(
        cuts[0]["removed"].as_f64().unwrap() > 1.5,
        "the 3 s timer is mostly cut"
    );
    assert_eq!(cuts[1]["reason"], "goto");
    let probe = Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-select_streams",
            "v:0",
            "-show_entries",
            "stream=width,height,pix_fmt",
            "-of",
            "csv=p=0",
        ])
        .arg(root.join("assets/tour/capture.mp4"))
        .output()
        .unwrap();
    assert_eq!(
        String::from_utf8_lossy(&probe.stdout).trim(),
        "2400,1350,yuv420p"
    );
    println!(
        "LIVE poll_fps {} tabs {before} -> {after}",
        events["capture"]["poll_fps"]
    );
    println!("LIVE output kept at {}", root.display());
}
