use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Mutex;

use chrono::{Local, Months};
use cucumber::{gherkin::Step, given, then, when, writer::Stats, World};
use regex::Regex;
use tempfile::TempDir;

// Scenarios starting "I am in the same address book as before" reuse the
// previous scenario's directory, so directories outlive individual worlds.
static DIRECTORIES: Mutex<Vec<TempDir>> = Mutex::new(Vec::new());

#[derive(Debug, World)]
#[world(init = Self::new)]
struct PplWorld {
    home: TempDir,
    directory: Option<PathBuf>,
    success: bool,
    output: Vec<String>,
    contact_id: Option<String>,
    email_addresses: Vec<String>,
    nicknames: Vec<String>,
    organizations: Vec<String>,
    titles: Vec<String>,
    roles: Vec<String>,
    phone_numbers: Vec<String>,
    postal_addresses: Vec<String>,
    urls: Vec<String>,
}

impl PplWorld {
    fn new() -> Self {
        Self {
            home: TempDir::new().unwrap(),
            directory: DIRECTORIES
                .lock()
                .unwrap()
                .last()
                .map(|d| d.path().to_path_buf()),
            success: false,
            output: Vec::new(),
            contact_id: None,
            email_addresses: Vec::new(),
            nicknames: Vec::new(),
            organizations: Vec::new(),
            titles: Vec::new(),
            roles: Vec::new(),
            phone_numbers: Vec::new(),
            postal_addresses: Vec::new(),
            urls: Vec::new(),
        }
    }

    fn cwd(&self) -> &Path {
        self.directory.as_deref().expect("no working directory")
    }

    fn enter_empty_directory(&mut self) {
        let dir = TempDir::new().unwrap();
        self.directory = Some(dir.path().to_path_buf());
        DIRECTORIES.lock().unwrap().push(dir);
    }

    fn ppl_with_input(&mut self, command: &str, input: Option<&str>) -> String {
        let bin = env!("CARGO_BIN_EXE_ppl");
        let mut child = Command::new("sh")
            .arg("-c")
            .arg(format!("'{bin}' {command}"))
            .current_dir(self.cwd())
            .env("HOME", self.home.path())
            .env("XDG_CONFIG_HOME", self.home.path().join(".config"))
            .stdin(if input.is_some() {
                Stdio::piped()
            } else {
                Stdio::null()
            })
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        if let Some(input) = input {
            let mut stdin = child.stdin.take().unwrap();
            stdin.write_all(input.as_bytes()).unwrap();
            stdin.write_all(b"\n").unwrap();
        }
        let result = child.wait_with_output().unwrap();
        self.success = result.status.success();
        String::from_utf8(result.stdout).unwrap().trim().to_string()
    }

    fn ppl(&mut self, command: &str) -> String {
        self.ppl_with_input(command, None)
    }

    fn ppl_lines(&mut self, command: &str) -> Vec<String> {
        lines(&self.ppl(command))
    }
}

fn lines(s: &str) -> Vec<String> {
    s.lines().map(String::from).collect()
}

fn nth(list: &[String], n: usize) -> &str {
    list.get(n - 1)
        .unwrap_or_else(|| panic!("no line {n} in {list:?}"))
        .as_str()
}

fn assert_favourite(list: &[String], value: &str) {
    let expected = format!("*  {value}");
    assert!(list.contains(&expected), "{expected:?} not in {list:?}");
    for line in list.iter().filter(|l| l.contains('*')) {
        assert_eq!(line, &expected);
    }
}

fn assert_no_favourite(list: &[String]) {
    for line in list {
        assert!(!line.contains('*'), "unexpected favourite: {line:?}");
    }
}

#[given("I am in an empty directory")]
#[when("I am in an empty directory")]
#[then("I am in an empty directory")]
fn empty_directory(w: &mut PplWorld) {
    w.enter_empty_directory();
}

#[given("I am in an empty address book")]
#[when("I am in an empty address book")]
#[then("I am in an empty address book")]
fn empty_address_book(w: &mut PplWorld) {
    w.enter_empty_directory();
    w.ppl("init");
}

#[given("I am in an address book with a blank contact called bob")]
#[when("I am in an address book with a blank contact called bob")]
#[then("I am in an address book with a blank contact called bob")]
fn address_book_with_bob(w: &mut PplWorld) {
    w.enter_empty_directory();
    w.ppl("init");
    w.ppl("add bob Bob");
}

#[given("I am in the same address book as before")]
#[when("I am in the same address book as before")]
#[then("I am in the same address book as before")]
fn same_address_book(_w: &mut PplWorld) {}

