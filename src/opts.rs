//! Command-line option parsing for ppl's builtin commands, backed by clap.

use std::collections::HashMap;

use clap::error::{ContextKind, ContextValue, ErrorKind};
use clap::parser::ValueSource;
use clap::{Arg, ArgAction, Command};

use crate::error::Error;

pub struct Switch {
    pub short: Option<char>,
    /// Whether the short option is listed in the usage summary. A later
    /// switch can take over the short option of an earlier one.
    pub show_short: bool,
    pub long: &'static str,
    pub arg: Option<&'static str>,
    pub description: &'static str,
    pub key: &'static str,
    /// The value stored for switches without an argument.
    pub flag: bool,
}

pub const fn flag(
    short: Option<char>,
    long: &'static str,
    key: &'static str,
    flag: bool,
    description: &'static str,
) -> Switch {
    Switch {
        short,
        show_short: true,
        long,
        arg: None,
        description,
        key,
        flag,
    }
}

pub const fn arg(
    short: Option<char>,
    long: &'static str,
    arg: &'static str,
    key: &'static str,
    description: &'static str,
) -> Switch {
    Switch {
        short,
        show_short: true,
        long,
        arg: Some(arg),
        description,
        key,
        flag: true,
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum OptValue {
    Flag(bool),
    Str(String),
}

#[derive(Debug, Default)]
pub struct Options(HashMap<&'static str, OptValue>);

impl Options {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn flag(&self, key: &str) -> Option<bool> {
        match self.0.get(key) {
            Some(OptValue::Flag(b)) => Some(*b),
            _ => None,
        }
    }

    pub fn is_set(&self, key: &str) -> bool {
        self.flag(key) == Some(true)
    }

    pub fn str(&self, key: &str) -> Option<&str> {
        match self.0.get(key) {
            Some(OptValue::Str(s)) => Some(s),
            _ => None,
        }
    }
}

pub struct Parser<'a> {
    pub banner: &'a str,
    pub switches: &'a [Switch],
}

pub enum Outcome {
    Parsed(Vec<String>, Options),
    /// `--help` was given: print this and exit successfully.
    Help(String),
}

const SUMMARY_WIDTH: usize = 32;
const SUMMARY_INDENT: &str = "    ";

impl Parser<'_> {
    pub fn help(&self) -> String {
        let mut out = format!("{}\n", self.banner);
        for s in self.switches {
            let mut left = match s.short.filter(|_| s.show_short) {
                Some(c) => format!("-{c}, "),
                None => "    ".to_string(),
            };
            left.push_str("--");
            left.push_str(s.long);
            if let Some(a) = s.arg {
                left.push(' ');
                left.push_str(a);
            }
            let line = if s.description.is_empty() {
                format!("{SUMMARY_INDENT}{left}")
            } else if left.len() <= SUMMARY_WIDTH {
                format!("{SUMMARY_INDENT}{left:<SUMMARY_WIDTH$} {}", s.description)
            } else {
                format!(
                    "{SUMMARY_INDENT}{left}\n{SUMMARY_INDENT}{:SUMMARY_WIDTH$} {}",
                    "", s.description
                )
            };
            out.push_str(&line);
            out.push('\n');
        }
        out
    }

    fn command(&self) -> Command {
        let mut command = Command::new("ppl")
            .no_binary_name(true)
            .disable_help_flag(true)
            .disable_version_flag(true)
            .infer_long_args(true)
            .arg(
                Arg::new("@help")
                    .short('h')
                    .long("help")
                    .action(ArgAction::SetTrue),
            )
            .arg(
                Arg::new("@rest")
                    .action(ArgAction::Append)
                    .num_args(0..)
                    .allow_hyphen_values(false),
            );
        for s in self.switches {
            let mut a = Arg::new(s.long).long(s.long);
            if let Some(c) = s.short.filter(|_| s.show_short) {
                a = a.short(c);
            }
            a = match s.arg {
                Some(name) => a.value_name(name).action(ArgAction::Set),
                None => a.action(ArgAction::SetTrue),
            };
            command = command.arg(a);
        }
        command
    }

    pub fn parse(&self, args: Vec<String>) -> Result<Outcome, Error> {
        let mut literal = false;
        let args = args.into_iter().map(|a| {
            if a == "--" {
                literal = true;
            }
            match a.strip_prefix("--").filter(|_| !literal) {
                Some(long) => match long.split_once('=') {
                    Some((n, v)) => format!("--{}={v}", n.replace('_', "-")),
                    None => format!("--{}", long.replace('_', "-")),
                },
                None => a,
            }
        });
        let matches = self.command().try_get_matches_from(args).map_err(convert)?;
        if matches.get_flag("@help") {
            return Ok(Outcome::Help(self.help()));
        }

        // Several switches may share a key, so the one given last wins.
        let mut given: Vec<(usize, &'static str, OptValue)> = Vec::new();
        for s in self.switches {
            let id = s.long;
            if matches.value_source(id) != Some(ValueSource::CommandLine) {
                continue;
            }
            let index = matches.index_of(id).unwrap_or(0);
            let value = match s.arg {
                Some(_) => OptValue::Str(matches.get_one::<String>(id).unwrap().clone()),
                None => OptValue::Flag(s.flag),
            };
            given.push((index, s.key, value));
        }
        given.sort_by_key(|(index, ..)| *index);
        let mut options = Options::default();
        for (_, key, value) in given {
            options.0.insert(key, value);
        }
        let rest = matches
            .get_many::<String>("@rest")
            .map(|v| v.cloned().collect())
            .unwrap_or_default();
        Ok(Outcome::Parsed(rest, options))
    }
}

fn convert(e: clap::Error) -> Error {
    let arg = match e.get(ContextKind::InvalidArg) {
        Some(ContextValue::String(s)) => s.split_whitespace().next().unwrap_or(s).to_string(),
        _ => String::new(),
    };
    match e.kind() {
        ErrorKind::UnknownArgument => Error::Usage(format!("invalid option: {arg}")),
        ErrorKind::InvalidValue if arg.is_empty() => Error::Other(e.to_string()),
        ErrorKind::InvalidValue => Error::Usage(format!("missing argument: {arg}")),
        ErrorKind::TooManyValues => Error::Other(format!("needless argument: {arg}")),
        _ => Error::Other(e.to_string().trim_end().to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SWITCHES: &[Switch] = &[
        flag(Some('d'), "delete", "delete", true, "delete email address"),
        flag(
            Some('p'),
            "preferred",
            "preferred",
            true,
            "mark address as preferred",
        ),
        flag(
            Some('P'),
            "not-preferred",
            "preferred",
            false,
            "mark address as not preferred",
        ),
        arg(
            None,
            "format",
            "<format>",
            "format",
            "specify a custom output format",
        ),
    ];

    fn parser() -> Parser<'static> {
        Parser {
            banner: "usage: ppl email <contact> [<email-address>]",
            switches: SWITCHES,
        }
    }

    fn parse(args: &[&str]) -> Result<Outcome, Error> {
        parser().parse(args.iter().map(|s| s.to_string()).collect())
    }

    #[test]
    fn summary() {
        assert_eq!(
            parser().help(),
            "usage: ppl email <contact> [<email-address>]\n\
             \x20   -d, --delete                     delete email address\n\
             \x20   -p, --preferred                  mark address as preferred\n\
             \x20   -P, --not-preferred              mark address as not preferred\n\
             \x20       --format <format>            specify a custom output format\n"
        );
    }

    #[test]
    fn permutes_and_abbreviates() {
        let Ok(Outcome::Parsed(rest, opts)) =
            parse(&["bob", "-dP", "x@y", "--form", "%a", "--", "-z"])
        else {
            panic!()
        };
        assert_eq!(rest, vec!["bob", "x@y", "-z"]);
        assert!(opts.is_set("delete"));
        assert_eq!(opts.flag("preferred"), Some(false));
        assert_eq!(opts.str("format"), Some("%a"));
    }

    #[test]
    fn help() {
        assert!(matches!(parse(&["-h"]), Ok(Outcome::Help(_))));
        assert!(matches!(parse(&["--he"]), Ok(Outcome::Help(_))));
    }

    #[test]
    fn errors() {
        let Err(Error::Usage(m)) = parse(&["--bogus"]) else {
            panic!()
        };
        assert_eq!(m, "invalid option: --bogus");
        assert_eq!(
            parse(&["--delete=x"]).err(),
            Some(Error::Other("needless argument: --delete".into()))
        );
        assert!(matches!(parse(&["--version"]), Err(Error::Usage(_))));
    }
}
