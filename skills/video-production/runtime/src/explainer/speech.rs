//! Speech providers: the [`SpeechProvider`] trait, the local Pocket service and synthesis.
//!
//! Pocket is the default and the only provider that has been run against a live service. Its
//! cloud siblings live in [`cloud`](crate::explainer::cloud) and refuse to run without the
//! authorisation gate.
//!
//! Pocket is **not deterministic**: the same text gives different audio on every call. Callers
//! therefore cache the take that was reviewed (see [`generation`](crate::explainer::generation))
//! rather than expecting a re-run to reproduce it.
use crate::explainer::{
    cloud::{CloudGate, CloudNeed, DataClass, GateError},
    generation::Tier,
    http::{Curl, HttpRequest},
    wav::Pcm,
};
use serde_json::{Value, json};
use std::{
    error::Error,
    io::Write,
    process::{Command, Stdio},
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// How the Pocket service itself splits text it is given, recorded in the cache key.
///
/// Under background priority the service splits at sentence ends and again every 180
/// characters; the client sends one sentence per call so the pauses stay explicit.
pub const SPLIT_POLICY: &str = "client-sentence;server-background-180";

/// Sample rate Pocket is assumed to use when its health route does not say.
pub const DEFAULT_RATE: u32 = 24_000;

/// Audio as a provider returned it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SpeechAudio {
    /// A complete mono PCM16 WAV file.
    Wav(Vec<u8>),
    /// Raw mono signed 16-bit little-endian samples at `rate`.
    Pcm16 {
        /// The sample bytes.
        bytes: Vec<u8>,
        /// Samples per second.
        rate: u32,
    },
    /// Any container ffmpeg can read (MP3, FLAC, OGG, ...); converted to mono PCM16.
    Encoded(Vec<u8>),
}

/// A source of speech.
///
/// Implementations only *describe* a request ([`SpeechProvider::build_request`]); sending is
/// done by [`synthesise`], which applies the authorisation gate to cloud tiers.
pub trait SpeechProvider {
    /// Provider id as it appears in cache keys and receipts.
    fn name(&self) -> &str;
    /// Local or cloud.
    fn tier(&self) -> Tier;
    /// Model id.
    fn model(&self) -> &str;
    /// Sample rate of the audio this provider is expected to return.
    fn sample_rate(&self) -> u32;
    /// Everything besides the text that changes the audio, for the cache key.
    fn key_params(&self, voice: &str) -> Value;
    /// The data classes a request leaves the machine with; empty for local providers.
    fn data_classes(&self) -> &[DataClass];
    /// Estimated cost of synthesising `text`, in US dollars.
    fn estimate_cost_usd(&self, text: &str) -> f64;
    /// Describe the request for one piece of text.
    ///
    /// # Errors
    ///
    /// Fails when the voice or configuration cannot be put in a request safely.
    fn build_request(&self, voice: &str, text: &str) -> Result<HttpRequest>;
    /// Turn the response into audio, fetching a follow-up resource if the API needs it.
    ///
    /// # Errors
    ///
    /// Fails when the response is not what the provider documents.
    fn decode(&self, curl: &Curl, response: Vec<u8>) -> Result<SpeechAudio>;
}

/// The local Pocket text-to-speech service.
#[derive(Clone, Debug)]
pub struct Pocket {
    endpoint: String,
    sample_rate: u32,
    build: String,
}

/// Version fields that a health route might report, in preference order.
const BUILD_FIELDS: [&str; 6] = [
    "build", "build_id", "version", "commit", "git_sha", "revision",
];

impl Pocket {
    /// A Pocket client with known parameters (no network access).
    ///
    /// # Errors
    ///
    /// Fails when `endpoint` is not a plain `http://` or `https://` URL.
    pub fn new(endpoint: &str, sample_rate: u32, build: &str) -> Result<Self> {
        let endpoint = endpoint.trim_end_matches('/');
        if !(endpoint.starts_with("http://") || endpoint.starts_with("https://"))
            || endpoint
                .chars()
                .any(|c| c.is_control() || c.is_whitespace())
        {
            return Err(format!("endpoint {endpoint:?} must be an http:// or https:// URL").into());
        }
        Ok(Self {
            endpoint: endpoint.to_owned(),
            sample_rate,
            build: build.to_owned(),
        })
    }