#[given(regex = r#"^"([^"]+)" should be a ppl address book$"#)]
#[when(regex = r#"^"([^"]+)" should be a ppl address book$"#)]
#[then(regex = r#"^"([^"]+)" should be a ppl address book$"#)]
fn is_address_book(w: &mut PplWorld, directory: String) {
    assert!(w.cwd().join(directory).join(".git").is_dir());
}

#[given(regex = r#"^the default address book should be "([^"]+)"$"#)]
#[when(regex = r#"^the default address book should be "([^"]+)"$"#)]
#[then(regex = r#"^the default address book should be "([^"]+)"$"#)]
fn default_address_book(w: &mut PplWorld, path: String) {
    let config = std::fs::read_to_string(w.home.path().join(".pplconfig")).unwrap();
    let real: PathBuf = w.cwd().join(path).canonicalize().unwrap();
    let expected = format!("path = {}", real.display());
    assert!(config.contains(&expected), "{expected:?} not in {config:?}");
}

#[given(regex = r#"^I run "ppl ([^"]+)"$"#)]
#[when(regex = r#"^I run "ppl ([^"]+)"$"#)]
#[then(regex = r#"^I run "ppl ([^"]+)"$"#)]
fn run(w: &mut PplWorld, command: String) {
    w.ppl(&command);
}

#[given(regex = r#"^I run "ppl ([^"]+)" with this input:$"#)]
#[when(regex = r#"^I run "ppl ([^"]+)" with this input:$"#)]
#[then(regex = r#"^I run "ppl ([^"]+)" with this input:$"#)]
fn run_with_input(w: &mut PplWorld, step: &Step, command: String) {
    let input = step.docstring.as_deref().unwrap_or_default();
    let input = input.strip_prefix('\n').unwrap_or(input);
    let input = input.strip_suffix('\n').unwrap_or(input);
    let output = w.ppl_with_input(&command, Some(input));
    w.output = lines(&output);
}

#[given("it should succeed")]
#[when("it should succeed")]
#[then("it should succeed")]
fn should_succeed(w: &mut PplWorld) {
    assert!(w.success);
}

#[given("it should fail")]
#[when("it should fail")]
#[then("it should fail")]
fn should_fail(w: &mut PplWorld) {
    assert!(!w.success);
}

#[given(regex = r"^there should be (\d+) contacts?$")]
#[when(regex = r"^there should be (\d+) contacts?$")]
#[then(regex = r"^there should be (\d+) contacts?$")]
fn contact_count(w: &mut PplWorld, n: usize) {
    let list = w.ppl_lines("ls");
    assert_eq!(list.len(), n, "{list:?}");
    if let Some(first) = list.first() {
        w.contact_id = Some(first.split(':').next().unwrap().to_string());
    }
}

#[given(regex = r"^(bob) should have (\d+) email addresse?s?$")]
#[when(regex = r"^(bob) should have (\d+) email addresse?s?$")]
#[then(regex = r"^(bob) should have (\d+) email addresse?s?$")]
fn email_count(w: &mut PplWorld, name: String, n: usize) {
    w.email_addresses = w.ppl_lines(&format!("email {name}"));
    assert_eq!(w.email_addresses.len(), n);
}

#[given(regex = r"^(bob) should have (\d+) nicknames?$")]
#[when(regex = r"^(bob) should have (\d+) nicknames?$")]
#[then(regex = r"^(bob) should have (\d+) nicknames?$")]
fn nick_count(w: &mut PplWorld, name: String, n: usize) {
    w.nicknames = w.ppl_lines(&format!("nick {name}"));
    assert_eq!(w.nicknames.len(), n);
}

#[given(regex = r"^(bob) should have (\d+) organizations?$")]
#[when(regex = r"^(bob) should have (\d+) organizations?$")]
#[then(regex = r"^(bob) should have (\d+) organizations?$")]
fn org_count(w: &mut PplWorld, name: String, n: usize) {
    w.organizations = w.ppl_lines(&format!("org {name}"));
    assert_eq!(w.organizations.len(), n);
}

#[given(regex = r"^(bob) should have (\d+) job titles?$")]
#[when(regex = r"^(bob) should have (\d+) job titles?$")]
#[then(regex = r"^(bob) should have (\d+) job titles?$")]
fn title_count(w: &mut PplWorld, name: String, n: usize) {
    w.titles = w.ppl_lines(&format!("title {name}"));
    assert_eq!(w.titles.len(), n);
}

