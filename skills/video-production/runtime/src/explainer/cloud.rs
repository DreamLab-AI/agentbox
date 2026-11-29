//! Cloud providers behind an authorisation gate. **Scaffold: unverified against the live APIs.**
//!
//! Nothing in this module has been run against ElevenLabs or fal: the estate holds no keys and
//! no external call was made while building it. The gate, the request construction and the
//! secret handling are unit-tested against a fake `curl`; the endpoint paths, model ids,
//! response shapes and prices below are *configuration with documented defaults*, taken from
//! memory of the public documentation, and must be checked before first use. Every default is
//! overridable through the provider struct's public fields.
//!
//! # The gate
//!
//! A cloud request runs only when the production root holds `cloud-authorisation.json`:
//!
//! ```json
//! {"schema": "cloud-authorisation/1", "provider": "fal",
//!  "data_classes": ["narration_text", "music_prompt"], "spend_cap_usd": 5.0,
//!  "authorised_by": "operator", "date": "2026-11-29"}
//! ```
//!
//! (an array of such objects authorises several providers). The gate refuses a request that
//! carries a data class the file does not list, that carries no declared data class at all,
//! that has any file input (source code, screenshots and captures never leave), or whose
//! estimated cost would take the cumulative spend in the receipt ledger past
//! `spend_cap_usd`. A missing key in the environment is *blocked*, not an error to work
//! around. A [`Permit`] is the only way to send a secret-bearing request.
use crate::explainer::{
    generation::{Tier, ledger_spend},
    http::{HttpRequest, Method, SecretHeader},
    speech::{SpeechAudio, SpeechProvider},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    error::Error,
    fmt, fs,
    path::{Path, PathBuf},
};

/// File name of the authorisation in the production root.
pub const AUTHORISATION_FILE: &str = "cloud-authorisation.json";
/// The `schema` value of an authorisation.
pub const AUTHORISATION_SCHEMA: &str = "cloud-authorisation/1";

/// A class of data that may leave the machine.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DataClass {
    /// Narration text sent to a speech service.
    NarrationText,
    /// A text prompt sent to a music service.
    MusicPrompt,
    /// A text prompt sent to an image or video service.
    VisualPrompt,
}

impl fmt::Display for DataClass {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NarrationText => "narration_text",
            Self::MusicPrompt => "music_prompt",
            Self::VisualPrompt => "visual_prompt",
        })
    }
}

/// One provider's authorisation.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Authorisation {
    /// Must be [`AUTHORISATION_SCHEMA`].
    pub schema: String,
    /// The provider this authorises.
    pub provider: String,
    /// Data classes that may be sent. An unknown class makes the file unreadable (fail closed).
    pub data_classes: Vec<DataClass>,
    /// Total spend allowed for this provider, in US dollars, across all runs.
    pub spend_cap_usd: f64,
    /// Who authorised it.
    pub authorised_by: String,
    /// When (`YYYY-MM-DD`).
    pub date: String,
}

/// Why the gate said no.
#[derive(Debug, PartialEq)]
#[non_exhaustive]
pub enum GateError {
    /// No `cloud-authorisation.json`, or none for this provider.
    NotAuthorised(String),
    /// The file exists but cannot be trusted.
    Invalid(String),
    /// The request carries a data class that is not listed (or none was declared).
    DataClassRefused(String),
    /// The request carries a file input; files never leave the machine.
    FileInputRefused(String),
    /// The estimated cost would exceed the cumulative cap.
    CapExceeded {
        /// The cap in the authorisation.
        cap: f64,
        /// Spend already in the ledger.
        spent: f64,
        /// Estimated cost of this request.
        estimate: f64,
    },
    /// The ledger could not be read, so the spend is unknown.
    LedgerUnreadable(String),
    /// The API key is not in the environment. Blocked, not an error to work around.
    KeyMissing(String),
}

impl GateError {
    /// Whether the run is *blocked* (waiting on the operator) rather than refused.
    #[must_use]
    pub fn is_blocked(&self) -> bool {
        matches!(self, Self::KeyMissing(_) | Self::NotAuthorised(_))
    }
}

