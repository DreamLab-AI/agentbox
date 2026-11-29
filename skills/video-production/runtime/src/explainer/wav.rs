//! Minimal mono PCM16 WAV reading and writing for synthesised speech.
//!
//! Speech arrives from the voice service as a complete WAV file, and sentences are joined in
//! Rust so that every sentence boundary is an exact sample index. Only 16-bit mono PCM is
//! accepted, which is what the Pocket service emits.
use std::error::Error;

/// Mono 16-bit PCM audio at a known sample rate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pcm {
    /// Samples per second.
    pub rate: u32,
    /// The samples.
    pub samples: Vec<i16>,
}

fn le16(b: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(b.get(at..at + 2)?.try_into().ok()?))
}

fn le32(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?))
}

impl Pcm {
    /// Parse a RIFF/WAVE file holding mono 16-bit PCM.
    ///
    /// A `data` chunk whose declared size runs past the end of the buffer (as a streamed
    /// WAV header does) is read to the end of the buffer.
    ///
    /// # Errors
    ///
    /// Fails when the bytes are not a mono PCM16 WAV file.
    ///
    /// ```
    /// use video_production_runtime::explainer::wav::Pcm;
    /// let pcm = Pcm { rate: 24_000, samples: vec![0, 100, -100] };
    /// assert_eq!(Pcm::parse(&pcm.to_wav())?, pcm);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn parse(bytes: &[u8]) -> Result<Self, Box<dyn Error>> {
        if bytes.get(0..4) != Some(b"RIFF") || bytes.get(8..12) != Some(b"WAVE") {
            return Err("audio is not a RIFF/WAVE file".into());
        }
        let mut at = 12;
        let mut format: Option<(u16, u16, u32, u16)> = None;
        while at + 8 <= bytes.len() {
            let id = &bytes[at..at + 4];
            let declared = le32(bytes, at + 4).ok_or("truncated WAV chunk")? as usize;
            let body = at + 8;
            if id == b"fmt " {
                let tag = le16(bytes, body).ok_or("truncated WAV fmt chunk")?;
                let channels = le16(bytes, body + 2).ok_or("truncated WAV fmt chunk")?;
                let rate = le32(bytes, body + 4).ok_or("truncated WAV fmt chunk")?;
                let bits = le16(bytes, body + 14).ok_or("truncated WAV fmt chunk")?;
                format = Some((tag, channels, rate, bits));
            } else if id == b"data" {
                let (tag, channels, rate, bits) = format.ok_or("WAV data before fmt chunk")?;
                if tag != 1 || channels != 1 || bits != 16 {
                    return Err(format!(
                        "expected mono PCM16 WAV, got format {tag}, {channels} channel(s), {bits} bits"
                    )
                    .into());
                }
                if rate == 0 {
                    return Err("WAV sample rate is zero".into());
                }
                let end = body.saturating_add(declared).min(bytes.len());
                let samples = bytes[body..end]
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .map(|pair| i16::from_le_bytes(*pair))
                    .collect();
                return Ok(Self { rate, samples });
            }
            at = body.saturating_add(declared).saturating_add(declared & 1);
        }
        Err("WAV file has no data chunk".into())
    }

    /// Serialise as a canonical 44-byte-header WAV file.
    #[must_use]
    pub fn to_wav(&self) -> Vec<u8> {
        let data_len = u32::try_from(self.samples.len() * 2).unwrap_or(u32::MAX);
        let mut out = Vec::with_capacity(44 + self.samples.len() * 2);
        out.extend_from_slice(b"RIFF");
        out.extend_from_slice(&data_len.saturating_add(36).to_le_bytes());
        out.extend_from_slice(b"WAVEfmt ");
        out.extend_from_slice(&16u32.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&self.rate.to_le_bytes());
        out.extend_from_slice(&(self.rate * 2).to_le_bytes());
        out.extend_from_slice(&2u16.to_le_bytes());
        out.extend_from_slice(&16u16.to_le_bytes());
        out.extend_from_slice(b"data");
        out.extend_from_slice(&data_len.to_le_bytes());
        for sample in &self.samples {
            out.extend_from_slice(&sample.to_le_bytes());
        }
        out
    }

    /// Length in seconds.
    #[must_use]
    pub fn seconds(&self) -> f64 {
        self.samples.len() as f64 / f64::from(self.rate)
    }

    /// Largest absolute sample value.
    #[must_use]
    pub fn peak(&self) -> u32 {
        self.samples
            .iter()
            .map(|s| u32::from(s.unsigned_abs()))
            .max()
            .unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_and_measures() {
        let pcm = Pcm {
            rate: 8000,
            samples: vec![1, -2, 300, -400],
        };
        let parsed = Pcm::parse(&pcm.to_wav()).unwrap();
        assert_eq!(parsed, pcm);
        assert_eq!(parsed.peak(), 400);
        assert!((parsed.seconds() - 0.0005).abs() < 1e-12);
    }

    #[test]
    fn a_streamed_header_with_an_oversized_data_chunk_is_read_to_the_end() {
        let mut bytes = Pcm {
            rate: 8000,
            samples: vec![5, 6, 7],
        }
        .to_wav();
        bytes[40..44].copy_from_slice(&u32::MAX.to_le_bytes());
        assert_eq!(Pcm::parse(&bytes).unwrap().samples, vec![5, 6, 7]);
    }

    #[test]
    fn stereo_and_non_wav_are_refused() {
        let mut bytes = Pcm {
            rate: 8000,
            samples: vec![1, 2],
        }
        .to_wav();
        bytes[22] = 2;
        assert!(
            Pcm::parse(&bytes)
                .unwrap_err()
                .to_string()
                .contains("mono PCM16")
        );
        assert!(Pcm::parse(b"not a wav file at all").is_err());
    }
}