#[given(regex = r"^(bob) should have (\d+) roles?$")]
#[when(regex = r"^(bob) should have (\d+) roles?$")]
#[then(regex = r"^(bob) should have (\d+) roles?$")]
fn role_count(w: &mut PplWorld, name: String, n: usize) {
    w.roles = w.ppl_lines(&format!("role {name}"));
    assert_eq!(w.roles.len(), n);
}

#[given(regex = r"^(bob) should have (\d+) phone numbers?$")]
#[when(regex = r"^(bob) should have (\d+) phone numbers?$")]
#[then(regex = r"^(bob) should have (\d+) phone numbers?$")]
fn phone_count(w: &mut PplWorld, name: String, n: usize) {
    w.phone_numbers = w.ppl_lines(&format!("phone {name}"));
    assert_eq!(w.phone_numbers.len(), n);
}

#[given(regex = r"^(bob) should have (\d+) postal addresse?s?$")]
#[when(regex = r"^(bob) should have (\d+) postal addresse?s?$")]
#[then(regex = r"^(bob) should have (\d+) postal addresse?s?$")]
fn post_count(w: &mut PplWorld, name: String, n: usize) {
    w.postal_addresses = w.ppl_lines(&format!("post {name}"));
    assert_eq!(w.postal_addresses.len(), n);
}

#[given(regex = r"^(bob) should have (\d+) URLs?$")]
#[when(regex = r"^(bob) should have (\d+) URLs?$")]
#[then(regex = r"^(bob) should have (\d+) URLs?$")]
fn url_count(w: &mut PplWorld, name: String, n: usize) {
    w.urls = w.ppl_lines(&format!("url {name}"));
    assert_eq!(w.urls.len(), n);
}

#[given(regex = r#"^its ID should be "([^"]+)"$"#)]
#[when(regex = r#"^its ID should be "([^"]+)"$"#)]
#[then(regex = r#"^its ID should be "([^"]+)"$"#)]
fn its_id(w: &mut PplWorld, id: String) {
    assert_eq!(w.contact_id.as_deref(), Some(id.as_str()));
}

#[given(regex = r#"^its name should be "([^"]+)"$"#)]
#[when(regex = r#"^its name should be "([^"]+)"$"#)]
#[then(regex = r#"^its name should be "([^"]+)"$"#)]
fn its_name(w: &mut PplWorld, name: String) {
    let id = w.contact_id.clone().expect("no contact id");
    assert_eq!(w.ppl(&format!("name {id}")), name);
}

#[given(regex = r#"^the (\d+).. email address should be "([^"]+)"$"#)]
#[when(regex = r#"^the (\d+).. email address should be "([^"]+)"$"#)]
#[then(regex = r#"^the (\d+).. email address should be "([^"]+)"$"#)]
fn nth_email(w: &mut PplWorld, n: usize, address: String) {
    assert_eq!(nth(&w.email_addresses, n).trim(), address);
}

#[given(regex = r#"^running "ppl ([^"]+)" should output (\d+) lines?$"#)]
#[when(regex = r#"^running "ppl ([^"]+)" should output (\d+) lines?$"#)]
#[then(regex = r#"^running "ppl ([^"]+)" should output (\d+) lines?$"#)]
fn running_outputs_lines(w: &mut PplWorld, command: String, n: usize) {
    w.output = w.ppl_lines(&command);
    assert_eq!(w.output.len(), n, "{:?}", w.output);
}

#[given(regex = r#"^the (\d+).. line should be "([^"]+)"$"#)]
#[when(regex = r#"^the (\d+).. line should be "([^"]+)"$"#)]
#[then(regex = r#"^the (\d+).. line should be "([^"]+)"$"#)]
fn nth_line(w: &mut PplWorld, n: usize, line: String) {
    assert_eq!(nth(&w.output, n), line);
}

#[given(regex = r#"^the (\d+).. nickname should be "([^"]+)"$"#)]
#[when(regex = r#"^the (\d+).. nickname should be "([^"]+)"$"#)]
#[then(regex = r#"^the (\d+).. nickname should be "([^"]+)"$"#)]
fn nth_nickname(w: &mut PplWorld, n: usize, value: String) {
    assert_eq!(nth(&w.nicknames, n), value);
}

#[given(regex = r#"^the (\d+).. organization should be "([^"]+)"$"#)]
#[when(regex = r#"^the (\d+).. organization should be "([^"]+)"$"#)]
#[then(regex = r#"^the (\d+).. organization should be "([^"]+)"$"#)]
fn nth_org(w: &mut PplWorld, n: usize, value: String) {
    assert_eq!(nth(&w.organizations, n), value);
}