impl fmt::Display for GateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotAuthorised(m) => write!(f, "BLOCKED: cloud call not authorised: {m}"),
            Self::Invalid(m) => write!(f, "refused: {AUTHORISATION_FILE} is unusable: {m}"),
            Self::DataClassRefused(m) => write!(f, "refused: {m}"),
            Self::FileInputRefused(p) => {
                write!(
                    f,
                    "refused: file input {p} may not be sent to a cloud provider"
                )
            }
            Self::CapExceeded {
                cap,
                spent,
                estimate,
            } => write!(
                f,
                "refused: estimated ${estimate:.4} on top of ${spent:.4} already spent exceeds the ${cap:.2} cap"
            ),
            Self::LedgerUnreadable(m) => write!(f, "refused: spend ledger unreadable: {m}"),
            Self::KeyMissing(var) => write!(
                f,
                "BLOCKED: {var} is not set; the operator must provide the key"
            ),
        }
    }
}

impl Error for GateError {}

/// What a cloud request would send and cost.
#[derive(Clone, Debug)]
pub struct CloudNeed<'a> {
    /// Every class of data in the request. Must not be empty.
    pub classes: &'a [DataClass],
    /// Every file the request would upload. Must be empty.
    pub file_inputs: &'a [PathBuf],
    /// Estimated cost in US dollars.
    pub estimated_cost_usd: f64,
}

/// Proof that the gate approved one request. Only [`CloudGate::permit`] makes one.
#[derive(Debug)]
pub struct Permit {
    provider: String,
    host: &'static str,
    estimated_cost_usd: f64,
}

/// ElevenLabs API host. Fixed in code: a key is only ever sent here.
pub const ELEVENLABS_HOST: &str = "api.elevenlabs.io";
/// fal API host. Fixed in code: a key is only ever sent here.
pub const FAL_HOST: &str = "fal.run";

/// The one host a provider's key may be sent to, over https. `None` for an unknown provider.
#[must_use]
pub fn provider_host(provider: &str) -> Option<&'static str> {
    match provider {
        "elevenlabs" => Some(ELEVENLABS_HOST),
        "fal" => Some(FAL_HOST),
        _ => None,
    }
}

impl Permit {
    /// The provider the permit is for.
    #[must_use]
    pub fn provider(&self) -> &str {
        &self.provider
    }

    /// The only host a request sent under this permit may address.
    #[must_use]
    pub fn host(&self) -> &'static str {
        self.host
    }

    /// The cost estimate that was checked against the cap.
    #[must_use]
    pub fn estimated_cost_usd(&self) -> f64 {
        self.estimated_cost_usd
    }
}

/// The authorisation for one provider, plus the ledger that tracks its spend.
#[derive(Clone, Debug)]
pub struct CloudGate {
    authorisation: Authorisation,
    ledger: PathBuf,
}

impl CloudGate {
    /// Open the gate for `provider` from `<root>/cloud-authorisation.json`.
    ///
    /// # Errors
    ///
    /// [`GateError::NotAuthorised`] when the file or the provider's entry is missing;
    /// [`GateError::Invalid`] when it is unreadable, has the wrong schema, or a bad cap.
    pub fn open(root: &Path, provider: &str, ledger: &Path) -> Result<Self, GateError> {
        let path = root.join(AUTHORISATION_FILE);
        let bytes = fs::read(&path).map_err(|_| {
            GateError::NotAuthorised(format!(
                "{AUTHORISATION_FILE} not found in the production root"
            ))
        })?;
        let value: Value =
            serde_json::from_slice(&bytes).map_err(|e| GateError::Invalid(e.to_string()))?;
        let entries = match value {
            Value::Array(items) => items,
            single => vec![single],
        };
        for entry in entries {
            let auth: Authorisation =
                serde_json::from_value(entry).map_err(|e| GateError::Invalid(e.to_string()))?;
            if auth.schema != AUTHORISATION_SCHEMA {
                return Err(GateError::Invalid(format!(
                    "schema must be {AUTHORISATION_SCHEMA}"
                )));
            }
            if !(auth.spend_cap_usd.is_finite() && auth.spend_cap_usd >= 0.0) {
                return Err(GateError::Invalid(
                    "spend_cap_usd must be a non-negative number".into(),
                ));
            }
            if auth.provider == provider {
                return Ok(Self {
                    authorisation: auth,
                    ledger: ledger.to_owned(),
                });
            }
        }
        Err(GateError::NotAuthorised(format!(
            "{AUTHORISATION_FILE} does not authorise provider {provider:?}"
        )))
    }

