mod add;
mod age;
mod attribute;
mod bday;
mod bdays;
mod cat;
mod completion;
mod email;
mod init;
mod ls;
mod migrate;
mod mutt;
mod mv;
mod name;
mod nick;
mod org;
mod phone;
mod post;
mod rm;
mod role;
mod scrape;
mod shell;
mod show;
mod title;
mod url;
mod version;

use std::cell::OnceCell;
use std::io::{self, BufRead, IsTerminal, Read, Write};
use std::os::unix::process::CommandExt;
use std::process;

use chrono::{Local, NaiveDate};

use crate::config::Configuration;
use crate::config::Section;
use crate::dates;
use crate::entity::{AddressBook, Contact, EmailAddress, Name, PhoneNumber, PostalAddress};
use crate::error::{Error, Result};
use crate::format::{self, Colors};
use crate::vcard;
use clap::error::ErrorKind;
use clap::{Args, CommandFactory, FromArgMatches, Parser, Subcommand};

use crate::storage::{Git, Storage};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Parser)]
#[command(
    name = "ppl",
    version,
    subcommand_required = true,
    arg_required_else_help = true
)]
struct Cli {
    #[command(subcommand)]
    command: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Add a new contact
    Add(add::AddOptions),
    /// List or show contacts's ages
    Age(age::AgeOptions),
    /// List, show or change birthdays
    Bday(bday::BdayOptions),
    /// List upcoming birthdays
    Bdays(bdays::BdaysOptions),
    /// List, show or change categories
    Cat(cat::CatOptions),
    /// Output shell completion function
    Completion(completion::CompletionOptions),
    /// Show or change a contact's email address
    Email(email::EmailOptions),
    /// Execute 'git grep' in the address book directory
    #[command(disable_help_flag = true)]
    Grep(Passthrough),
    /// Create an empty address book
    Init(init::InitOptions),
    /// List all contacts
    Ls(ls::LsOptions),
    /// Upgrade every contact to vCard 4.0
    Migrate,
    /// Integration with mutt's query_command
    Mutt(mutt::MuttOptions),
    /// Rename a contact
    Mv(mv::MvOptions),
    /// List, show or change names
    Name(name::NameOptions),
    /// List, show or change nicknames
    Nick(nick::NickOptions),
    /// List, show or change organizations
    Org(org::OrgOptions),
    /// List, show or change phone numbers
    Phone(phone::PhoneOptions),
    /// List, show or change postal addresses
    Post(post::PostOptions),
    /// Execute 'git pull' in the address book directory
    #[command(disable_help_flag = true)]
    Pull(Passthrough),
    /// Execute 'git push' in the address book directory
    #[command(disable_help_flag = true)]
    Push(Passthrough),
    /// Execute 'git remote' in the address book directory
    #[command(disable_help_flag = true)]
    Remote(Passthrough),
    /// Delete a contact
    Rm(rm::RmOptions),
    /// List, show or change roles
    Role(role::RoleOptions),
    /// Scrape contact details from stdin
    Scrape(scrape::ScrapeOptions),
    /// Interactive mode
    Shell,
    /// Display the full details of a contact
    Show(show::ShowOptions),
    /// List, show or change job titles
    Title(title::TitleOptions),
    /// List, show or change URLs
    Url(url::UrlOptions),
    /// Display ppl version information
    Version,
    /// An alias from the `[alias]` section of the config file.
    #[command(external_subcommand)]
    Alias(Vec<String>),
}

/// Arguments handed through untouched to a git command.
#[derive(Args)]
struct Passthrough {
    #[arg(
        trailing_var_arg = true,
        allow_hyphen_values = true,
        value_name = "args"
    )]
    args: Vec<String>,
}

fn cli() -> clap::Command {
    let mut command = Cli::command().mut_subcommands(|s| s.infer_long_args(true));
    command.build();
    command
}

