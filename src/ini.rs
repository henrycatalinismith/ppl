//! Reads `~/.pplconfig` with rust-ini, typecasting values like the inifile gem.

use std::collections::HashMap;
use std::sync::LazyLock;

use regex::Regex;

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Bool(bool),
    Nil,
    Str(String),
    /// Values that inifile converts with Ruby's `Integer()` or `Float()`.
    Integer(String),
    Float(String),
}

impl Value {
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Value::Str(s) => Some(s),
            _ => None,
        }
    }

    /// How Ruby describes the value in a `NoMethodError` message.
    pub fn ruby_description(&self) -> String {
        match self {
            Value::Bool(b) => b.to_string(),
            Value::Nil => "nil".into(),
            Value::Str(_) => "an instance of String".into(),
            Value::Integer(_) => "an instance of Integer".into(),
            Value::Float(_) => "an instance of Float".into(),
        }
    }

    /// The class name used in Ruby's `TypeError` messages.
    pub fn ruby_class(&self) -> String {
        match self {
            Value::Bool(b) => b.to_string(),
            Value::Nil => "nil".into(),
            Value::Str(_) => "String".into(),
            Value::Integer(_) => "Integer".into(),
            Value::Float(_) => "Float".into(),
        }
    }
}

static INTEGER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^\s*[-+]?(?:0[bB][01]+(?:_[01]+)*|0[oO]?[0-7]+(?:_[0-7]+)*|0[xX][0-9a-fA-F]+(?:_[0-9a-fA-F]+)*|0[dD][0-9]+(?:_[0-9]+)*|[1-9][0-9]*(?:_[0-9]+)*|0)\s*$",
    )
    .unwrap()
});

static FLOAT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\s*[-+]?[0-9]+(?:_[0-9]+)*(?:\.[0-9]+(?:_[0-9]+)*)?(?:[eE][-+]?[0-9]+)?\s*$")
        .unwrap()
});

pub type Section = HashMap<String, Value>;

#[derive(Debug, Default)]
pub struct Ini {
    pub sections: HashMap<String, Section>,
}

/// Unwraps a double-quoted value, or drops a trailing `;`/`#` comment.
fn strip_value(raw: &str) -> String {
    let v = raw.trim();
    if let Some(rest) = v.strip_prefix('"') {
        if let Some(end) = rest.rfind('"') {
            return rest[..end].to_string();
        }
    }
    v.split([';', '#']).next().unwrap_or("").trim().to_string()
}

fn typecast(value: &str) -> Value {
    if value.eq_ignore_ascii_case("true") {
        Value::Bool(true)
    } else if value.eq_ignore_ascii_case("false") {
        Value::Bool(false)
    } else if value.trim().is_empty() {
        Value::Nil
    } else if INTEGER.is_match(value) {
        Value::Integer(value.to_string())
    } else if FLOAT.is_match(value) {
        Value::Float(value.to_string())
    } else {
        let mut out = String::new();
        let mut chars = value.chars().peekable();
        while let Some(c) = chars.next() {
            if c == '\\' {
                let replacement = match chars.peek() {
                    Some('0') => Some('\0'),
                    Some('n') => Some('\n'),
                    Some('r') => Some('\r'),
                    Some('t') => Some('\t'),
                    Some('\\') => Some('\\'),
                    _ => None,
                };
                if let Some(r) = replacement {
                    chars.next();
                    out.push(r);
                    continue;
                }
            }
            out.push(c);
        }
        Value::Str(out)
    }
}

impl Ini {
    pub fn parse(content: &str) -> Result<Ini, String> {
        let opt = ini::ParseOption {
            enabled_escape: false,
            enabled_quote: false,
            ..Default::default()
        };
        let parsed = ini::Ini::load_from_str_opt(content, opt).map_err(|e| e.to_string())?;
        let mut out = Ini::default();
        for (name, props) in parsed.iter() {
            let section = out
                .sections
                .entry(name.unwrap_or("global").to_string())
                .or_default();
            for (k, v) in props.iter() {
                section.insert(k.to_string(), typecast(&strip_value(v)));
            }
        }
        Ok(out)
    }

    pub fn get(&self, section: &str, key: &str) -> Option<&Value> {
        self.sections.get(section)?.get(key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_sections_and_values() {
        let ini = Ini::parse(
            "[address book]\npath = ~/contacts ; comment\n\n[color \"ls\"]\nid = blue\n\
             [color]\nls = true\n[alias]\nlog = !git log\nq = \"quoted\"\n",
        )
        .unwrap();
        assert_eq!(
            ini.get("address book", "path"),
            Some(&Value::Str("~/contacts".into()))
        );
        assert_eq!(
            ini.get("color \"ls\"", "id"),
            Some(&Value::Str("blue".into()))
        );
        assert_eq!(ini.get("color", "ls"), Some(&Value::Bool(true)));
        assert_eq!(
            ini.get("alias", "log"),
            Some(&Value::Str("!git log".into()))
        );
        assert_eq!(ini.get("alias", "q"), Some(&Value::Str("quoted".into())));
    }

    #[test]
    fn typecasts_numbers() {
        let ini = Ini::parse("a = 42\nb = 0x1f\nc = 1.5e3\nd = 08\ne = 1a\n").unwrap();
        assert_eq!(ini.get("global", "a"), Some(&Value::Integer("42".into())));
        assert_eq!(ini.get("global", "b"), Some(&Value::Integer("0x1f".into())));
        assert_eq!(ini.get("global", "c"), Some(&Value::Float("1.5e3".into())));
        assert_eq!(ini.get("global", "d"), Some(&Value::Float("08".into())));
        assert_eq!(ini.get("global", "e"), Some(&Value::Str("1a".into())));
    }

    #[test]
    fn rejects_garbage() {
        assert!(Ini::parse("nonsense\n").is_err());
    }
}
