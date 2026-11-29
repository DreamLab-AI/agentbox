//! Encode profiles and the measured size budget.
//!
//! A megabyte here is 1 000 000 bytes (the stricter reading), shared by `explainer-compose`
//! and `render-gate` through `MB`. Delivery encodes are H.264 high, yuv420p, AAC and
//! `+faststart`; budgeted profiles search the CRF upward from 26 in steps of two to a ceiling
//! of 34 and fail, naming both figures, when the ceiling is still over budget.
use super::plan::Res;

/// Bytes in a megabyte for every budget in this crate.
pub const MB: f64 = 1_000_000.0;
/// Highest CRF the search will try.
pub const CRF_CEILING: u32 = 34;
/// First CRF of a budget search.
pub const CRF_START: u32 = 26;
/// CRF of the master.
pub const MASTER_CRF: u32 = 18;

/// A resolved encode profile.
#[derive(Clone, Debug, PartialEq)]
pub struct Profile {
    /// Profile name as recorded in receipts.
    pub name: String,
    /// Budget in megabytes per delivered minute.
    pub mb_per_min: Option<f64>,
    /// Budget in megabytes per file.
    pub max_file_mb: Option<f64>,
    /// First CRF tried.
    pub start_crf: u32,
    /// AAC bitrate in kilobits per second.
    pub audio_kbps: u32,
}

/// What the search settled on.
#[derive(Clone, Debug, PartialEq)]
pub struct Outcome {
    /// Final CRF.
    pub crf: u32,
    /// Measured bytes.
    pub bytes: u64,
    /// Measured megabytes per delivered minute.
    pub mb_per_min: f64,
}

impl Profile {
    /// Resolve a named profile. `custom` needs `budget`; other profiles refuse overrides.
    ///
    /// ```
    /// use video_production_runtime::explainer::encode::Profile;
    /// let p = Profile::named("repo-pack", None, None).unwrap();
    /// assert_eq!(p.mb_per_min, Some(2.0));
    /// assert!(Profile::named("custom", None, None).is_err());
    /// assert!(Profile::named("master", Some(1.0), None).is_err());
    /// ```
    pub fn named(name: &str, budget: Option<f64>, max_file: Option<f64>) -> Res<Profile> {
        let (mb, file, start, audio) = match name {
            "master" => (None, None, MASTER_CRF, 160),
            "repo-pack" => (Some(2.0), Some(25.0), CRF_START, 96),
            "repo-motion" => (Some(4.0), Some(25.0), CRF_START, 96),
            "web" => (Some(9.0), None, CRF_START, 128),
            "custom" => {
                let b = budget.ok_or("profile custom needs --budget-mb-per-min")?;
                if !(b.is_finite() && b > 0.0)
                    || max_file.is_some_and(|m| !(m.is_finite() && m > 0.0))
                {
                    return Err("budgets must be positive numbers".into());
                }
                (Some(b), max_file, CRF_START, 96)
            }
            other => {
                return Err(format!(
                    "unknown profile {other}; use master, repo-pack, repo-motion, web or custom"
                ));
            }
        };
        if name != "custom" && (budget.is_some() || max_file.is_some()) {
            return Err(format!(
                "--budget-mb-per-min and --max-file-mb apply only to profile custom, not {name}"
            ));
        }
        Ok(Profile {
            name: name.to_owned(),
            mb_per_min: mb,
            max_file_mb: file,
            start_crf: start,
            audio_kbps: audio,
        })
    }

    /// One line stating the budget, printed before encoding.
    pub fn describe(&self) -> String {
        match (self.mb_per_min, self.max_file_mb) {
            (None, None) => format!("profile {}: no budget, CRF {}", self.name, self.start_crf),
            (m, f) => format!(
                "profile {}: budget {} per minute, {} per file, CRF from {} to {CRF_CEILING}",
                self.name,
                m.map_or("none".into(), |m| format!("{m:.2} MB")),
                f.map_or("none".into(), |f| format!("{f:.2} MB")),
                self.start_crf
            ),
        }
    }

    /// Whether a measured size meets both budgets.
    pub fn within(&self, bytes: u64, seconds: f64) -> bool {
        let mpm = per_minute(bytes, seconds);
        self.mb_per_min.is_none_or(|b| mpm <= b)
            && self.max_file_mb.is_none_or(|f| bytes as f64 <= f * MB)
    }

    /// Run the CRF search: `encode(crf)` writes the file and returns its size in bytes.
    ///
    /// ```
    /// use video_production_runtime::explainer::encode::Profile;
    /// let p = Profile::named("repo-pack", None, None).unwrap();
    /// // 60 s video; every two CRF steps halve nothing, so the third try fits.
    /// let sizes = [4_000_000u64, 3_000_000, 1_900_000];
    /// let mut tried = vec![];
    /// let out = p.search(60.0, |crf| { tried.push(crf); Ok(sizes[tried.len() - 1]) }).unwrap();
    /// assert_eq!((out.crf, tried), (30, vec![26, 28, 30]));
    /// ```
    pub fn search(&self, seconds: f64, mut encode: impl FnMut(u32) -> Res<u64>) -> Res<Outcome> {
        let mut crf = self.start_crf;
        loop {
            let bytes = encode(crf)?;
            let mpm = per_minute(bytes, seconds);
            eprintln!(
                "measured at CRF {crf}: {:.2} MB, {mpm:.2} MB/min over {seconds:.1} s",
                bytes as f64 / MB
            );
            if self.within(bytes, seconds) {
                return Ok(Outcome {
                    crf,
                    bytes,
                    mb_per_min: mpm,
                });
            }
            if crf + 2 > CRF_CEILING {
                return Err(format!(
                    "profile {} is over budget at the CRF ceiling {CRF_CEILING}: measured {mpm:.2} MB/min ({:.2} MB) against {} per minute and {} per file",
                    self.name,
                    bytes as f64 / MB,
                    self.mb_per_min
                        .map_or("no limit".into(), |m| format!("{m:.2} MB")),
                    self.max_file_mb
                        .map_or("no limit".into(), |m| format!("{m:.2} MB")),
                ));
            }
            crf += 2;
        }
    }
}

/// Megabytes per minute for `bytes` over `seconds`.
pub fn per_minute(bytes: u64, seconds: f64) -> f64 {
    bytes as f64 / MB / (seconds.max(1e-9) / 60.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn master_has_no_budget_and_never_searches() {
        let p = Profile::named("master", None, None).unwrap();
        let out = p
            .search(10.0, |crf| Ok(u64::from(crf) * 1_000_000_000))
            .unwrap();
        assert_eq!(out.crf, 18);
    }

    #[test]
    fn over_budget_at_ceiling_names_both_figures() {
        let p = Profile::named("custom", Some(1.0), Some(5.0)).unwrap();
        let err = p.search(60.0, |_| Ok(3_000_000)).unwrap_err();
        assert!(
            err.contains("3.00 MB/min") && err.contains("1.00 MB"),
            "{err}"
        );
    }

    #[test]
    fn per_file_budget_applies_independently() {
        let p = Profile::named("repo-pack", None, None).unwrap();
        assert!(!p.within(26_000_000, 600.0));
        assert!(p.within(1_000_000, 60.0));
    }
}