/// Combines a `--preferred`/`--not-preferred` pair into one optional value.
fn preferred(preferred: bool, not_preferred: bool) -> Option<bool> {
    match (preferred, not_preferred) {
        (true, _) => Some(true),
        (_, true) => Some(false),
        _ => None,
    }
}

/// What the command line resolved to.
enum Parsed {
    /// A builtin or git command, with the name it was parsed under.
    Command(String, Cmd),
    /// A `!`-prefixed alias, which runs its value as a shell command.
    Shell(String, Vec<String>),
}

/// Parses the arguments, expanding at most one config-file alias.
fn parse(mut args: Vec<String>, aliases: &Section) -> std::result::Result<Parsed, clap::Error> {
    let mut expanded = false;
    loop {
        let matches = cli().try_get_matches_from(std::iter::once("ppl".to_string()).chain(args))?;
        let name = matches.subcommand_name().unwrap_or_default().to_string();
        let mut words = match Cli::from_arg_matches(&matches)?.command {
            Cmd::Alias(words) => words,
            command => return Ok(Parsed::Command(name, command)),
        };
        let rest = words.split_off(1);
        match aliases.get(&name) {
            Some(target) if !expanded => {
                if let Some(command) = target.strip_prefix('!') {
                    return Ok(Parsed::Shell(command.to_string(), rest));
                }
                args = target
                    .split_whitespace()
                    .map(String::from)
                    .chain(rest)
                    .collect();
                expanded = true;
            }
            _ => {
                return Err(cli().error(
                    ErrorKind::InvalidSubcommand,
                    format!("unrecognized subcommand '{name}'"),
                ))
            }
        }
    }
}

fn line(s: &str) {
    println!("{s}");
}

