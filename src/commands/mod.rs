mod add;
mod age;
mod attribute;
mod bday;
mod completion;
mod email;
mod help;
mod init;
mod ls;
mod mutt;
mod mv;
mod name;
mod nick;
mod org;
mod phone;
mod post;
mod rm;
mod scrape;
mod shell;
mod show;
mod url;
mod version;

use std::cell::OnceCell;
use std::collections::HashMap;
use std::io::{self, BufRead, IsTerminal, Read, Write};
use std::os::unix::process::CommandExt;
use std::process;

use chrono::{Local, NaiveDate};

use crate::config::Configuration;
use crate::dates;
use crate::entity::{AddressBook, Contact, EmailAddress, Name, PhoneNumber, PostalAddress};
use crate::error::{Error, Result};
use crate::format::{self, Colors};
use crate::ini::Value;
use clap::{ArgMatches, Args};

use crate::opts::{self, preferred, Augment, Outcome};
use crate::storage::{Git, Storage};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub struct Command {
    pub name: &'static str,
    pub description: &'static str,
    pub kind: Kind,
}

pub enum Kind {
    Builtin {
        banner: &'static str,
        args: Augment,
    },
    /// Runs a shell command in the address book directory.
    External(&'static str),
}

const fn builtin(
    name: &'static str,
    description: &'static str,
    banner: &'static str,
    args: Augment,
) -> Command {
    Command {
        name,
        description,
        kind: Kind::Builtin { banner, args },
    }
}

const fn external(name: &'static str, command: &'static str, description: &'static str) -> Command {
    Command {
        name,
        description,
        kind: Kind::External(command),
    }
}

pub const COMMANDS: &[Command] = &[
    add::COMMAND,
    age::COMMAND,
    bday::COMMAND,
    completion::COMMAND,
    email::COMMAND,
    external(
        "grep",
        "git grep",
        "Execute 'git grep' in the address book directory",
    ),
    help::COMMAND,
    init::COMMAND,
    ls::COMMAND,
    mutt::COMMAND,
    mv::COMMAND,
    name::COMMAND,
    nick::COMMAND,
    org::COMMAND,
    phone::COMMAND,
    post::COMMAND,
    external(
        "pull",
        "git pull",
        "Execute 'git pull' in the address book directory",
    ),
    external(
        "push",
        "git push",
        "Execute 'git push' in the address book directory",
    ),
    external(
        "remote",
        "git remote",
        "Execute 'git remote' in the address book directory",
    ),
    rm::COMMAND,
    scrape::COMMAND,
    shell::COMMAND,
    show::COMMAND,
    url::COMMAND,
    version::COMMAND,
];

fn find_command(name: &str) -> Option<&'static Command> {
    COMMANDS.iter().find(|c| c.name == name)
}

/// What the first argument resolved to.
enum Route {
    Command(&'static Command),
    /// A `!`-prefixed alias, which runs its value as a shell command.
    Alias(String),
}

fn route(argument: Option<&str>, aliases: &HashMap<String, Value>) -> Result<Route> {
    if let Some(arg) = argument {
        if let Some(c) = find_command(arg) {
            return Ok(Route::Command(c));
        }
        if let Some(target) = aliases.get(arg) {
            let Value::Str(target) = target else {
                return Err(Error::Other(format!(
                    "undefined method 'match' for {}",
                    target.ruby_description()
                )));
            };
            if let Some(command) = target.strip_prefix('!') {
                return Ok(Route::Alias(command.to_string()));
            }
            if let Some(c) = find_command(target) {
                return Ok(Route::Command(c));
            }
        }
    }
    Ok(Route::Command(find_command("help").unwrap()))
}

/// Writes to stdout and stderr like Ruby's `puts`, minus carriage returns.
fn line(s: &str) {
    let s = s.replace('\r', "");
    let mut out = io::stdout().lock();
    let _ = out.write_all(s.as_bytes());
    if !s.ends_with('\n') {
        let _ = out.write_all(b"\n");
    }
}

fn error_line(s: &str) {
    let s = s.replace('\r', "");
    if s.ends_with('\n') {
        eprint!("{s}");
    } else {
        eprintln!("{s}");
    }
}

pub struct App {
    config: Configuration,
    storage: OnceCell<Storage>,
    today: NaiveDate,
}

fn usage(message: &str) -> Error {
    Error::Usage(message.to_string())
}

impl App {
    pub fn new(config: Configuration) -> App {
        App {
            config,
            storage: OnceCell::new(),
            today: Local::now().date_naive(),
        }
    }