#[given(regex = r#"^the (\d+).. job title should be "([^"]+)"$"#)]
#[when(regex = r#"^the (\d+).. job title should be "([^"]+)"$"#)]
#[then(regex = r#"^the (\d+).. job title should be "([^"]+)"$"#)]
fn nth_title(w: &mut PplWorld, n: usize, value: String) {
    assert_eq!(nth(&w.titles, n), value);
}

#[given(regex = r#"^the (\d+).. role should be "([^"]+)"$"#)]
#[when(regex = r#"^the (\d+).. role should be "([^"]+)"$"#)]
#[then(regex = r#"^the (\d+).. role should be "([^"]+)"$"#)]
fn nth_role(w: &mut PplWorld, n: usize, value: String) {
    assert_eq!(nth(&w.roles, n), value);
}

#[given(regex = r#"^the (\d+).. phone number should be "([^"]+)"$"#)]
#[when(regex = r#"^the (\d+).. phone number should be "([^"]+)"$"#)]
#[then(regex = r#"^the (\d+).. phone number should be "([^"]+)"$"#)]
fn nth_phone(w: &mut PplWorld, n: usize, value: String) {
    assert_eq!(nth(&w.phone_numbers, n), value);
}

#[given(regex = r#"^the (\d+).. postal address should be "([^"]+)"$"#)]
#[when(regex = r#"^the (\d+).. postal address should be "([^"]+)"$"#)]
#[then(regex = r#"^the (\d+).. postal address should be "([^"]+)"$"#)]
fn nth_post(w: &mut PplWorld, n: usize, value: String) {
    assert_eq!(nth(&w.postal_addresses, n), value);
}

#[given(regex = r#"^the (\d+).. URL should be "([^"]+)"$"#)]
#[when(regex = r#"^the (\d+).. URL should be "([^"]+)"$"#)]
#[then(regex = r#"^the (\d+).. URL should be "([^"]+)"$"#)]
fn nth_url(w: &mut PplWorld, n: usize, value: String) {
    assert_eq!(nth(&w.urls, n), value);
}

#[given(regex = r#"^"([^"]+)" should be the favourite email address$"#)]
#[when(regex = r#"^"([^"]+)" should be the favourite email address$"#)]
#[then(regex = r#"^"([^"]+)" should be the favourite email address$"#)]
fn favourite_email(w: &mut PplWorld, value: String) {
    assert_favourite(&w.email_addresses, &value);
}

#[given(regex = r#"^"([^"]+)" should be the preferred phone number$"#)]
#[when(regex = r#"^"([^"]+)" should be the preferred phone number$"#)]
#[then(regex = r#"^"([^"]+)" should be the preferred phone number$"#)]
fn preferred_phone(w: &mut PplWorld, value: String) {
    assert_favourite(&w.phone_numbers, &value);
}

#[given(regex = r#"^"([^"]+)" should be the preferred postal address$"#)]
#[when(regex = r#"^"([^"]+)" should be the preferred postal address$"#)]
#[then(regex = r#"^"([^"]+)" should be the preferred postal address$"#)]
fn preferred_post(w: &mut PplWorld, value: String) {
    let expected = format!("*  {value}");
    for line in w.postal_addresses.iter().filter(|l| l.contains('*')) {
        assert!(line.contains(&expected), "{expected:?} not in {line:?}");
    }
}

#[given("there should be no favourite email address")]
#[when("there should be no favourite email address")]
#[then("there should be no favourite email address")]
fn no_favourite_email(w: &mut PplWorld) {
    assert_no_favourite(&w.email_addresses);
}

#[given("there should be no preferred phone number")]
#[when("there should be no preferred phone number")]
#[then("there should be no preferred phone number")]
fn no_preferred_phone(w: &mut PplWorld) {
    assert_no_favourite(&w.phone_numbers);
}

#[given(regex = r#"^(bob)'s birthday should be "([^"]+)"$"#)]
#[when(regex = r#"^(bob)'s birthday should be "([^"]+)"$"#)]
#[then(regex = r#"^(bob)'s birthday should be "([^"]+)"$"#)]
fn birthday_is(w: &mut PplWorld, id: String, birthday: String) {
    assert_eq!(w.ppl(&format!("bday {id}")), birthday);
}

#[given(regex = r"^(bob)'s birthday was (\d+) years ago today$")]
#[when(regex = r"^(bob)'s birthday was (\d+) years ago today$")]
#[then(regex = r"^(bob)'s birthday was (\d+) years ago today$")]
fn birthday_years_ago(w: &mut PplWorld, id: String, years: u32) {
    let date = Local::now()
        .date_naive()
        .checked_sub_months(Months::new(years * 12))
        .unwrap();
    w.ppl(&format!("bday {id} {}", date.format("%Y-%m-%d")));
}

