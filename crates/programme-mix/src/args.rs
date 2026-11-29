//! A tiny `--flag value` parser for the bundled command lines.
//!
//! Every flag takes exactly one value (which may start with `-`, as `--bed-lufs -38` does) and
//! may appear once. Unknown flags, stray positionals and repeated flags are errors.
use std::{collections::BTreeMap, error::Error, ffi::OsString, str::FromStr};

/// Parsed flags.
#[derive(Clone, Debug, Default)]
pub(crate) struct Args {
    values: BTreeMap<String, String>,
}

/// Whether the arguments ask for help.
pub(crate) fn wants_help(raw: &[OsString]) -> bool {
    raw.iter().any(|a| a == "--help" || a == "-h")
}

impl Args {
    /// Parse `raw` against the accepted flag names.
    pub(crate) fn parse(raw: Vec<OsString>, flags: &[&str]) -> Result<Self, Box<dyn Error>> {
        let mut values: BTreeMap<String, String> = BTreeMap::new();
        let mut iter = raw.into_iter();
        while let Some(arg) = iter.next() {
            let arg = arg.into_string().map_err(|_| "arguments must be UTF-8")?;
            if !flags.contains(&arg.as_str()) {
                return Err(format!("unknown argument {arg:?}; see --help").into());
            }
            let value = iter
                .next()
                .ok_or_else(|| format!("{arg} needs a value"))?
                .into_string()
                .map_err(|_| "arguments must be UTF-8")?;
            if values.contains_key(&arg) {
                return Err(format!("{arg} given more than once").into());
            }
            values.insert(arg, value);
        }
        Ok(Self { values })
    }

    /// The value of a flag, if given.
    pub(crate) fn get(&self, name: &str) -> Option<&str> {
        self.values.get(name).map(String::as_str)
    }

    /// The value of a flag that must be present.
    pub(crate) fn require(&self, name: &str) -> Result<&str, Box<dyn Error>> {
        self.get(name)
            .ok_or_else(|| format!("{name} is required; see --help").into())
    }

    /// A flag parsed as a number.
    pub(crate) fn number<T: FromStr>(&self, name: &str) -> Result<Option<T>, Box<dyn Error>> {
        self.get(name)
            .map(|v| {
                v.parse::<T>()
                    .map_err(|_| format!("{name}: {v:?} is not a valid number").into())
            })
            .transpose()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn os(items: &[&str]) -> Vec<OsString> {
        items.iter().map(OsString::from).collect()
    }

    #[test]
    fn negative_values_are_values() {
        let a = Args::parse(os(&["--x", "-3"]), &["--x"]).unwrap();
        assert_eq!(a.number::<f64>("--x").unwrap(), Some(-3.0));
    }

    #[test]
    fn unknown_missing_and_repeated_are_errors() {
        let flags = ["--x"];
        assert!(Args::parse(os(&["--z", "1"]), &flags).is_err());
        assert!(Args::parse(os(&["--x"]), &flags).is_err());
        assert!(Args::parse(os(&["--x", "1", "--x", "2"]), &flags).is_err());
        assert!(Args::parse(os(&["stray"]), &flags).is_err());
        let a = Args::parse(os(&[]), &flags).unwrap();
        assert!(a.require("--x").is_err());
    }

    #[test]
    fn a_bad_number_names_the_flag() {
        let a = Args::parse(os(&["--x", "abc"]), &["--x"]).unwrap();
        assert!(
            a.number::<f64>("--x")
                .unwrap_err()
                .to_string()
                .contains("--x")
        );
    }

    #[test]
    fn help_is_recognised_anywhere() {
        assert!(wants_help(&os(&["--plan", "p", "-h"])));
        assert!(!wants_help(&os(&["--plan", "p"])));
    }
}
