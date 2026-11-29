//! HTTP through `curl`, with the request body, and any secret header, on stdin.
//!
//! Nothing here opens a socket itself: it drives the `curl` program (path injectable, so tests
//! use a fake) with an argument vector, never a shell. A request that carries a secret header
//! reads the key from a named environment variable *at call time* and hands curl the header
//! and the body as a config on stdin (`-K -`). The key therefore never appears in argv, on
//! disk, in logs, or in a receipt.
//! curl runs with `-q` and a cleared environment, so no `.curlrc` or proxy variable can make it
//! print or redirect the key, and its stderr is not echoed for a secret-bearing request.
//!
//! Secret-bearing requests can only be sent with a [`Permit`]
//! from the cloud authorisation gate.
use crate::explainer::cloud::Permit;
use std::{
    error::Error,
    fmt,
    io::Write,
    path::PathBuf,
    process::{Command, Stdio},
};

/// Name of the environment variable that overrides the `curl` program in the binaries.
pub const CURL_ENV: &str = "VP_CURL";

/// Environment variables curl is allowed to inherit. No proxy and no `CURL_HOME`.
const ENV_ALLOW: [&str; 5] = [
    "PATH",
    "SSL_CERT_FILE",
    "SSL_CERT_DIR",
    "CURL_CA_BUNDLE",
    "NIX_SSL_CERT_FILE",
];

/// HTTP method.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    /// `GET`.
    Get,
    /// `POST` with the request body.
    Post,
}

/// A header whose value is a secret read from the environment at call time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SecretHeader {
    /// Header name, e.g. `Authorization`.
    pub name: String,
    /// Text placed before the key in the value, e.g. `Key ` (may be empty).
    pub prefix: String,
    /// Environment variable that holds the key.
    pub env_var: String,
}

/// A request to send.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HttpRequest {
    /// Method.
    pub method: Method,
    /// Absolute `http://` or `https://` URL.
    pub url: String,
    /// Non-secret headers.
    pub headers: Vec<(String, String)>,
    /// Body, sent on stdin for `POST`.
    pub body: Vec<u8>,
    /// Optional secret header.
    pub secret: Option<SecretHeader>,
    /// Overall time limit in seconds.
    pub timeout_secs: u64,
}

impl HttpRequest {
    /// A `GET` request with a 30 second limit.
    #[must_use]
    pub fn get(url: &str) -> Self {
        Self {
            method: Method::Get,
            url: url.to_owned(),
            headers: Vec::new(),
            body: Vec::new(),
            secret: None,
            timeout_secs: 30,
        }
    }

    /// A JSON `POST` request with a 300 second limit.
    #[must_use]
    pub fn post_json(url: &str, body: &serde_json::Value) -> Self {
        Self {
            method: Method::Post,
            url: url.to_owned(),
            headers: vec![("Content-Type".into(), "application/json".into())],
            body: body.to_string().into_bytes(),
            secret: None,
            timeout_secs: 300,
        }
    }
}

/// Why a request failed.
#[derive(Debug)]
#[non_exhaustive]
pub enum HttpError {
    /// curl could not be run, or reported a failure; the message is curl's own.
    Curl(String),
    /// The environment variable that should hold the key is not set or is empty.
    MissingSecret(String),
    /// The request or its secret is malformed (bad URL scheme, control characters).
    Invalid(String),
    /// A secret-bearing request was sent without going through the authorisation gate.
    SecretNeedsPermit,
}

impl fmt::Display for HttpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Curl(m) => write!(f, "http request failed: {m}"),
            Self::MissingSecret(var) => write!(f, "{var} is not set"),
            Self::Invalid(m) => write!(f, "invalid http request: {m}"),
            Self::SecretNeedsPermit => {
                f.write_str("a secret-bearing request needs an authorisation permit")
            }
        }
    }
}

impl Error for HttpError {}

/// The `curl` program to drive.
#[derive(Clone, Debug)]
pub struct Curl {
    program: PathBuf,
}

