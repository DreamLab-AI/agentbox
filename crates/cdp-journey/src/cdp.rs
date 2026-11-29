//! A small synchronous Chrome DevTools Protocol client over a plain WebSocket.
//!
//! The client connects to the host name in the DevTools URL and sends that
//! name as the `Host` header, so an endpoint reached by a container or DNS
//! name works without IP resolution as long as the browser (or a proxy in
//! front of it) accepts that `Host` and returns WebSocket URLs on it. HTTP
//! discovery (`/json/version`, `/json/list`) goes through `curl` with an
//! argument vector, never a shell.
//!
//! A [`Cdp`] owns one connection. [`Cdp::call`] sends a command and reads until
//! the matching response arrives, queueing any events that come in between;
//! [`Cdp::next_event`] drains the queue and then reads the socket. A [`Mux`]
//! shares one connection between threads.
//!
//! ```no_run
//! use cdp_journey::cdp::{Cdp, http_get};
//! use serde_json::{Value, json};
//!
//! let version: Value = serde_json::from_str(&http_get("http://127.0.0.1:9222/json/version")?)
//!     .map_err(|e| e.to_string())?;
//! let ws = version["webSocketDebuggerUrl"].as_str().ok_or("no WebSocket URL")?;
//! let mut browser = Cdp::connect(ws)?;
//! let targets = browser.call("Target.getTargets", json!({}))?;
//! println!("{}", targets["targetInfos"]);
//! # Ok::<(), String>(())
//! ```
use serde_json::{Value, json};
use std::{
    collections::{HashMap, VecDeque},
    io::ErrorKind,
    net::TcpStream,
    process::Command,
    sync::{Arc, Mutex, mpsc},
    thread,
    time::{Duration, Instant},
};
use tungstenite::{Message, WebSocket, protocol::WebSocketConfig};

/// Default time a command may wait for its response.
pub const CALL_TIMEOUT: Duration = Duration::from_secs(30);

/// A protocol event: method name and parameters.
#[derive(Clone, Debug, PartialEq)]
pub struct Event {
    /// Event method, e.g. `Page.loadEventFired`.
    pub method: String,
    /// Event parameters (`null` when absent).
    pub params: Value,
}

/// One DevTools WebSocket connection (a browser or a single page target).
pub struct Cdp {
    ws: WebSocket<TcpStream>,
    next_id: u64,
    events: VecDeque<Event>,
}

/// `GET url` through `curl`, returning the body.
///
/// Fails with a one-line message when curl is missing, the connection fails or
/// the status is not 2xx.
pub fn http_get(url: &str) -> Result<String, String> {
    http(&[
        "--fail",
        "--silent",
        "--show-error",
        "--max-time",
        "10",
        url,
    ])
}

