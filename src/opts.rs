//! Command-line option parsing for ppl's builtin commands. Each command
//! declares its options as a `clap::Args` struct; this module adds the shared
//! `--help` and positional handling, renders the usage summary and maps clap's
//! errors onto ppl's messages.

use clap::error::{ContextKind, ContextValue, ErrorKind};
use clap::{Arg, ArgAction, ArgMatches, Command, FromArgMatches};

use crate::error::Error;

/// Adds a command's options to a clap command.
pub type Augment = fn(Command) -> Command;

/// For commands without options.
pub fn none(command: Command) -> Command {
    command
}

pub enum Outcome {
    Parsed(Vec<String>, ArgMatches),
    /// `--help` was given: print this and exit successfully.
    Help(String),
}

/// Combines a `--preferred`/`--not-preferred` pair into one optional value.
pub fn preferred(preferred: bool, not_preferred: bool) -> Option<bool> {
    match (preferred, not_preferred) {
        (true, _) => Some(true),
        (_, true) => Some(false),
        _ => None,
    }
}

pub fn get<T: FromArgMatches>(matches: &ArgMatches) -> T {
    T::from_arg_matches(matches).expect("options match their declaration")
}

const SUMMARY_WIDTH: usize = 32;
const SUMMARY_INDENT: &str = "    ";

fn command(augment: Augment) -> Command {
    augment(
        Command::new("ppl")
            .no_binary_name(true)
            .disable_help_flag(true)
            .disable_version_flag(true)
            .infer_long_args(true),
    )
    .arg(
        Arg::new("@help")
            .short('h')
            .long("help")
            .hide(true)
            .action(ArgAction::SetTrue),
    )
    .arg(Arg::new("@rest").action(ArgAction::Append).num_args(0..))
}

pub fn help(banner: &str, augment: Augment) -> String {
    let mut out = format!("{banner}\n");
    for a in command(augment).get_arguments() {
        let (Some(long), false) = (a.get_long(), a.is_hide_set()) else {
            continue;
        };
        let mut left = match a.get_short() {
            Some(c) => format!("-{c}, --{long}"),
            None => format!("    --{long}"),
        };
        let takes_value = matches!(a.get_action(), ArgAction::Set | ArgAction::Append);
        for name in a
            .get_value_names()
            .filter(|_| takes_value)
            .unwrap_or_default()
        {
            left.push(' ');
            left.push_str(name);
        }
        let description = a.get_help().map(|h| h.to_string()).unwrap_or_default();
        let line = if description.is_empty() {
            format!("{SUMMARY_INDENT}{left}")
        } else if left.len() <= SUMMARY_WIDTH {
            format!("{SUMMARY_INDENT}{left:<SUMMARY_WIDTH$} {description}")
        } else {
            format!(
                "{SUMMARY_INDENT}{left}\n{SUMMARY_INDENT}{:SUMMARY_WIDTH$} {description}",
                ""
            )
        };
        out.push_str(&line);
        out.push('\n');
    }
    out
}

pub fn parse(banner: &str, augment: Augment, args: Vec<String>) -> Result<Outcome, Error> {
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
    let matches = command(augment)
        .try_get_matches_from(args)
        .map_err(convert)?;
    if matches.get_flag("@help") {
        return Ok(Outcome::Help(help(banner, augment)));
    }
    let rest = matches
        .get_many::<String>("@rest")
        .map(|v| v.cloned().collect())
        .unwrap_or_default();
    Ok(Outcome::Parsed(rest, matches))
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

    #[derive(clap::Args)]
    struct Opts {
        /// delete email address
        #[arg(short, long)]
        delete: bool,
        /// mark address as preferred
        #[arg(short = 'p', long, overrides_with = "not_preferred")]
        preferred: bool,
        /// mark address as not preferred
        #[arg(short = 'P', long, overrides_with = "preferred")]
        not_preferred: bool,
        /// specify a custom output format
        #[arg(long, value_name = "<format>")]
        format: Option<String>,
    }

    const BANNER: &str = "usage: ppl email <contact> [<email-address>]";

    fn run(args: &[&str]) -> Result<Outcome, Error> {
        use clap::Args;
        parse(
            BANNER,
            Opts::augment_args,
            args.iter().map(|s| s.to_string()).collect(),
        )
    }

    #[test]
    fn summary() {
        use clap::Args;
        assert_eq!(
            help(BANNER, Opts::augment_args),
            "usage: ppl email <contact> [<email-address>]\n\
             \x20   -d, --delete                     delete email address\n\
             \x20   -p, --preferred                  mark address as preferred\n\
             \x20   -P, --not-preferred              mark address as not preferred\n\
             \x20       --format <format>            specify a custom output format\n"
        );
    }

    #[test]
    fn permutes_and_abbreviates() {
        let Ok(Outcome::Parsed(rest, m)) = run(&["bob", "-dP", "x@y", "--form", "%a", "--", "-z"])
        else {
            panic!()
        };
        let opts: Opts = get(&m);
        assert_eq!(rest, vec!["bob", "x@y", "-z"]);
        assert!(opts.delete);
        assert_eq!(preferred(opts.preferred, opts.not_preferred), Some(false));
        assert_eq!(opts.format.as_deref(), Some("%a"));
    }

    #[test]
    fn last_preference_wins() {
        let Ok(Outcome::Parsed(_, m)) = run(&["-P", "--preferred"]) else {
            panic!()
        };
        let opts: Opts = get(&m);
        assert_eq!(preferred(opts.preferred, opts.not_preferred), Some(true));
    }

    #[test]
    fn help_flag() {
        assert!(matches!(run(&["-h"]), Ok(Outcome::Help(_))));
        assert!(matches!(run(&["--he"]), Ok(Outcome::Help(_))));
    }

    #[test]
    fn errors() {
        let Err(Error::Usage(m)) = run(&["--bogus"]) else {
            panic!()
        };
        assert_eq!(m, "invalid option: --bogus");
        assert_eq!(
            run(&["--delete=x"]).err(),
            Some(Error::Other("needless argument: --delete".into()))
        );
        assert!(matches!(run(&["--version"]), Err(Error::Usage(_))));
    }
}