/// Quote `text` as a curl config value: `\\`, `"` and the three whitespace escapes.
fn config_quote(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn clean(text: &str) -> bool {
    !text.chars().any(char::is_control)
}

impl Curl {
    /// Drive the given `curl` program.
    #[must_use]
    pub fn new(program: impl Into<PathBuf>) -> Self {
        Self {
            program: program.into(),
        }
    }

    /// The `curl` on `PATH`, unless `lookup(`[`CURL_ENV`]`)` names another program.
    #[must_use]
    pub fn from_lookup(lookup: &dyn Fn(&str) -> Option<String>) -> Self {
        Self::new(
            lookup(CURL_ENV)
                .filter(|v| !v.is_empty())
                .unwrap_or_else(|| "curl".into()),
        )
    }

    /// Send a request that carries no secret and return the response body.
    ///
    /// # Errors
    ///
    /// [`HttpError::SecretNeedsPermit`] if the request has a secret header; otherwise any
    /// [`HttpError`] from running curl (including an HTTP status of 400 or above).
    pub fn send(&self, request: &HttpRequest) -> Result<Vec<u8>, HttpError> {
        if request.secret.is_some() {
            return Err(HttpError::SecretNeedsPermit);
        }
        self.run(request, None)
    }

    /// Send a secret-bearing request under a permit from the authorisation gate.
    ///
    /// The key is read with `lookup` now, not earlier.
    ///
    /// # Errors
    ///
    /// [`HttpError::MissingSecret`] when the variable is unset or empty, otherwise as
    /// [`Curl::send`].
    pub fn send_permitted(
        &self,
        request: &HttpRequest,
        lookup: &dyn Fn(&str) -> Option<String>,
        permit: &Permit,
    ) -> Result<Vec<u8>, HttpError> {
        let Some(secret) = &request.secret else {
            return self.run(request, None);
        };
        // The key goes to the permit's host over https and nowhere else.
        let prefix = format!("https://{}/", permit.host());
        if !request.url.starts_with(&prefix) {
            return Err(HttpError::Invalid(format!(
                "a {} key may only be sent to {prefix}",
                permit.provider()
            )));
        }
        let key = lookup(&secret.env_var)
            .map(|k| k.trim().to_owned())
            .filter(|k| !k.is_empty())
            .ok_or_else(|| HttpError::MissingSecret(secret.env_var.clone()))?;
        if !clean(&key) || !clean(&secret.name) || !clean(&secret.prefix) {
            return Err(HttpError::Invalid(
                "secret header contains control characters".into(),
            ));
        }
        // Header and body travel together as a curl config on stdin (`-K -`): the key is
        // never in argv and never on disk, so nothing is left behind if the run is killed.
        let body = std::str::from_utf8(&request.body)
            .ok()
            .filter(|b| {
                !b.starts_with('@') && !b.chars().any(|c| c.is_control() && !"\n\r\t".contains(c))
            })
            .ok_or_else(|| HttpError::Invalid("a keyed request needs a plain text body".into()))?;
        let mut config = format!(
            "header = {}\n",
            config_quote(&format!("{}: {}{}", secret.name, secret.prefix, key))
        );
        if request.method == Method::Post {
            config += &format!("data-binary = {}\n", config_quote(body));
        }
        self.run(request, Some(config.into_bytes()))
    }

    /// `secret_config` is a curl config (the secret header and the body) to send on stdin.
    fn run(
        &self,
        request: &HttpRequest,
        secret_config: Option<Vec<u8>>,
    ) -> Result<Vec<u8>, HttpError> {
        let keyed = secret_config.is_some();
        if !(request.url.starts_with("http://") || request.url.starts_with("https://"))
            || !clean(&request.url)
            || request.url.contains(' ')
        {
            return Err(HttpError::Invalid(format!(
                "unsupported URL {:?}",
                request.url
            )));
        }
        let mut command = Command::new(&self.program);
        // `-q` must be first: it stops curl reading a `.curlrc`, which could switch on
        // `verbose` or `trace` (printing the key) or add a proxy. The environment is cleared
        // for the same reason; only the search path and the CA bundle locations pass through.
        command.env_clear();
        for name in ENV_ALLOW {
            if let Some(value) = std::env::var_os(name) {
                command.env(name, value);
            }
        }
        command
            .args([
                "-q",
                "--fail",
                "--silent",
                "--show-error",
                "--proto",
                "=http,https",
            ])
            .arg("--max-time")
            .arg(request.timeout_secs.to_string());
        for (name, value) in &request.headers {
            if !clean(name) || !clean(value) || name.contains(':') {
                return Err(HttpError::Invalid(format!("bad header {name:?}")));
            }
            command.arg("-H").arg(format!("{name}: {value}"));
        }
        if request.method == Method::Post {
            command.args(["-X", "POST"]);
        }
        if keyed {
            command.args(["-K", "-"]);
        } else if request.method == Method::Post {
            command.args(["--data-binary", "@-"]);
        }
        command
            .arg("--url")
            .arg(&request.url)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut child = command
            .spawn()
            .map_err(|e| HttpError::Curl(format!("cannot run {}: {e}", self.program.display())))?;
        let mut stdin = child
            .stdin
            .take()
            .ok_or_else(|| HttpError::Curl("curl stdin unavailable".into()))?;
        let body = secret_config.unwrap_or_else(|| request.body.clone());
        let writer = std::thread::spawn(move || stdin.write_all(&body));
        let out = child
            .wait_with_output()
            .map_err(|e| HttpError::Curl(e.to_string()))?;
        let written = writer
            .join()
            .map_err(|_| HttpError::Curl("writer thread panicked".into()))?;
        if !out.status.success() {
            // curl's own text is never echoed for a secret-bearing request.
            let message = if keyed {
                String::new()
            } else {
                String::from_utf8_lossy(&out.stderr).trim().to_owned()
            };
            return Err(HttpError::Curl(if message.is_empty() {
                format!("curl exited with {}", out.status)
            } else {
                message
            }));
        }
        // A server that answers before reading the whole body closes stdin early; that is fine
        // once curl itself succeeded.
        let _ = written;
        Ok(out.stdout)
    }
}

/// Test helper: a fake `curl` shell script that records what it was given.
#[cfg(test)]
pub mod fake {
    use std::{
        fs,
        os::unix::fs::PermissionsExt,
        path::{Path, PathBuf},
    };

    /// Write a fake curl into `dir`. It appends its argv (one per line, calls separated by
    /// `---`) to `dir/argv`, saves stdin to `dir/stdin` and prints `dir/response`.
    pub fn curl(dir: &Path) -> PathBuf {
        let script = dir.join("fake-curl");
        let body = format!(
            r#"#!/bin/sh
rec="{dir}"
[ "$1" = "--vp-probe" ] && exit 0
echo "---" >> "$rec/argv"
for a in "$@"; do
  printf '%s\n' "$a" >> "$rec/argv"
done
cat > "$rec/stdin"
cat "$rec/response"
"#,
            dir = dir.display()
        );
        fs::write(&script, body).unwrap();
        fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
        wait_executable(&script);
        script
    }

    /// Wait out `ETXTBSY`: a parallel test that forks while the script is still open for
    /// writing makes the first `exec` of it fail with "Text file busy".
    pub fn wait_executable(script: &Path) {
        for _ in 0..200 {
            match std::process::Command::new(script)
                .arg("--vp-probe")
                .output()
            {
                Ok(_) => return,
                Err(e) if e.raw_os_error() == Some(26) => {
                    std::thread::sleep(std::time::Duration::from_millis(10));
                }
                Err(e) => panic!("cannot execute {}: {e}", script.display()),
            }
        }
        panic!("{} stayed busy", script.display());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::media::testutil::Scratch;
    use std::fs;

    #[test]
    fn a_secret_request_cannot_be_sent_without_a_permit() {
        let mut request = HttpRequest::get("https://example.invalid/x");
        request.secret = Some(SecretHeader {
            name: "X".into(),
            prefix: String::new(),
            env_var: "K".into(),
        });
        assert!(matches!(
            Curl::new("curl").send(&request),
            Err(HttpError::SecretNeedsPermit)
        ));
    }

    #[test]
    fn a_plain_post_puts_the_body_on_stdin_and_never_in_argv() {
        let s = Scratch::new("http-post");
        fs::write(s.path("response"), "{\"ok\":true}").unwrap();
        let curl = Curl::new(fake::curl(&s.0));
        let body = serde_json::json!({"input": "sensitive sentence"});
        let reply = curl
            .send(&HttpRequest::post_json("http://127.0.0.1:1/v1", &body))
            .unwrap();
        assert_eq!(reply, b"{\"ok\":true}");
        assert_eq!(
            fs::read_to_string(s.path("stdin")).unwrap(),
            body.to_string()
        );
        assert!(
            !fs::read_to_string(s.path("argv"))
                .unwrap()
                .contains("sensitive")
        );
    }

    #[test]
    fn config_values_escape_quotes_backslashes_and_line_breaks() {
        assert_eq!(config_quote(r#"a "b" \ c"#), r#""a \"b\" \\ c""#);
        assert_eq!(config_quote("x\ny\tz"), "\"x\\ny\\tz\"");
    }

    #[test]
    fn unsupported_schemes_are_refused_before_curl_runs() {
        let curl = Curl::new("/nonexistent/curl");
        for url in ["file:///etc/passwd", "ftp://x/y", "http://a b/"] {
            assert!(
                matches!(
                    curl.send(&HttpRequest::get(url)),
                    Err(HttpError::Invalid(_))
                ),
                "{url}"
            );
        }
    }

    #[test]
    fn a_missing_curl_is_a_clear_error() {
        let e = Curl::new("/nonexistent/curl")
            .send(&HttpRequest::get("http://127.0.0.1:1/"))
            .unwrap_err();
        assert!(e.to_string().contains("cannot run"), "{e}");
    }

    #[test]
    fn the_curl_override_comes_from_the_injected_lookup() {
        let lookup = |name: &str| (name == CURL_ENV).then(|| "/opt/fake-curl".to_owned());
        assert_eq!(
            Curl::from_lookup(&lookup).program,
            PathBuf::from("/opt/fake-curl")
        );
        assert_eq!(Curl::from_lookup(&|_| None).program, PathBuf::from("curl"));
    }
}