    fn storage(&self) -> Result<&Storage> {
        if self.storage.get().is_none() {
            let path = self.config.address_book_path().map_err(Error::Other)?;
            let storage = Storage::open(path)?;
            let _ = self.storage.set(storage);
        }
        Ok(self.storage.get().unwrap())
    }

    fn colors(&self, command: &str) -> Colors {
        self.config.command_colors(command)
    }

    /// Runs ppl with the given arguments and returns the exit status.
    pub fn run(&self, mut args: Vec<String>) -> i32 {
        let first = if args.is_empty() {
            None
        } else {
            Some(args.remove(0))
        };
        let aliases = self.config.aliases();

        let routed = match route(first.as_deref(), &aliases) {
            Ok(r) => r,
            Err(e) => return self.report(Err(e), ""),
        };
        let (name, banner, augment) = match routed {
            Route::Alias(command) => return self.report(self.external(&command, args), ""),
            Route::Command(Command {
                kind: Kind::External(command),
                ..
            }) => return self.report(self.external(command, args), ""),
            Route::Command(Command {
                name,
                kind: Kind::Builtin { banner, args },
                ..
            }) => (*name, *banner, *args),
        };

        let help = opts::help(banner, augment);
        let result = opts::parse(banner, augment, args).and_then(|outcome| match outcome {
            Outcome::Help(text) => {
                line(&text);
                Ok(true)
            }
            Outcome::Parsed(args, matches) => self.execute(name, args, &matches),
        });
        self.report(result, &help)
    }

    fn report(&self, result: Result<bool>, help: &str) -> i32 {
        match result {
            Ok(true) => 0,
            Ok(false) => 1,
            Err(Error::Usage(message)) => {
                error_line(&message);
                error_line(help);
                1
            }
            Err(e) => {
                error_line(&e.to_string());
                1
            }
        }
    }

    fn execute(&self, name: &str, args: Vec<String>, m: &ArgMatches) -> Result<bool> {
        match name {
            "add" => self.add(&args),
            "age" => self.age(&args),
            "bday" => self.bday(&args),
            "completion" => self.completion(&args),
            "email" => self.email(&args, &opts::get(m)),
            "help" => self.help(),
            "init" => self.init(&args),
            "ls" => self.ls(&opts::get(m)),
            "mutt" => self.mutt(&args, &opts::get(m)),
            "mv" => self.mv(&args),
            "name" => self.name(&args, &opts::get(m)),
            "nick" => self.nick(&args, &opts::get(m)),
            "org" => self.org(&args, &opts::get(m)),
            "phone" => self.phone(&args, &opts::get(m)),
            "post" => self.post(&args, &opts::get(m)),
            "rm" => self.rm(&args),
            "scrape" => self.scrape(&opts::get(m)),
            "shell" => self.shell(),
            "show" => self.show(&args),
            "url" => self.url(&args, &opts::get(m)),
            "version" => self.version(),
            _ => unreachable!("unknown command {name}"),
        }
    }

    fn external(&self, command: &str, args: Vec<String>) -> Result<bool> {
        let mut command = command.to_string();
        if !args.is_empty() {
            command.push(' ');
            command.push_str(&args.join(" "));
        }
        std::env::set_current_dir(self.storage()?.path())?;
        let err = process::Command::new("/bin/sh")
            .arg("-c")
            .arg(&command)
            .exec();
        Err(err.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn routes_aliases() {
        let mut aliases = HashMap::new();
        aliases.insert("l".to_string(), Value::Str("ls".into()));
        aliases.insert("log".to_string(), Value::Str("!git log".into()));
        aliases.insert("bad".to_string(), Value::Str("nope".into()));
        aliases.insert("num".to_string(), Value::Integer("1".into()));
        let name = |a: Option<&str>| match route(a, &aliases) {
            Ok(Route::Command(c)) => c.name.to_string(),
            Ok(Route::Alias(cmd)) => format!("!{cmd}"),
            Err(e) => e.to_string(),
        };
        assert_eq!(name(Some("ls")), "ls");
        assert_eq!(name(Some("l")), "ls");
        assert_eq!(name(Some("log")), "!git log");
        assert_eq!(name(Some("bad")), "help");
        assert_eq!(name(None), "help");
        assert_eq!(
            name(Some("num")),
            "ppl: undefined method 'match' for an instance of Integer"
        );
    }
}