fn error_line(s: &str) {
    eprintln!("{s}");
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
            let path = self.config.address_book_path();
            let storage = Storage::open(path)?;
            let _ = self.storage.set(storage);
        }
        Ok(self.storage.get().unwrap())
    }

    fn colors(&self, command: &str) -> Colors {
        self.config.command_colors(command)
    }

    /// Runs ppl with the given arguments and returns the exit status.
    pub fn run(&self, args: Vec<String>) -> i32 {
        let (name, command) = match parse(args, &self.config.aliases()) {
            Ok(Parsed::Command(name, command)) => (name, command),
            Ok(Parsed::Shell(command, args)) => {
                return self.report("", self.external(&command, &args))
            }
            Err(e) => {
                let _ = e.print();
                return e.exit_code();
            }
        };
        self.report(&name, self.execute(command))
    }

    fn report(&self, name: &str, result: Result<bool>) -> i32 {
        match result {
            Ok(true) => 0,
            Ok(false) => 1,
            Err(Error::Usage(message)) => {
                let mut cli = cli();
                let command = cli
                    .find_subcommand_mut(name)
                    .expect("usage errors come from commands");
                let e = command.error(ErrorKind::ValueValidation, message);
                let _ = e.print();
                e.exit_code()
            }
            Err(e) => {
                error_line(&e.to_string());
                1
            }
        }
    }

    fn execute(&self, command: Cmd) -> Result<bool> {
        match command {
            Cmd::Add(o) => self.add(&o),
            Cmd::Age(o) => self.age(&o),
            Cmd::Bday(o) => self.bday(&o),
            Cmd::Bdays(o) => self.bdays(&o),
            Cmd::Completion(o) => self.completion(&o),
            Cmd::Email(o) => self.email(&o),
            Cmd::Grep(p) => self.external("git grep", &p.args),
            Cmd::Init(o) => self.init(&o),
            Cmd::Ls(o) => self.ls(&o),
            Cmd::Migrate => self.migrate(),
            Cmd::Mutt(o) => self.mutt(&o),
            Cmd::Mv(o) => self.mv(&o),
            Cmd::Name(o) => self.name(&o),
            Cmd::Nick(o) => self.nick(&o),
            Cmd::Cat(o) => self.cat(&o),
            Cmd::Org(o) => self.org(&o),
            Cmd::Phone(o) => self.phone(&o),
            Cmd::Post(o) => self.post(&o),
            Cmd::Pull(p) => self.external("git pull", &p.args),
            Cmd::Push(p) => self.external("git push", &p.args),
            Cmd::Remote(p) => self.external("git remote", &p.args),
            Cmd::Rm(o) => self.rm(&o),
            Cmd::Role(o) => self.role(&o),
            Cmd::Scrape(o) => self.scrape(&o),
            Cmd::Shell => self.shell(),
            Cmd::Show(o) => self.show(&o),
            Cmd::Title(o) => self.title(&o),
            Cmd::Url(o) => self.url(&o),
            Cmd::Version => self.version(),
            Cmd::Alias(_) => unreachable!("aliases are expanded while parsing"),
        }
    }

    fn external(&self, command: &str, args: &[String]) -> Result<bool> {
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

    fn parse_args(args: &[&str]) -> std::result::Result<Parsed, clap::Error> {
        let mut aliases = Section::new();
        aliases.insert("l".to_string(), "ls".to_string());
        aliases.insert("e".to_string(), "email --format %a".to_string());
        aliases.insert("log".to_string(), "!git log".to_string());
        aliases.insert("loop".to_string(), "loop".to_string());
        parse(args.iter().map(|s| s.to_string()).collect(), &aliases)
    }

    fn name(args: &[&str]) -> String {
        match parse_args(args) {
            Ok(Parsed::Command(name, _)) => name,
            Ok(Parsed::Shell(command, args)) => format!("!{command} {}", args.join(" ")),
            Err(e) => format!("{:?}", e.kind()),
        }
    }

    #[test]
    fn verifies_the_command_tree() {
        cli().debug_assert();
    }

    #[test]
    fn routes_aliases() {
        assert_eq!(name(&["ls"]), "ls");
        assert_eq!(name(&["l"]), "ls");
        assert_eq!(name(&["log", "-1"]), "!git log -1");
        assert_eq!(name(&["loop"]), "InvalidSubcommand");
        assert_eq!(name(&["nope"]), "InvalidSubcommand");
        assert_eq!(name(&[]), "DisplayHelpOnMissingArgumentOrSubcommand");
        let Ok(Parsed::Command(_, Cmd::Email(o))) = parse_args(&["e", "bob"]) else {
            panic!()
        };
        assert_eq!(o.format.as_deref(), Some("%a"));
        assert_eq!(o.contact.as_deref(), Some("bob"));
    }

    #[test]
    fn permutes_and_abbreviates_options() {
        let Ok(Parsed::Command(_, Cmd::Email(o))) =
            parse_args(&["email", "bob", "-dP", "x@y", "--form", "%a"])
        else {
            panic!()
        };
        assert_eq!(o.contact.as_deref(), Some("bob"));
        assert_eq!(o.email_address.as_deref(), Some("x@y"));
        assert!(o.delete);
        assert_eq!(preferred(o.preferred, o.not_preferred), Some(false));
        assert_eq!(o.format.as_deref(), Some("%a"));
    }

    #[test]
    fn last_preference_wins() {
        let Ok(Parsed::Command(_, Cmd::Email(o))) = parse_args(&["email", "-P", "--preferred"])
        else {
            panic!()
        };
        assert_eq!(preferred(o.preferred, o.not_preferred), Some(true));
    }

    #[test]
    fn passes_git_arguments_through() {
        let Ok(Parsed::Command(_, Cmd::Remote(p))) = parse_args(&["remote", "-v", "--help"]) else {
            panic!()
        };
        assert_eq!(p.args, ["-v", "--help"]);
    }

    #[test]
    fn rejects_bad_options() {
        assert_eq!(name(&["ls", "--bogus"]), "UnknownArgument");
        assert_eq!(name(&["email", "--delete=x"]), "TooManyValues");
        assert_eq!(name(&["email", "--help"]), "DisplayHelp");
    }
}