    /// Ask the service for its sample rate and build identity.
    ///
    /// Reads `/api/build_info` (the same handler as `/health`). The build identity is the first
    /// of `build`, `build_id`, `version`, `commit`, `git_sha`, `revision` that the response
    /// carries, and `"unreported"` when none is present, which is what the estate's service
    /// does today.
    ///
    /// # Errors
    ///
    /// Fails when the service cannot be reached or does not answer with JSON.
    pub fn probe(curl: &Curl, endpoint: &str) -> Result<Self> {
        let base = Self::new(endpoint, DEFAULT_RATE, "unreported")?;
        let reply = curl
            .send(&HttpRequest::get(&format!(
                "{}/api/build_info",
                base.endpoint
            )))
            .map_err(|e| format!("speech service at {} is not answering: {e}", base.endpoint))?;
        let info: Value = serde_json::from_slice(&reply)
            .map_err(|e| format!("speech service health reply is not JSON: {e}"))?;
        let rate = info["sample_rate"]
            .as_u64()
            .and_then(|r| u32::try_from(r).ok())
            .unwrap_or(DEFAULT_RATE);
        let build = BUILD_FIELDS
            .iter()
            .find_map(|field| info[*field].as_str().filter(|s| !s.is_empty()))
            .unwrap_or("unreported");
        Self::new(endpoint, rate, build)
    }

    /// The build identity recorded in cache keys.
    #[must_use]
    pub fn build(&self) -> &str {
        &self.build
    }

    /// The service base URL.
    #[must_use]
    pub fn endpoint(&self) -> &str {
        &self.endpoint
    }
}

impl SpeechProvider for Pocket {
    fn name(&self) -> &str {
        "pocket"
    }
    fn tier(&self) -> Tier {
        Tier::Local
    }
    fn model(&self) -> &str {
        "pocket-tts"
    }
    fn sample_rate(&self) -> u32 {
        self.sample_rate
    }
    fn key_params(&self, voice: &str) -> Value {
        json!({
            "schema": "explainer-speech/1",
            "voice": voice,
            "format": "wav",
            "sample_rate": self.sample_rate,
            "priority": "background",
            "split_policy": SPLIT_POLICY,
            "build": self.build,
        })
    }
    fn data_classes(&self) -> &[DataClass] {
        &[]
    }
    fn estimate_cost_usd(&self, _text: &str) -> f64 {
        0.0
    }
    fn build_request(&self, voice: &str, text: &str) -> Result<HttpRequest> {
        Ok(HttpRequest::post_json(
            &format!("{}/v1/audio/speech", self.endpoint),
            &json!({
                "input": text,
                "voice": voice,
                "model": "pocket-tts",
                "response_format": "wav",
                "priority": "background",
            }),
        ))
    }
    fn decode(&self, _curl: &Curl, response: Vec<u8>) -> Result<SpeechAudio> {
        Ok(SpeechAudio::Wav(response))
    }
}