    /// The authorisation this gate enforces.
    #[must_use]
    pub fn authorisation(&self) -> &Authorisation {
        &self.authorisation
    }

    /// Approve or refuse one request.
    ///
    /// The ledger is re-read on every call, so spend from earlier runs and earlier requests in
    /// this run both count against the cap.
    ///
    /// # Errors
    ///
    /// A [`GateError`] naming the first rule the request breaks.
    pub fn permit(&self, need: &CloudNeed<'_>) -> Result<Permit, GateError> {
        if need.classes.is_empty() {
            return Err(GateError::DataClassRefused(
                "the request declares no data class".into(),
            ));
        }
        for class in need.classes {
            if !self.authorisation.data_classes.contains(class) {
                return Err(GateError::DataClassRefused(format!(
                    "data class {class} is not authorised for {}",
                    self.authorisation.provider
                )));
            }
        }
        if let Some(file) = need.file_inputs.first() {
            return Err(GateError::FileInputRefused(file.display().to_string()));
        }
        if !(need.estimated_cost_usd.is_finite() && need.estimated_cost_usd >= 0.0) {
            return Err(GateError::Invalid(
                "cost estimate is not a non-negative number".into(),
            ));
        }
        let spent = ledger_spend(&self.ledger, &self.authorisation.provider)
            .map_err(|e| GateError::LedgerUnreadable(e.to_string()))?;
        if spent + need.estimated_cost_usd > self.authorisation.spend_cap_usd + 1e-9 {
            return Err(GateError::CapExceeded {
                cap: self.authorisation.spend_cap_usd,
                spent,
                estimate: need.estimated_cost_usd,
            });
        }
        let host = provider_host(&self.authorisation.provider).ok_or_else(|| {
            GateError::NotAuthorised(format!(
                "provider {:?} has no known API host",
                self.authorisation.provider
            ))
        })?;
        Ok(Permit {
            provider: self.authorisation.provider.clone(),
            host,
            estimated_cost_usd: need.estimated_cost_usd,
        })
    }
}

fn plain_id(text: &str) -> Result<&str, Box<dyn Error>> {
    if !text.is_empty()
        && text
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "_-".contains(c))
    {
        Ok(text)
    } else {
        Err(format!("voice id {text:?} must be letters, digits, `_` or `-`").into())
    }
}

/// ElevenLabs text to speech. **Unverified against the live API.**
///
/// Fixed host `https://api.elevenlabs.io` (never overridable). Defaults: path `/v1/text-to-speech/{voice}` with
/// `output_format=pcm_24000` (raw 16-bit little-endian PCM), model `eleven_multilingual_v2`,
/// key in header `xi-api-key` from `ELEVENLABS_API_KEY`, and an assumed price of
/// $0.30 per 1,000 characters (a deliberately conservative placeholder, not a quote).
#[derive(Clone, Debug)]
pub struct ElevenLabs {
    /// Model id sent in the request body.
    pub model_id: String,
    /// `output_format` query value; must be a `pcm_<rate>` format.
    pub output_format: String,
    /// Assumed price per 1,000 characters, for the spend cap.
    pub cost_per_1k_chars_usd: f64,
}

impl Default for ElevenLabs {
    fn default() -> Self {
        Self {
            model_id: "eleven_multilingual_v2".into(),
            output_format: "pcm_24000".into(),
            cost_per_1k_chars_usd: 0.30,
        }
    }
}