#[given(regex = r"^(bob)'s (\d+)(?:st|nd|rd|th) birthday is in (\d+) days?$")]
#[when(regex = r"^(bob)'s (\d+)(?:st|nd|rd|th) birthday is in (\d+) days?$")]
#[then(regex = r"^(bob)'s (\d+)(?:st|nd|rd|th) birthday is in (\d+) days?$")]
fn birthday_in_days(w: &mut PplWorld, id: String, age: u32, days: u64) {
    let date = (Local::now().date_naive() + chrono::Days::new(days))
        .checked_sub_months(Months::new(age * 12))
        .unwrap();
    w.ppl(&format!("bday {id} {}", date.format("%Y-%m-%d")));
}

#[given(regex = r"^it should output (\d+) lines?$")]
#[when(regex = r"^it should output (\d+) lines?$")]
#[then(regex = r"^it should output (\d+) lines?$")]
fn output_lines(w: &mut PplWorld, n: usize) {
    assert_eq!(w.output.len(), n, "{:?}", w.output);
}

#[given(regex = r#"^(bob)'s vcard should include "([^"]+)"$"#)]
#[when(regex = r#"^(bob)'s vcard should include "([^"]+)"$"#)]
#[then(regex = r#"^(bob)'s vcard should include "([^"]+)"$"#)]
fn vcard_includes(w: &mut PplWorld, id: String, line: String) {
    let vcard = std::fs::read_to_string(w.cwd().join(format!("{id}.vcf"))).unwrap();
    assert!(
        vcard.lines().any(|l| l == line),
        "{line:?} not in {vcard:?}"
    );
}

#[given(regex = r"^(bob)'s vcard is:$")]
#[when(regex = r"^(bob)'s vcard is:$")]
#[then(regex = r"^(bob)'s vcard is:$")]
fn write_vcard(w: &mut PplWorld, step: &Step, id: String) {
    let vcard = step.docstring.as_deref().unwrap_or_default();
    let vcard = vcard.strip_prefix('\n').unwrap_or(vcard);
    std::fs::write(w.cwd().join(format!("{id}.vcf")), vcard).unwrap();
}

#[given(regex = r#"^(bob)'s name is "([^"]+)"$"#)]
#[when(regex = r#"^(bob)'s name is "([^"]+)"$"#)]
#[then(regex = r#"^(bob)'s name is "([^"]+)"$"#)]
fn set_name(w: &mut PplWorld, id: String, name: String) {
    w.ppl(&format!("name {id} \"{name}\""));
}

#[given(regex = r#"^(bob)'s email address is "([^"]+)"$"#)]
#[when(regex = r#"^(bob)'s email address is "([^"]+)"$"#)]
#[then(regex = r#"^(bob)'s email address is "([^"]+)"$"#)]
fn set_email(w: &mut PplWorld, id: String, email: String) {
    w.ppl(&format!("email {id} \"{email}\""));
}

#[given(regex = r#"^the (\d+).. line should match "([^"]+)"$"#)]
#[when(regex = r#"^the (\d+).. line should match "([^"]+)"$"#)]
#[then(regex = r#"^the (\d+).. line should match "([^"]+)"$"#)]
fn nth_line_matches(w: &mut PplWorld, n: usize, pattern: String) {
    let line = nth(&w.output, n);
    assert!(Regex::new(&pattern).unwrap().is_match(line), "{line:?}");
}

#[given(regex = r#"^running "ppl ([^"]+)" should output a line matching "([^"]+)"$"#)]
#[when(regex = r#"^running "ppl ([^"]+)" should output a line matching "([^"]+)"$"#)]
#[then(regex = r#"^running "ppl ([^"]+)" should output a line matching "([^"]+)"$"#)]
fn running_outputs_matching_line(w: &mut PplWorld, command: String, pattern: String) {
    let re = Regex::new(&pattern).unwrap();
    let output = w.ppl_lines(&command);
    assert!(output.iter().any(|l| re.is_match(l)), "{output:?}");
}

fn main() {
    let writer = futures::executor::block_on(
        PplWorld::cucumber()
            .max_concurrent_scenarios(1)
            .fail_on_skipped()
            .run("features"),
    );
    DIRECTORIES.lock().unwrap().clear();
    if writer.execution_has_failed() {
        std::process::exit(1);
    }
}