/// Convert any audio ffmpeg understands to mono PCM16 at `rate`, through pipes.
fn convert_encoded(bytes: &[u8], rate: u32) -> Result<Pcm> {
    let mut child = Command::new("ffmpeg")
        .args([
            "-nostdin",
            "-v",
            "error",
            "-protocol_whitelist",
            "pipe",
            "-i",
            "pipe:0",
        ])
        .args([
            "-vn",
            "-ac",
            "1",
            "-ar",
            &rate.to_string(),
            "-c:a",
            "pcm_s16le",
            "-f",
            "wav",
            "pipe:1",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("cannot run ffmpeg to convert speech: {e}"))?;
    let mut stdin = child.stdin.take().ok_or("ffmpeg stdin unavailable")?;
    let input = bytes.to_vec();
    let writer = std::thread::spawn(move || stdin.write_all(&input));
    let out = child.wait_with_output()?;
    let _ = writer.join();
    if !out.status.success() {
        return Err(format!(
            "ffmpeg could not decode the speech: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        )
        .into());
    }
    Pcm::parse(&out.stdout)
}

impl SpeechAudio {
    /// Normalise to mono PCM16 samples.
    ///
    /// # Errors
    ///
    /// Fails when the bytes are not valid audio of the stated kind.
    pub fn into_pcm(self, expected_rate: u32) -> Result<Pcm> {
        match self {
            Self::Wav(bytes) => Pcm::parse(&bytes),
            Self::Pcm16 { bytes, rate } => {
                if bytes.len() % 2 != 0 {
                    return Err("raw PCM16 response has an odd number of bytes".into());
                }
                Ok(Pcm {
                    rate,
                    samples: bytes
                        .as_chunks::<2>()
                        .0
                        .iter()
                        .map(|pair| i16::from_le_bytes(*pair))
                        .collect(),
                })
            }
            Self::Encoded(bytes) => convert_encoded(&bytes, expected_rate),
        }
    }
}

/// Synthesise one piece of text and return the audio with the money it is estimated to cost.
///
/// Local providers are called directly. A cloud provider needs `gate`: the request is checked
/// against the authorisation (data class, file inputs, cumulative cap) and only then sent, with
/// its key read from the environment through `lookup` at this moment.
///
/// The audio is validated: mono PCM16 at the provider's declared rate, not empty, not silent.
///
/// # Errors
///
/// A [`GateError`] (boxed) when a cloud request is refused or blocked; otherwise any transport,
/// decoding or validation failure.
///
/// `on_paid` is called with the estimated cost as soon as a cloud request has been *sent
/// successfully* and before its response is decoded, so that spend is recorded even when the
/// reply turns out to be unusable. It is never called for local providers; an error from it
/// aborts the call.
pub fn synthesise(
    provider: &dyn SpeechProvider,
    curl: &Curl,
    gate: Option<&CloudGate>,
    lookup: &dyn Fn(&str) -> Option<String>,
    voice: &str,
    text: &str,
    on_paid: &mut dyn FnMut(f64) -> Result<()>,
) -> Result<(Pcm, f64)> {
    let request = provider.build_request(voice, text)?;
    let (response, cost) = match provider.tier() {
        Tier::Local => (curl.send(&request)?, 0.0),
        Tier::Cloud => {
            let gate = gate.ok_or("cloud provider refused: no authorisation gate was supplied")?;
            let estimate = provider.estimate_cost_usd(text);
            let permit = gate.permit(&CloudNeed {
                classes: provider.data_classes(),
                file_inputs: &[],
                estimated_cost_usd: estimate,
            })?;
            let reply = curl
                .send_permitted(&request, lookup, &permit)
                .map_err(|e| match e {
                    crate::explainer::http::HttpError::MissingSecret(var) => {
                        Box::new(GateError::KeyMissing(var)) as Box<dyn Error>
                    }
                    other => Box::new(other),
                })?;
            on_paid(permit.estimated_cost_usd())?;
            (reply, permit.estimated_cost_usd())
        }
    };
    let pcm = provider
        .decode(curl, response)?
        .into_pcm(provider.sample_rate())?;
    if pcm.samples.is_empty() || pcm.peak() < 2 {
        return Err("empty or silent speech returned".into());
    }
    if pcm.rate != provider.sample_rate() {
        return Err(format!(
            "speech arrived at {} Hz, expected {} Hz",
            pcm.rate,
            provider.sample_rate()
        )
        .into());
    }
    Ok((pcm, cost))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::explainer::http::fake;
    use crate::media::testutil::Scratch;
    use std::fs;

    fn tone(rate: u32, seconds: f64) -> Pcm {
        let n = (f64::from(rate) * seconds) as usize;
        Pcm {
            rate,
            samples: (0..n)
                .map(|i| ((i as f64 * 0.05).sin() * 8000.0) as i16)
                .collect(),
        }
    }

    #[test]
    fn probe_reads_rate_and_reports_an_absent_build_as_unreported() {
        let s = Scratch::new("pocket-probe");
        fs::write(
            s.path("response"),
            r#"{"status":"ok","engine":"pocket-tts","sample_rate":24000}"#,
        )
        .unwrap();
        let curl = Curl::new(fake::curl(&s.0));
        let p = Pocket::probe(&curl, "http://pocket-tts:8000/").unwrap();
        assert_eq!(
            (p.sample_rate(), p.build(), p.endpoint()),
            (24_000, "unreported", "http://pocket-tts:8000")
        );
        assert!(
            fs::read_to_string(s.path("argv"))
                .unwrap()
                .contains("http://pocket-tts:8000/api/build_info")
        );
        fs::write(
            s.path("response"),
            r#"{"sample_rate":22050,"version":"1.4.2"}"#,
        )
        .unwrap();
        let p = Pocket::probe(&curl, "http://pocket-tts:8000").unwrap();
        assert_eq!((p.sample_rate(), p.build()), (22_050, "1.4.2"));
    }

    #[test]
    fn the_cache_key_parameters_name_every_ingredient() {
        let p = Pocket::new("http://x:1", 24_000, "unreported").unwrap();
        let params = p.key_params("alba");
        for field in [
            "voice",
            "format",
            "sample_rate",
            "priority",
            "split_policy",
            "build",
            "schema",
        ] {
            assert!(!params[field].is_null(), "{field}");
        }
        assert_ne!(
            params,
            Pocket::new("http://x:1", 24_000, "v2")
                .unwrap()
                .key_params("alba")
        );
        assert_ne!(params, p.key_params("anna"));
    }

    #[test]
    fn pocket_posts_one_sentence_as_json_on_stdin() {
        let s = Scratch::new("pocket-synth");
        fs::write(s.path("response"), tone(24_000, 0.5).to_wav()).unwrap();
        let curl = Curl::new(fake::curl(&s.0));
        let pocket = Pocket::new("http://pocket-tts:8000", 24_000, "unreported").unwrap();
        let (pcm, cost) = synthesise(
            &pocket,
            &curl,
            None,
            &|_| None,
            "alba",
            "The page opens.",
            &mut |_| Ok(()),
        )
        .unwrap();
        assert_eq!((pcm.samples.len(), cost), (12_000, 0.0));
        let body: Value =
            serde_json::from_str(&fs::read_to_string(s.path("stdin")).unwrap()).unwrap();
        assert_eq!(
            body,
            json!({"input":"The page opens.","voice":"alba","model":"pocket-tts","response_format":"wav","priority":"background"})
        );
        assert!(
            !fs::read_to_string(s.path("argv"))
                .unwrap()
                .contains("The page opens")
        );
    }

    #[test]
    fn silent_wrong_rate_and_non_wav_replies_are_rejected() {
        let s = Scratch::new("pocket-bad");
        let curl = Curl::new(fake::curl(&s.0));
        let pocket = Pocket::new("http://pocket-tts:8000", 24_000, "unreported").unwrap();
        let go = |bytes: Vec<u8>| {
            fs::write(s.path("response"), bytes).unwrap();
            synthesise(&pocket, &curl, None, &|_| None, "alba", "Hi.", &mut |_| {
                Ok(())
            })
            .unwrap_err()
            .to_string()
        };
        assert!(
            go(Pcm {
                rate: 24_000,
                samples: vec![0; 100]
            }
            .to_wav())
            .contains("silent")
        );
        assert!(
            go(Pcm {
                rate: 24_000,
                samples: vec![]
            }
            .to_wav())
            .contains("silent")
        );
        assert!(go(tone(16_000, 0.1).to_wav()).contains("16000 Hz"));
        assert!(go(b"<html>502</html>".to_vec()).contains("RIFF"));
    }

    #[test]
    fn raw_pcm_with_an_odd_length_is_refused() {
        assert!(
            SpeechAudio::Pcm16 {
                bytes: vec![1, 2, 3],
                rate: 24_000
            }
            .into_pcm(24_000)
            .is_err()
        );
    }

    #[test]
    fn endpoints_must_be_plain_http_urls() {
        for bad in ["file:///x", "pocket-tts:8000", "http://a b", ""] {
            assert!(Pocket::new(bad, 24_000, "x").is_err(), "{bad:?}");
        }
    }
}