impl SpeechProvider for ElevenLabs {
    fn name(&self) -> &str {
        "elevenlabs"
    }
    fn tier(&self) -> Tier {
        Tier::Cloud
    }
    fn model(&self) -> &str {
        &self.model_id
    }
    fn sample_rate(&self) -> u32 {
        self.output_format
            .strip_prefix("pcm_")
            .and_then(|r| r.parse().ok())
            .unwrap_or(24_000)
    }
    fn key_params(&self, voice: &str) -> Value {
        json!({"schema": "explainer-speech/1", "voice": voice, "format": self.output_format})
    }
    fn data_classes(&self) -> &[DataClass] {
        &[DataClass::NarrationText]
    }
    fn estimate_cost_usd(&self, text: &str) -> f64 {
        text.chars().count() as f64 / 1000.0 * self.cost_per_1k_chars_usd
    }
    fn build_request(&self, voice: &str, text: &str) -> Result<HttpRequest, Box<dyn Error>> {
        if !self.output_format.starts_with("pcm_") {
            return Err("ElevenLabs output_format must be a pcm_<rate> format".into());
        }
        let url = format!(
            "{}/v1/text-to-speech/{}?output_format={}",
            format_args!("https://{ELEVENLABS_HOST}"),
            plain_id(voice)?,
            plain_id(&self.output_format)?
        );
        let mut request =
            HttpRequest::post_json(&url, &json!({"text": text, "model_id": self.model_id}));
        request.secret = Some(SecretHeader {
            name: "xi-api-key".into(),
            prefix: String::new(),
            env_var: "ELEVENLABS_API_KEY".into(),
        });
        Ok(request)
    }
    fn decode(
        &self,
        _curl: &crate::explainer::http::Curl,
        response: Vec<u8>,
    ) -> Result<SpeechAudio, Box<dyn Error>> {
        Ok(SpeechAudio::Pcm16 {
            bytes: response,
            rate: self.sample_rate(),
        })
    }
}

/// fal.ai speech and music. **Unverified against the live API.**
///
/// Fixed host `https://fal.run` (never overridable); speech model path `fal-ai/elevenlabs/tts/multilingual-v2`,
/// music model path `fal-ai/stable-audio`, key in `Authorization: Key <FAL_KEY>`. The response
/// is expected to be JSON naming the audio file as `audio.url` or `audio_file.url`, which is
/// fetched with a second plain `GET` and converted with ffmpeg. Placeholder prices:
/// $0.10 per speech request and $0.20 per music request.
#[derive(Clone, Debug)]
pub struct Fal {
    /// Path (model id) of the speech endpoint.
    pub speech_model: String,
    /// Path (model id) of the music endpoint.
    pub music_model: String,
    /// Assumed price of one speech request.
    pub speech_cost_usd: f64,
    /// Assumed price of one music request.
    pub music_cost_usd: f64,
}

impl Default for Fal {
    fn default() -> Self {
        Self {
            speech_model: "fal-ai/elevenlabs/tts/multilingual-v2".into(),
            music_model: "fal-ai/stable-audio".into(),
            speech_cost_usd: 0.10,
            music_cost_usd: 0.20,
        }
    }
}

