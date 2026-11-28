use std::collections::HashMap;
use std::env;
use std::path::{Path, PathBuf};

pub type Section = HashMap<String, String>;

#[derive(Debug, Default)]
pub struct Configuration {
    user: HashMap<String, Section>,
    path: Option<PathBuf>,
}

pub fn home() -> PathBuf {
    env::var_os("HOME").map(PathBuf::from).unwrap_or_default()
}

/// Ruby's `File.expand_path`: expands `~` and makes the path absolute.
pub fn expand_path(path: &str) -> PathBuf {
    let expanded = if path == "~" {
        home()
    } else if let Some(rest) = path.strip_prefix("~/") {
        home().join(rest)
    } else {
        PathBuf::from(path)
    };
    let absolute = if expanded.is_absolute() {
        expanded
    } else {
        env::current_dir().unwrap_or_default().join(expanded)
    };
    normalize(&absolute)
}

fn normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in path.components() {
        match c {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                out.pop();
            }
            c => out.push(c),
        }
    }
    out
}

/// Unwraps a double-quoted value, or drops a trailing `;`/`#` comment, then
/// expands backslash escapes. Empty values count as unset.
fn clean_value(raw: &str) -> Option<String> {
    let v = raw.trim();
    let v = match v
        .strip_prefix('"')
        .and_then(|r| r.rfind('"').map(|end| &r[..end]))
    {
        Some(quoted) => quoted,
        None => v.split([';', '#']).next().unwrap_or("").trim(),
    };
    if v.is_empty() {
        return None;
    }
    let mut out = String::new();
    let mut chars = v.chars().peekable();
    while let Some(c) = chars.next() {
        let escaped = match (c, chars.peek()) {
            ('\\', Some('0')) => '\0',
            ('\\', Some('n')) => '\n',
            ('\\', Some('r')) => '\r',
            ('\\', Some('t')) => '\t',
            ('\\', Some('\\')) => '\\',
            _ => {
                out.push(c);
                continue;
            }
        };
        chars.next();
        out.push(escaped);
    }
    Some(out)
}

fn parse(content: &str) -> Result<HashMap<String, Section>, String> {
    let opt = ini::ParseOption {
        enabled_escape: false,
        enabled_quote: false,
        ..Default::default()
    };
    let parsed = ini::Ini::load_from_str_opt(content, opt).map_err(|e| e.to_string())?;
    let mut out: HashMap<String, Section> = HashMap::new();
    for (name, props) in parsed.iter() {
        let section = out.entry(name.unwrap_or("global").to_string()).or_default();
        for (k, v) in props.iter() {
            if let Some(v) = clean_value(v) {
                section.insert(k.to_string(), v);
            }
        }
    }
    Ok(out)
}

impl Configuration {
    pub fn load() -> Result<Configuration, String> {
        let user_config = expand_path("~/.pplconfig");
        let xdg_base = env::var("XDG_CONFIG_HOME").unwrap_or_else(|_| "~/.config".into());
        let xdg_config = expand_path(&xdg_base).join("ppl").join("config");
        let path = [user_config, xdg_config].into_iter().find(|p| p.exists());
        let user = match &path {
            Some(p) => {
                let content = std::fs::read(p).map_err(|e| e.to_string())?;
                parse(&String::from_utf8_lossy(&content))?
            }
            None => HashMap::new(),
        };
        Ok(Configuration { user, path })
    }

    #[cfg(test)]
    pub fn from_str(content: &str) -> Configuration {
        Configuration {
            user: parse(content).unwrap(),
            path: None,
        }
    }

    fn get(&self, section: &str, key: &str) -> Option<&str> {
        self.user.get(section)?.get(key).map(String::as_str)
    }

    pub fn has_default_address_book(&self) -> bool {
        self.get("address book", "path").is_some()
    }

    /// Records `path` as the default address book, appending to the existing
    /// config file or creating `~/.pplconfig` if there isn't one.
    pub fn set_default_address_book(&self, path: &Path) -> std::io::Result<()> {
        use std::io::Write;
        let file = self
            .path
            .clone()
            .unwrap_or_else(|| expand_path("~/.pplconfig"));
        let existing = std::fs::read(&file).unwrap_or_default();
        let mut out = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&file)?;
        if !existing.is_empty() && !existing.ends_with(b"\n") {
            out.write_all(b"\n")?;
        }
        writeln!(out, "[address book]\npath = {}", path.display())
    }

    pub fn address_book_path(&self) -> PathBuf {
        match self.get("address book", "path") {
            Some(s) => expand_path(s),
            None => env::current_dir().unwrap_or_default(),
        }
    }

    pub fn aliases(&self) -> Section {
        self.user.get("alias").cloned().unwrap_or_default()
    }

    fn color_enabled(&self, command: &str) -> bool {
        self.get("color", command)
            .is_some_and(|v| v.eq_ignore_ascii_case("true"))
    }

    pub fn command_colors(&self, command: &str) -> HashMap<String, String> {
        if !self.color_enabled(command) {
            return HashMap::new();
        }
        self.user
            .get(&format!("color \"{command}\""))
            .cloned()
            .unwrap_or_default()
    }

    /// The `[pretty]` presets, or `None` when the section is missing.
    pub fn pretty(&self) -> Option<&Section> {
        self.user.get("pretty")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colors_require_opt_in() {
        let config = Configuration::from_str(
            "[color]\nls = TRUE\n[color \"ls\"]\nid = red\n[color \"age\"]\nid = blue\n",
        );
        assert_eq!(
            config.command_colors("ls").get("id").map(|s| s.as_str()),
            Some("red")
        );
        assert!(config.command_colors("age").is_empty());
    }

    #[test]
    fn parses_values() {
        let config = Configuration::from_str(
            "[address book]\npath = /contacts ; comment\n\
             [alias]\nlog = !git log\nq = \"quoted ; kept\"\nn = 1\nempty =\n\
             [pretty]\ntab = a\\tb\n",
        );
        assert_eq!(config.address_book_path(), PathBuf::from("/contacts"));
        let aliases = config.aliases();
        assert_eq!(aliases["log"], "!git log");
        assert_eq!(aliases["q"], "quoted ; kept");
        assert_eq!(aliases["n"], "1");
        assert!(!aliases.contains_key("empty"));
        assert_eq!(config.pretty().unwrap()["tab"], "a\tb");
    }

    #[test]
    fn rejects_garbage() {
        assert!(parse("nonsense\n").is_err());
    }
}