fn http(args: &[&str]) -> Result<String, String> {
    // `-q` first: no `.curlrc`. No proxy either: DevTools is a local endpoint.
    let out = Command::new("curl")
        .args(["-q", "--noproxy", "*"])
        .args(args)
        .output()
        .map_err(|e| format!("cannot run curl: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "curl {}: {}",
            args.last().unwrap_or(&""),
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// `host:port` of an `http://` or `ws://` URL.
///
/// ```
/// use cdp_journey::cdp::authority;
/// assert_eq!(authority("http://chrome:9222/json").unwrap(), "chrome:9222");
/// assert_eq!(authority("ws://10.0.0.2:9222").unwrap(), "10.0.0.2:9222");
/// assert!(authority("chrome:9222").is_err());
/// ```
pub fn authority(url: &str) -> Result<String, String> {
    let rest = url
        .strip_prefix("http://")
        .or_else(|| url.strip_prefix("ws://"))
        .ok_or_else(|| format!("DevTools endpoint must be http:// or ws://, got {url}"))?;
    let auth = rest.split('/').next().unwrap_or("");
    if auth.is_empty() || auth.contains('@') {
        return Err(format!("bad DevTools endpoint {url}"));
    }
    Ok(auth.to_owned())
}

/// The page-target WebSocket URL for `target_id` on the endpoint `base`.
///
/// ```
/// use cdp_journey::cdp::page_ws_url;
/// assert_eq!(
///     page_ws_url("http://127.0.0.1:9222", "ABC").unwrap(),
///     "ws://127.0.0.1:9222/devtools/page/ABC"
/// );
/// ```
pub fn page_ws_url(base: &str, target_id: &str) -> Result<String, String> {
    Ok(format!(
        "ws://{}/devtools/page/{target_id}",
        authority(base)?
    ))
}

impl Cdp {
    /// Connect to a `ws://host:port/path` DevTools URL.
    pub fn connect(ws_url: &str) -> Result<Self, String> {
        let auth = authority(ws_url)?;
        let stream = TcpStream::connect(&auth).map_err(|e| format!("connect {auth}: {e}"))?;
        stream.set_nodelay(true).ok();
        stream
            .set_read_timeout(Some(Duration::from_secs(10)))
            .map_err(|e| e.to_string())?;
        // Screenshots of a 2400x1350 frame are several MiB once base64-encoded.
        let config = WebSocketConfig::default()
            .max_message_size(Some(256 << 20))
            .max_frame_size(Some(256 << 20));
        let (ws, _) = tungstenite::client::client_with_config(ws_url, stream, Some(config))
            .map_err(|e| format!("WebSocket handshake with {ws_url}: {e}"))?;
        Ok(Self {
            ws,
            next_id: 0,
            events: VecDeque::new(),
        })
    }

    /// Send `method` and wait up to [`CALL_TIMEOUT`] for its result.
    pub fn call(&mut self, method: &str, params: Value) -> Result<Value, String> {
        self.call_timeout(method, params, CALL_TIMEOUT)
    }

    /// Send `method` and wait up to `limit` for its result. A protocol error
    /// response becomes `Err("method: message")`.
    pub fn call_timeout(
        &mut self,
        method: &str,
        params: Value,
        limit: Duration,
    ) -> Result<Value, String> {
        self.next_id += 1;
        let id = self.next_id;
        let text = json!({"id": id, "method": method, "params": params}).to_string();
        self.ws
            .send(Message::text(text))
            .map_err(|e| format!("{method}: send failed: {e}"))?;
        let deadline = Instant::now() + limit;
        loop {
            let left = deadline
                .checked_duration_since(Instant::now())
                .ok_or_else(|| format!("{method}: no response within {} ms", limit.as_millis()))?;
            let Some(message) = self.read(left)? else {
                continue;
            };
            if message.get("id").and_then(Value::as_u64) == Some(id) {
                if let Some(err) = message.get("error") {
                    let text = err
                        .get("message")
                        .and_then(Value::as_str)
                        .unwrap_or("protocol error");
                    return Err(format!("{method}: {text}"));
                }
                return Ok(message.get("result").cloned().unwrap_or(Value::Null));
            }
            self.queue(message);
        }
    }

    /// The next event: queued ones first, otherwise read the socket for up to
    /// `timeout`. `Ok(None)` means nothing arrived in time.
    pub fn next_event(&mut self, timeout: Duration) -> Result<Option<Event>, String> {
        if let Some(event) = self.events.pop_front() {
            return Ok(Some(event));
        }
        if let Some(message) = self.read(timeout)? {
            self.queue(message);
        }
        Ok(self.events.pop_front())
    }

    /// Discard every queued event.
    pub fn clear_events(&mut self) {
        self.events.clear();
    }

    fn queue(&mut self, message: Value) {
        if let Some(method) = message.get("method").and_then(Value::as_str) {
            self.events.push_back(Event {
                method: method.to_owned(),
                params: message.get("params").cloned().unwrap_or(Value::Null),
            });
        }
    }

    /// Read one JSON text message, or `None` on timeout / non-text frames.
    fn read(&mut self, timeout: Duration) -> Result<Option<Value>, String> {
        let timeout = timeout.max(Duration::from_millis(1));
        self.ws
            .get_ref()
            .set_read_timeout(Some(timeout))
            .map_err(|e| e.to_string())?;
        match self.ws.read() {
            Ok(Message::Text(text)) => serde_json::from_str(text.as_str())
                .map(Some)
                .map_err(|e| format!("bad JSON from browser: {e}")),
            Ok(Message::Close(_)) => Err("the browser closed the connection".into()),
            Ok(_) => Ok(None),
            Err(tungstenite::Error::Io(e))
                if matches!(
                    e.kind(),
                    ErrorKind::WouldBlock | ErrorKind::TimedOut | ErrorKind::Interrupted
                ) =>
            {
                Ok(None)
            }
            Err(e) => Err(format!("WebSocket read failed: {e}")),
        }
    }
}

type Reply = mpsc::Sender<Result<Value, String>>;

struct Request {
    method: String,
    params: Value,
    reply: Reply,
}

/// State shared between a [`Mux`] and its pump thread.
#[derive(Default)]
struct MuxShared {
    subscribers: Mutex<Vec<(String, mpsc::Sender<Value>)>>,
    closed: Mutex<Option<String>>,
}

/// A page connection shared by several threads.
///
/// Emulation overrides are per DevTools session and scale that session's input,
/// so the actor (input) and the capturer (screenshots) must use one session.
/// A pump thread owns the WebSocket: handles send commands to it, it routes each
/// response to its caller by id and each event to the matching subscribers.
/// Cloning a `Mux` shares the connection; the pump stops when every clone is gone.
#[derive(Clone)]
pub struct Mux {
    requests: mpsc::Sender<Request>,
    shared: Arc<MuxShared>,
}

impl Mux {
    /// Connect to a `ws://host:port/path` DevTools URL and start the pump.
    pub fn connect(ws_url: &str) -> Result<Self, String> {
        let Cdp { ws, .. } = Cdp::connect(ws_url)?;
        let (requests, inbox) = mpsc::channel::<Request>();
        let shared = Arc::new(MuxShared::default());
        let pump_shared = Arc::clone(&shared);
        thread::spawn(move || pump(ws, &inbox, &pump_shared));
        Ok(Self { requests, shared })
    }

    /// Send `method` and wait up to [`CALL_TIMEOUT`] for its result.
    pub fn call(&self, method: &str, params: Value) -> Result<Value, String> {
        self.call_timeout(method, params, CALL_TIMEOUT)
    }

    /// Send `method` and wait up to `limit` for its result. A response that
    /// arrives after the timeout is discarded.
    pub fn call_timeout(
        &self,
        method: &str,
        params: Value,
        limit: Duration,
    ) -> Result<Value, String> {
        let (reply, answer) = mpsc::channel();
        self.requests
            .send(Request {
                method: method.to_owned(),
                params,
                reply,
            })
            .map_err(|_| self.closed_reason(method))?;
        match answer.recv_timeout(limit) {
            Ok(result) => result,
            Err(mpsc::RecvTimeoutError::Timeout) => Err(format!(
                "{method}: no response within {} ms",
                limit.as_millis()
            )),
            Err(mpsc::RecvTimeoutError::Disconnected) => Err(self.closed_reason(method)),
        }
    }

    /// Receive the parameters of every future `method` event. Subscribe
    /// *before* the command that triggers the event.
    pub fn subscribe(&self, method: &str) -> mpsc::Receiver<Value> {
        let (tx, rx) = mpsc::channel();
        if let Ok(mut subs) = self.shared.subscribers.lock() {
            subs.push((method.to_owned(), tx));
        }
        rx
    }

    fn closed_reason(&self, method: &str) -> String {
        let why = self.shared.closed.lock().ok().and_then(|c| c.clone());
        format!(
            "{method}: connection closed{}",
            why.map(|w| format!(" ({w})")).unwrap_or_default()
        )
    }
}

fn pump(mut ws: WebSocket<TcpStream>, inbox: &mpsc::Receiver<Request>, shared: &MuxShared) {
    let mut next_id = 0u64;
    let mut pending: HashMap<u64, Reply> = HashMap::new();
    let reason = loop {
        loop {
            match inbox.try_recv() {
                Ok(req) => {
                    next_id += 1;
                    let text = json!({"id": next_id, "method": req.method, "params": req.params})
                        .to_string();
                    match ws.send(Message::text(text)) {
                        Ok(()) => {
                            pending.insert(next_id, req.reply);
                        }
                        Err(e) => {
                            let _ = req
                                .reply
                                .send(Err(format!("{}: send failed: {e}", req.method)));
                            break;
                        }
                    }
                }
                Err(mpsc::TryRecvError::Empty) => break,
                Err(mpsc::TryRecvError::Disconnected) => return,
            }
        }
        ws.get_ref()
            .set_read_timeout(Some(Duration::from_millis(2)))
            .ok();
        match ws.read() {
            Ok(Message::Text(text)) => {
                let Ok(message) = serde_json::from_str::<Value>(text.as_str()) else {
                    continue;
                };
                if let Some(id) = message.get("id").and_then(Value::as_u64) {
                    if let Some(reply) = pending.remove(&id) {
                        let result = match message.get("error") {
                            Some(err) => Err(format!(
                                "protocol error: {}",
                                err.get("message")
                                    .and_then(Value::as_str)
                                    .unwrap_or("unknown")
                            )),
                            None => Ok(message.get("result").cloned().unwrap_or(Value::Null)),
                        };
                        let _ = reply.send(result);
                    }
                } else if let Some(method) = message.get("method").and_then(Value::as_str) {
                    let params = message.get("params").cloned().unwrap_or(Value::Null);
                    if let Ok(mut subs) = shared.subscribers.lock() {
                        subs.retain(|(m, tx)| m != method || tx.send(params.clone()).is_ok());
                    }
                }
            }
            Ok(Message::Close(_)) => break "the browser closed the connection".to_owned(),
            Ok(_) => {}
            Err(tungstenite::Error::Io(e))
                if matches!(
                    e.kind(),
                    ErrorKind::WouldBlock | ErrorKind::TimedOut | ErrorKind::Interrupted
                ) => {}
            Err(e) => break format!("WebSocket read failed: {e}"),
        }
    };
    if let Ok(mut closed) = shared.closed.lock() {
        *closed = Some(reason);
    }
    // Dropping `pending` wakes every waiting caller with "connection closed".
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{net::TcpListener, thread};

    /// Serve one connection: answer each command with `{"echo": method}`;
    /// `Mock.fail` gets an error; `Mock.event` is preceded by an event.
    fn mock_server() -> (String, thread::JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let handle = thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let mut ws = tungstenite::accept(stream).unwrap();
            while let Ok(Message::Text(text)) = ws.read() {
                let v: Value = serde_json::from_str(text.as_str()).unwrap();
                let id = v["id"].clone();
                let method = v["method"].as_str().unwrap().to_owned();
                if method == "Mock.event" {
                    let ev = json!({"method": "Mock.happened", "params": {"n": 1}});
                    ws.send(Message::text(ev.to_string())).unwrap();
                }
                let reply = if method == "Mock.fail" {
                    json!({"id": id, "error": {"code": -32000, "message": "nope"}})
                } else {
                    json!({"id": id, "result": {"echo": method, "params": v["params"]}})
                };
                ws.send(Message::text(reply.to_string())).unwrap();
            }
        });
        (
            format!("ws://127.0.0.1:{}/devtools/page/X", addr.port()),
            handle,
        )
    }

    #[test]
    fn call_round_trips_and_queues_events() {
        let (url, handle) = mock_server();
        let mut cdp = Cdp::connect(&url).unwrap();
        let r = cdp.call("Mock.hello", json!({"a": 1})).unwrap();
        assert_eq!(r["echo"], "Mock.hello");
        assert_eq!(r["params"]["a"], 1);
        let r = cdp.call("Mock.event", json!({})).unwrap();
        assert_eq!(r["echo"], "Mock.event");
        let ev = cdp.next_event(Duration::from_millis(50)).unwrap().unwrap();
        assert_eq!(ev.method, "Mock.happened");
        assert_eq!(ev.params["n"], 1);
        assert!(cdp.next_event(Duration::from_millis(30)).unwrap().is_none());
        drop(cdp);
        handle.join().unwrap();
    }

    #[test]
    fn protocol_errors_name_the_method() {
        let (url, handle) = mock_server();
        let mut cdp = Cdp::connect(&url).unwrap();
        let err = cdp.call("Mock.fail", json!({})).unwrap_err();
        assert_eq!(err, "Mock.fail: nope");
        drop(cdp);
        handle.join().unwrap();
    }

    #[test]
    fn a_silent_server_times_out() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let handle = thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let mut ws = tungstenite::accept(stream).unwrap();
            let _ = ws.read(); // swallow the command, never answer
            let _ = ws.read();
        });
        let mut cdp = Cdp::connect(&format!("ws://127.0.0.1:{port}/x")).unwrap();
        let err = cdp
            .call_timeout("Mock.hang", json!({}), Duration::from_millis(150))
            .unwrap_err();
        assert!(err.contains("no response"), "{err}");
        drop(cdp);
        handle.join().unwrap();
    }

    /// Answers the first command only after the second has arrived.
    #[test]
    fn mux_routes_out_of_order_replies_to_the_right_caller() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let server = thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let mut ws = tungstenite::accept(stream).unwrap();
            let mut seen = Vec::new();
            while seen.len() < 2 {
                if let Ok(Message::Text(t)) = ws.read() {
                    seen.push(serde_json::from_str::<Value>(t.as_str()).unwrap());
                }
            }
            ws.send(Message::text(
                json!({"method": "Mock.tick", "params": {"n": 7}}).to_string(),
            ))
            .unwrap();
            for v in seen.iter().rev() {
                let reply = json!({"id": v["id"], "result": {"echo": v["method"]}});
                ws.send(Message::text(reply.to_string())).unwrap();
            }
            let _ = ws.read();
        });
        let mux = Mux::connect(&format!("ws://127.0.0.1:{port}/x")).unwrap();
        let ticks = mux.subscribe("Mock.tick");
        let (a, b) = (mux.clone(), mux.clone());
        let ta = thread::spawn(move || a.call("Mock.a", json!({})).unwrap());
        thread::sleep(Duration::from_millis(100));
        let tb = thread::spawn(move || b.call("Mock.b", json!({})).unwrap());
        assert_eq!(ta.join().unwrap()["echo"], "Mock.a");
        assert_eq!(tb.join().unwrap()["echo"], "Mock.b");
        assert_eq!(ticks.recv_timeout(Duration::from_secs(1)).unwrap()["n"], 7);
        drop(mux);
        server.join().unwrap();
    }

    /// Live probe of a DevTools endpoint:
    /// `CDP_URL=http://127.0.0.1:9222 cargo test -- --ignored probe --nocapture`.
    #[test]
    #[ignore = "needs a Chrome DevTools endpoint in CDP_URL"]
    fn probe_live_browser() {
        let base = std::env::var("CDP_URL")
            .ok()
            .filter(|v| !v.is_empty())
            .expect("set CDP_URL to the DevTools HTTP endpoint, e.g. http://127.0.0.1:9222");
        let base = base.trim_end_matches('/');
        let pages = |b: &str| {
            let list: Value =
                serde_json::from_str(&http_get(&format!("{b}/json/list")).unwrap()).unwrap();
            list.as_array()
                .unwrap()
                .iter()
                .filter(|t| t["type"] == "page")
                .count()
        };
        let before = pages(base);
        let version: Value =
            serde_json::from_str(&http_get(&format!("{base}/json/version")).unwrap()).unwrap();
        let mut browser = Cdp::connect(version["webSocketDebuggerUrl"].as_str().unwrap()).unwrap();
        let id = browser
            .call("Target.createTarget", json!({"url": "about:blank"}))
            .unwrap()["targetId"]
            .as_str()
            .unwrap()
            .to_owned();
        let mut page = Cdp::connect(&page_ws_url(base, &id).unwrap()).unwrap();
        page.call("Page.enable", json!({})).unwrap();
        page.call(
            "Emulation.setDeviceMetricsOverride",
            json!({"width":1600,"height":900,"deviceScaleFactor":1.5,"mobile":false}),
        )
        .unwrap();
        page.call(
            "Emulation.setEmulatedMedia",
            json!({"features":[{"name":"prefers-color-scheme","value":"dark"}]}),
        )
        .unwrap();
        page.call("Page.bringToFront", json!({})).unwrap();
        for (fmt, q) in [("png", 0), ("jpeg", 90)] {
            let t = Instant::now();
            let mut size = 0;
            let mut dims = (0, 0);
            for _ in 0..30 {
                let r = page.call("Page.captureScreenshot", json!({"format": fmt, "quality": q, "captureBeyondViewport": false, "optimizeForSpeed": true})).unwrap();
                let data = r["data"].as_str().unwrap();
                size = data.len();
                let bytes = data_encoding::BASE64.decode(data.as_bytes()).unwrap();
                dims = if fmt == "png" {
                    (
                        u32::from_be_bytes(bytes[16..20].try_into().unwrap()),
                        u32::from_be_bytes(bytes[20..24].try_into().unwrap()),
                    )
                } else {
                    (0, 0)
                };
            }
            println!(
                "PROBE {fmt}: {:.1} fps, b64 {size} bytes, dims {dims:?}",
                30.0 / t.elapsed().as_secs_f64()
            );
        }
        page.call("Page.startScreencast", json!({"format":"jpeg","quality":90,"maxWidth":2400,"maxHeight":1350,"everyNthFrame":1})).unwrap();
        page.call(
            "Runtime.evaluate",
            json!({"expression": "document.body.style.background='#c33'"}),
        )
        .unwrap();
        let mut seen = 0;
        while seen < 3 {
            let Some(ev) = page.next_event(Duration::from_secs(3)).unwrap() else {
                break;
            };
            if ev.method == "Page.screencastFrame" {
                seen += 1;
                println!(
                    "PROBE screencast {} meta {}",
                    ev.method, ev.params["metadata"]
                );
                let data = ev.params["data"].as_str().unwrap();
                let bytes = data_encoding::BASE64.decode(data.as_bytes()).unwrap();
                println!(
                    "PROBE screencast jpeg len {} head {:?}",
                    bytes.len(),
                    &bytes[..4]
                );
                let sid = ev.params["sessionId"].as_i64().unwrap();
                page.call("Page.screencastFrameAck", json!({"sessionId": sid}))
                    .unwrap();
            }
        }
        browser
            .call("Target.closeTarget", json!({"targetId": id}))
            .unwrap();
        println!("PROBE pages before {before} after {}", pages(base));
    }
}