impl Fal {
    fn endpoint(&self, model: &str) -> Result<String, Box<dyn Error>> {
        if model.is_empty()
            || model.starts_with('/')
            || model.contains("..")
            || !model
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "_-/.".contains(c))
        {
            return Err(format!("fal model path {model:?} is not a plain path").into());
        }
        Ok(format!("https://{FAL_HOST}/{model}"))
    }

    fn with_key(request: &mut HttpRequest) {
        request.secret = Some(SecretHeader {
            name: "Authorization".into(),
            prefix: "Key ".into(),
            env_var: "FAL_KEY".into(),
        });
    }

    /// Build the music request for `prompt` and a length in seconds.
    ///
    /// The prompt is the only thing sent; its data class is
    /// [`DataClass::MusicPrompt`].
    ///
    /// # Errors
    ///
    /// Fails when the configured model path is not a plain path.
    pub fn build_music_request(
        &self,
        prompt: &str,
        seconds: u32,
    ) -> Result<HttpRequest, Box<dyn Error>> {
        let mut request = HttpRequest::post_json(
            &self.endpoint(&self.music_model)?,
            &json!({"prompt": prompt, "seconds_total": seconds}),
        );
        Self::with_key(&mut request);
        Ok(request)
    }

    /// Extract the audio file URL from a fal response.
    ///
    /// # Errors
    ///
    /// Fails when the response is not JSON or names no audio URL.
    pub fn audio_url(response: &[u8]) -> Result<String, Box<dyn Error>> {
        let value: Value = serde_json::from_slice(response)?;
        ["audio", "audio_file"]
            .iter()
            .find_map(|key| value[*key]["url"].as_str())
            .map(str::to_owned)
            .ok_or_else(|| "fal response names no audio url".into())
            .and_then(|url: String| {
                if fal_media_url(&url) {
                    Ok(url)
                } else {
                    Err("fal response names an audio url outside https fal hosts".into())
                }
            })
    }
}

/// Whether `url` is an https URL on a fal host (`fal.media`, `fal.run` or a subdomain).
///
/// The response chooses this URL, so without the check a bad or redirected response could aim
/// the follow-up fetch at a host on the container network. **The host list is unverified
/// against the live API.**
fn fal_media_url(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://") else {
        return false;
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    !host.is_empty()
        && host
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-')
        && ["fal.media", "fal.run"]
            .iter()
            .any(|d| host == *d || host.ends_with(&format!(".{d}")))
}

impl SpeechProvider for Fal {
    fn name(&self) -> &str {
        "fal"
    }
    fn tier(&self) -> Tier {
        Tier::Cloud
    }
    fn model(&self) -> &str {
        &self.speech_model
    }
    fn sample_rate(&self) -> u32 {
        24_000
    }
    fn key_params(&self, voice: &str) -> Value {
        json!({"schema": "explainer-speech/1", "voice": voice, "format": "wav-24000-mono"})
    }
    fn data_classes(&self) -> &[DataClass] {
        &[DataClass::NarrationText]
    }
    fn estimate_cost_usd(&self, _text: &str) -> f64 {
        self.speech_cost_usd
    }
    fn build_request(&self, voice: &str, text: &str) -> Result<HttpRequest, Box<dyn Error>> {
        let mut request = HttpRequest::post_json(
            &self.endpoint(&self.speech_model)?,
            &json!({"text": text, "voice": voice}),
        );
        Self::with_key(&mut request);
        Ok(request)
    }
    fn decode(
        &self,
        curl: &crate::explainer::http::Curl,
        response: Vec<u8>,
    ) -> Result<SpeechAudio, Box<dyn Error>> {
        let url = Self::audio_url(&response)?;
        let mut fetch = HttpRequest::get(&url);
        fetch.method = Method::Get;
        Ok(SpeechAudio::Encoded(curl.send(&fetch)?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::explainer::http::{Curl, fake};
    use crate::explainer::speech::synthesise;
    use crate::media::testutil::Scratch;

    type SynthResult = Result<(crate::explainer::wav::Pcm, f64), Box<dyn Error>>;

    const SECRET: &str = "sk-TEST-0123456789-secret";

    fn authorise(root: &Path, provider: &str, classes: &str, cap: f64) {
        fs::write(
            root.join(AUTHORISATION_FILE),
            format!(
                r#"{{"schema":"cloud-authorisation/1","provider":"{provider}","data_classes":{classes},
                "spend_cap_usd":{cap},"authorised_by":"operator","date":"2026-11-29"}}"#
            ),
        )
        .unwrap();
    }

    fn gate(root: &Path, provider: &str) -> Result<CloudGate, GateError> {
        CloudGate::open(root, provider, &root.join("generation-receipt.jsonl"))
    }

    fn need(classes: &[DataClass], cost: f64) -> CloudNeed<'_> {
        CloudNeed {
            classes,
            file_inputs: &[],
            estimated_cost_usd: cost,
        }
    }

    #[test]
    fn no_authorisation_file_blocks() {
        let s = Scratch::new("gate-none");
        let e = gate(&s.0, "fal").unwrap_err();
        assert!(
            e.is_blocked() && e.to_string().starts_with("BLOCKED"),
            "{e}"
        );
    }

    #[test]
    fn another_providers_authorisation_does_not_open_this_gate() {
        let s = Scratch::new("gate-other");
        authorise(&s.0, "elevenlabs", r#"["narration_text"]"#, 5.0);
        assert!(matches!(
            gate(&s.0, "fal"),
            Err(GateError::NotAuthorised(_))
        ));
        assert!(gate(&s.0, "elevenlabs").is_ok());
    }

    #[test]
    fn an_array_authorises_several_providers() {
        let s = Scratch::new("gate-array");
        let one = |p: &str| {
            format!(
                r#"{{"schema":"cloud-authorisation/1","provider":"{p}","data_classes":["music_prompt"],"spend_cap_usd":1,"authorised_by":"o","date":"d"}}"#
            )
        };
        fs::write(
            s.path(AUTHORISATION_FILE),
            format!("[{},{}]", one("fal"), one("elevenlabs")),
        )
        .unwrap();
        assert!(gate(&s.0, "fal").is_ok() && gate(&s.0, "elevenlabs").is_ok());
    }

    #[test]
    fn an_unknown_data_class_or_wrong_schema_fails_closed() {
        let s = Scratch::new("gate-bad");
        authorise(&s.0, "fal", r#"["narration_text","source_code"]"#, 5.0);
        assert!(matches!(gate(&s.0, "fal"), Err(GateError::Invalid(_))));
        fs::write(s.path(AUTHORISATION_FILE), r#"{"schema":"v0","provider":"fal","data_classes":[],"spend_cap_usd":1,"authorised_by":"o","date":"d"}"#).unwrap();
        assert!(matches!(gate(&s.0, "fal"), Err(GateError::Invalid(_))));
    }

    #[test]
    fn classes_not_listed_or_not_declared_are_refused() {
        let s = Scratch::new("gate-classes");
        authorise(&s.0, "fal", r#"["narration_text"]"#, 5.0);
        let g = gate(&s.0, "fal").unwrap();
        assert!(g.permit(&need(&[DataClass::NarrationText], 0.1)).is_ok());
        let e = g
            .permit(&need(
                &[DataClass::NarrationText, DataClass::VisualPrompt],
                0.1,
            ))
            .unwrap_err();
        assert!(matches!(e, GateError::DataClassRefused(m) if m.contains("visual_prompt")));
        assert!(matches!(
            g.permit(&need(&[], 0.1)),
            Err(GateError::DataClassRefused(_))
        ));
    }

    #[test]
    fn any_file_input_is_refused() {
        let s = Scratch::new("gate-files");
        authorise(&s.0, "fal", r#"["visual_prompt"]"#, 5.0);
        let g = gate(&s.0, "fal").unwrap();
        let files = [PathBuf::from("assets/screenshot.png")];
        let e = g
            .permit(&CloudNeed {
                classes: &[DataClass::VisualPrompt],
                file_inputs: &files,
                estimated_cost_usd: 0.1,
            })
            .unwrap_err();
        assert!(matches!(e, GateError::FileInputRefused(p) if p.contains("screenshot.png")));
    }

    #[test]
    fn the_cap_is_cumulative_across_runs() {
        use crate::explainer::generation::{CacheState, ReceiptLine, append_receipt};
        let s = Scratch::new("gate-cap");
        authorise(&s.0, "fal", r#"["narration_text"]"#, 1.0);
        let ledger = s.path("generation-receipt.jsonl");
        let classes = [DataClass::NarrationText];
        // Run one: a 0.6 request passes and is recorded.
        let g1 = gate(&s.0, "fal").unwrap();
        let permit = g1.permit(&need(&classes, 0.6)).unwrap();
        assert_eq!(permit.estimated_cost_usd(), 0.6);
        append_receipt(
            &ledger,
            &ReceiptLine {
                request_sha256: "00".repeat(32),
                provider: "fal".into(),
                model: "m".into(),
                tier: Tier::Cloud,
                cache: CacheState::Miss,
                cost_usd: 0.6,
                gpu_seconds: None,
                output_sha256: None,
                data_classes: classes.iter().map(ToString::to_string).collect(),
            },
        )
        .unwrap();
        // Run two: a fresh gate sees the spend, so a second 0.6 is over the 1.0 cap.
        let g2 = gate(&s.0, "fal").unwrap();
        let e = g2.permit(&need(&classes, 0.6)).unwrap_err();
        assert!(
            matches!(e, GateError::CapExceeded { spent, .. } if (spent - 0.6).abs() < 1e-9),
            "{e}"
        );
        assert!(
            g2.permit(&need(&classes, 0.4)).is_ok(),
            "exactly reaching the cap is allowed"
        );
    }

    #[test]
    fn a_damaged_ledger_refuses_rather_than_assuming_zero() {
        let s = Scratch::new("gate-ledger");
        authorise(&s.0, "fal", r#"["narration_text"]"#, 5.0);
        fs::write(s.path("generation-receipt.jsonl"), "garbage\n").unwrap();
        let g = gate(&s.0, "fal").unwrap();
        assert!(matches!(
            g.permit(&need(&[DataClass::NarrationText], 0.1)),
            Err(GateError::LedgerUnreadable(_))
        ));
    }

    /// Run `synthesise` for ElevenLabs against a fake curl and return (result, scratch).
    fn run_elevenlabs(env_key: Option<&str>) -> (SynthResult, Scratch) {
        let s = Scratch::new("cloud-el");
        authorise(&s.0, "elevenlabs", r#"["narration_text"]"#, 5.0);
        let pcm: Vec<u8> = (0..4800i32)
            .flat_map(|i| (((i % 100) - 50) as i16 * 100).to_le_bytes())
            .collect();
        fs::write(s.path("response"), &pcm).unwrap();
        let curl = Curl::new(fake::curl(&s.0));
        let g = gate(&s.0, "elevenlabs").unwrap();
        let key = env_key.map(str::to_owned);
        let lookup = move |name: &str| {
            (name == "ELEVENLABS_API_KEY")
                .then(|| key.clone())
                .flatten()
        };
        let result = synthesise(
            &ElevenLabs::default(),
            &curl,
            Some(&g),
            &lookup,
            "voiceid123",
            "Hello there.",
            &mut |_| Ok(()),
        );
        (result, s)
    }

    #[test]
    fn elevenlabs_request_is_built_and_the_key_never_reaches_argv_stdin_or_the_result() {
        let (result, s) = run_elevenlabs(Some(SECRET));
        let (pcm, cost) = result.unwrap();
        assert_eq!(pcm.rate, 24_000);
        assert_eq!(pcm.samples.len(), 4800);
        assert!(
            (cost - 0.0036).abs() < 1e-9,
            "12 characters at $0.30 per 1k, got {cost}"
        );
        let argv = fs::read_to_string(s.path("argv")).unwrap();
        assert!(argv.contains(
            "https://api.elevenlabs.io/v1/text-to-speech/voiceid123?output_format=pcm_24000"
        ));
        assert!(!argv.contains(SECRET), "key leaked into argv");
        assert!(
            argv.contains("-K\n-"),
            "the key must travel by stdin config: {argv}"
        );
        assert!(argv.starts_with("---\n-q\n"), "-q must come first: {argv}");
        // Header and body are the two lines of the config; nothing was written to disk.
        let stdin = fs::read_to_string(s.path("stdin")).unwrap();
        let mut lines = stdin.lines();
        assert_eq!(
            lines.next().unwrap(),
            format!("header = \"xi-api-key: {SECRET}\"")
        );
        let body = lines
            .next()
            .unwrap()
            .strip_prefix("data-binary = \"")
            .and_then(|b| b.strip_suffix('"'))
            .unwrap()
            .replace("\\\"", "\"");
        assert_eq!(
            serde_json::from_str::<Value>(&body).unwrap(),
            json!({"text": "Hello there.", "model_id": "eleven_multilingual_v2"})
        );
    }

    #[test]
    fn a_missing_key_is_blocked_and_nothing_is_sent() {
        for key in [None, Some(""), Some("   ")] {
            let (result, s) = run_elevenlabs(key);
            let e = result.unwrap_err();
            assert!(
                e.to_string().starts_with("BLOCKED")
                    || e.to_string().contains("ELEVENLABS_API_KEY"),
                "{e}"
            );
            assert!(!s.path("argv").exists(), "curl must not run without a key");
        }
    }

    #[test]
    fn a_cloud_provider_without_a_gate_is_refused() {
        let s = Scratch::new("cloud-nogate");
        let curl = Curl::new(fake::curl(&s.0));
        let e = synthesise(
            &ElevenLabs::default(),
            &curl,
            None,
            &|_| Some(SECRET.into()),
            "v",
            "Hi.",
            &mut |_| Ok(()),
        )
        .unwrap_err();
        assert!(e.to_string().contains("authorisation"), "{e}");
        assert!(!s.path("argv").exists());
    }

    #[test]
    fn a_hostile_voice_id_cannot_rewrite_the_url() {
        for voice in ["../x", "a/b", "v?x=1", "", "a b"] {
            assert!(
                ElevenLabs::default().build_request(voice, "t").is_err(),
                "{voice:?}"
            );
        }
    }

    #[test]
    fn fal_builds_speech_and_music_requests_with_the_key_in_a_header_file() {
        let fal = Fal::default();
        let speech = fal.build_request("Rachel", "Hello.").unwrap();
        assert_eq!(
            speech.url,
            "https://fal.run/fal-ai/elevenlabs/tts/multilingual-v2"
        );
        assert_eq!(speech.secret.as_ref().unwrap().env_var, "FAL_KEY");
        assert_eq!(speech.secret.as_ref().unwrap().prefix, "Key ");
        let music = fal.build_music_request("calm piano bed", 90).unwrap();
        assert_eq!(music.url, "https://fal.run/fal-ai/stable-audio");
        assert_eq!(
            serde_json::from_slice::<Value>(&music.body).unwrap(),
            json!({"prompt": "calm piano bed", "seconds_total": 90})
        );
        assert!(!String::from_utf8_lossy(&music.body).contains("FAL_KEY"));
        let hostile = Fal {
            speech_model: "../etc".into(),
            ..Fal::default()
        };
        assert!(hostile.build_request("v", "t").is_err());
    }

    #[test]
    fn fal_response_parsing_accepts_both_documented_shapes_and_rejects_others() {
        assert_eq!(
            Fal::audio_url(br#"{"audio":{"url":"https://v3.fal.media/a.mp3"}}"#).unwrap(),
            "https://v3.fal.media/a.mp3"
        );
        assert_eq!(
            Fal::audio_url(br#"{"audio_file":{"url":"https://fal.media/b.wav"}}"#).unwrap(),
            "https://fal.media/b.wav"
        );
        assert!(Fal::audio_url(br#"{"detail":"nope"}"#).is_err());
        for bad in [
            "http://v3.fal.media/a.mp3",
            "https://comfyui:8188/a.mp3",
            "https://fal.media.evil.example/a.mp3",
            "https://evilfal.media/a.mp3",
            "https://user@fal.media/a.mp3",
        ] {
            let body = format!(r#"{{"audio":{{"url":"{bad}"}}}}"#);
            assert!(Fal::audio_url(body.as_bytes()).is_err(), "{bad}");
        }
        assert!(Fal::audio_url(b"not json").is_err());
    }
}
