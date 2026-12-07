//! Conservative editor for the Cargo configuration setup owns. It preserves
//! spelling, comments and unrelated values. Unsupported TOML is left for the
//! user to edit, so the zero-dependency bootstrap never guesses at an edit.

use std::collections::HashSet;
use std::ops::Range;

type Key = Vec<String>;

enum Value {
    Integer(i64),
    String(String),
    Other,
}

struct Entry {
    key: Key,
    span: Range<usize>,
    value: Value,
}

pub struct Config<'a> {
    text: &'a str,
    tables: Vec<(Key, usize)>,
    entries: Vec<Entry>,
    root_start: usize,
}

impl<'a> Config<'a> {
    pub fn parse(text: &'a str) -> Result<Self, String> {
        let mut config = Self {
            text,
            tables: Vec::new(),
            entries: Vec::new(),
            root_start: 0,
        };
        let mut tokens = Tokens { rest: text };
        tokens.layout()?;
        config.root_start = text.len() - tokens.rest.len();
        let mut table = Key::new();
        while !tokens.rest.is_empty() {
            let start = text.len() - tokens.rest.len();
            config.statement(&mut table, &mut tokens).map_err(|error| {
                let line = text[..start].bytes().filter(|&b| b == b'\n').count() + 1;
                format!("line {line}: {error}")
            })?;
            tokens.layout()?;
        }
        Ok(config)
    }

    fn statement(&mut self, table: &mut Key, tokens: &mut Tokens<'a>) -> Result<(), &'static str> {
        if tokens.take('[') {
            let key = tokens.key()?;
            tokens.require(']')?;
            tokens.end_line()?;
            if self.tables.iter().any(|(old, _)| old == &key)
                || self
                    .entries
                    .iter()
                    .any(|entry| key.starts_with(&entry.key) || entry.key.starts_with(&key))
            {
                return Err("duplicate or conflicting TOML table");
            }
            table.clone_from(&key);
            self.tables.push((key, self.text.len() - tokens.rest.len()));
        } else {
            let mut key = table.clone();
            key.extend(tokens.key()?);
            tokens.require('=')?;
            tokens.horizontal();
            let start = self.text.len() - tokens.rest.len();
            let value = tokens.value(0)?;
            let end = self.text.len() - tokens.rest.len();
            tokens.end_line()?;
            if self
                .entries
                .iter()
                .any(|entry| key.starts_with(&entry.key) || entry.key.starts_with(&key))
                || self.tables.iter().any(|(old, _)| {
                    old.starts_with(&key) || (old.len() > table.len() && key.starts_with(old))
                })
            {
                return Err("duplicate or conflicting TOML key");
            }
            self.entries.push(Entry {
                key,
                span: start..end,
                value,
            });
        }
        Ok(())
    }

    fn entry(&self, key: &[&str]) -> Option<&Entry> {
        self.entries
            .iter()
            .find(|entry| entry.key.iter().eq(key.iter().copied()))
    }

    pub fn jobs(&self) -> Result<Option<String>, String> {
        let Some(entry) = self.entry(&["build", "jobs"]) else {
            if self.entry(&["build"]).is_some() {
                return Err("edit the inline build configuration by hand".into());
            }
            return Ok(None);
        };
        match &entry.value {
            Value::Integer(jobs) => Ok(Some(jobs.to_string())),
            Value::String(value) if value == "default" => Ok(Some(value.clone())),
            _ => Err(format!(
                "build.jobs must be an integer or \"default\" (found {})",
                &self.text[entry.span.clone()],
            )),
        }
    }

    pub fn with_jobs_cap(&self, cap: u32) -> Result<Option<String>, String> {
        if self.jobs()?.is_some_and(|jobs| {
            jobs.parse::<u32>()
                .is_ok_and(|jobs| (1..=cap).contains(&jobs))
        }) {
            return Ok(None);
        }
        let replacement = if let Some(entry) = self.entry(&["build", "jobs"]) {
            let mut text = self.text.to_owned();
            text.replace_range(entry.span.clone(), &cap.to_string());
            text
        } else if let Some((_, at)) = self.tables.iter().find(|(key, _)| key == &["build"]) {
            self.insert(*at, &format!("jobs = {cap}"))
        } else {
            self.insert(self.root_start, &format!("build.jobs = {cap}"))
        };
        Config::parse(&replacement)?.jobs()?;
        Ok(Some(replacement))
    }

    pub fn with_mold(&self) -> Result<Option<String>, String> {
        if self
            .entries
            .iter()
            .any(|entry| entry.key.first().is_some_and(|key| key == "include"))
            || self.tables.iter().any(|(key, _)| key[0] == "include")
        {
            return Ok(None);
        }
        let text = self.insert(self.root_start, "include = [\"mold.toml\"]");
        Config::parse(&text)?;
        Ok(Some(text))
    }

    fn insert(&self, at: usize, setting: &str) -> String {
        let mut text = self.text.to_owned();
        let newline = if text.contains("\r\n") { "\r\n" } else { "\n" };
        let prefix = if at == 0 || text[..at].ends_with('\n') {
            ""
        } else {
            newline
        };
        text.insert_str(at, &format!("{prefix}{setting}{newline}"));
        text
    }
}

struct Tokens<'a> {
    rest: &'a str,
}

impl<'a> Tokens<'a> {
    fn horizontal(&mut self) {
        self.rest = self.rest.trim_start_matches([' ', '\t']);
    }

    fn take(&mut self, token: char) -> bool {
        if let Some(rest) = self.rest.strip_prefix(token) {
            self.rest = rest;
            true
        } else {
            false
        }
    }

    fn require(&mut self, token: char) -> Result<(), &'static str> {
        self.horizontal();
        self.take(token)
            .then_some(())
            .ok_or("unexpected TOML token")
    }

    fn newline(&mut self) -> bool {
        if let Some(rest) = self
            .rest
            .strip_prefix("\r\n")
            .or_else(|| self.rest.strip_prefix('\n'))
        {
            self.rest = rest;
            true
        } else {
            false
        }
    }

    fn comment(&mut self) -> Result<(), &'static str> {
        if self.take('#') {
            let comment = self.prefix(|c| c != '\r' && c != '\n');
            if comment.contains(control) {
                return Err("invalid character in TOML comment");
            }
        }
        Ok(())
    }

    fn layout(&mut self) -> Result<(), &'static str> {
        loop {
            self.horizontal();
            self.comment()?;
            if !self.newline() {
                return Ok(());
            }
        }
    }

    fn end_line(&mut self) -> Result<(), &'static str> {
        self.horizontal();
        self.comment()?;
        if self.newline() || self.rest.is_empty() {
            Ok(())
        } else {
            Err("expected a newline after TOML statement")
        }
    }

    fn prefix(&mut self, matches: impl Fn(char) -> bool) -> &'a str {
        let at = self.rest.find(|c| !matches(c)).unwrap_or(self.rest.len());
        let (prefix, tail) = self.rest.split_at(at);
        self.rest = tail;
        prefix
    }

    fn quoted(&mut self) -> Result<Option<String>, &'static str> {
        let Some(quote @ ('\'' | '"')) = self.rest.chars().next() else {
            return Ok(None);
        };
        self.take(quote);
        let mut value = String::new();
        while let Some(c) = self.rest.chars().next() {
            self.take(c);
            match c {
                c if c == quote => return Ok(Some(value)),
                '\n' | '\r' => return Err("multiline TOML strings require a manual edit"),
                '\\' if quote == '"' => {
                    let escape = self.rest.chars().next().ok_or("incomplete TOML escape")?;
                    self.take(escape);
                    value.push(match escape {
                        '"' | '\\' => escape,
                        'b' => '\u{8}',
                        't' => '\t',
                        'n' => '\n',
                        'f' => '\u{c}',
                        'r' => '\r',
                        _ => return Err("unsupported TOML escape"),
                    });
                }
                c if control(c) => return Err("invalid character in TOML string"),
                c => value.push(c),
            }
        }
        Err("unterminated TOML string")
    }

    fn key_part(&mut self) -> Result<String, &'static str> {
        self.horizontal();
        if let Some(key) = self.quoted()? {
            return Ok(key);
        }
        let bare = self.prefix(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
        if bare.is_empty() {
            return Err("expected a TOML key");
        }
        Ok(bare.to_owned())
    }

    fn key(&mut self) -> Result<Key, &'static str> {
        let mut key = Vec::new();
        loop {
            key.push(self.key_part()?);
            self.horizontal();
            if !self.take('.') {
                return Ok(key);
            }
        }
    }

    fn value(&mut self, depth: u8) -> Result<Value, &'static str> {
        if depth >= 16 {
            return Err("TOML value is nested too deeply");
        }
        self.horizontal();
        if let Some(string) = self.quoted()? {
            return Ok(Value::String(string));
        }
        if self.take('[') {
            self.layout()?;
            while !self.take(']') {
                self.value(depth + 1)?;
                self.layout()?;
                if self.take(']') {
                    break;
                }
                self.require(',')?;
                self.layout()?;
            }
            return Ok(Value::Other);
        }
        if self.take('{') {
            let mut keys = HashSet::new();
            self.horizontal();
            if !self.take('}') {
                loop {
                    if !keys.insert(self.key_part()?) {
                        return Err("duplicate TOML inline table key");
                    }
                    self.require('=')?;
                    let before = self.rest;
                    self.value(depth + 1)?;
                    if before[..before.len() - self.rest.len()].contains('\n') {
                        return Err("multiline TOML inline tables require a manual edit");
                    }
                    self.horizontal();
                    if self.take('}') {
                        break;
                    }
                    self.require(',')?;
                }
            }
            return Ok(Value::Other);
        }
        let token = self.prefix(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '_'));
        if matches!(token, "true" | "false") {
            return Ok(Value::Other);
        }
        integer(token)
            .map(Value::Integer)
            .ok_or("unsupported TOML value")
    }
}

fn control(c: char) -> bool {
    c.is_ascii_control() && c != '\t'
}

fn integer(token: &str) -> Option<i64> {
    let digits = token.trim_start_matches(['-', '+']);
    if digits.starts_with('0') && digits.len() > 1 {
        return None;
    }
    let valid = |b: u8| b.is_ascii_digit();
    let bytes = digits.as_bytes();
    if !bytes.iter().enumerate().all(|(i, &b)| {
        valid(b)
            || (b == b'_'
                && i > 0
                && valid(bytes[i - 1])
                && bytes.get(i + 1).is_some_and(|&next| valid(next)))
    }) {
        return None;
    }
    token.replace('_', "").parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::system::LOCAL_HEADER;

    fn cap(text: &str) -> String {
        Config::parse(text)
            .unwrap()
            .with_jobs_cap(4)
            .unwrap()
            .unwrap()
    }

    #[test]
    fn the_editor_caps_spaced_headers_and_multiline_array_values() {
        assert_eq!(cap("[ build ]\njobs = 8\n"), "[ build ]\njobs = 4\n");
        let multiline = "include = [\n[\"mold.toml\"],\n]\nbuild.jobs = 8\n";
        assert_eq!(cap(multiline), multiline.replace("jobs = 8", "jobs = 4"));
        // TOML does not permit the value itself to begin on the line after '='.
        let probe = "include =\n[\"mold.toml\"]\nbuild.jobs = 8\n";
        assert!(Config::parse(probe).is_err());
    }

    #[test]
    fn a_new_local_config_gets_both_settings() {
        let text = Config::parse(LOCAL_HEADER)
            .unwrap()
            .with_mold()
            .unwrap()
            .unwrap();
        let text = cap(&text);
        assert!(text.starts_with(LOCAL_HEADER), "{text}");
        assert!(crate::parse::includes_mold(&text));
        assert_eq!(
            Config::parse(&text).unwrap().jobs().unwrap().as_deref(),
            Some("4")
        );
    }

    #[test]
    fn edits_preserve_comments_unrelated_settings_and_tighter_caps() {
        let own = "# Settings\r\n[build]\r\nrustc-wrapper = \"w\"\r\n[env]\r\nA = \"1\"\r\n";
        assert_eq!(
            cap(own),
            own.replace("[build]\r\n", "[build]\r\njobs = 4\r\n")
        );
        let own = "include = [\"mine.toml\"]\nbuild . 'jobs' = 8 # jobs\n[target.x]\njobs = 9\n";
        assert_eq!(cap(own), own.replace("jobs' = 8", "jobs' = 4"));
        assert!(Config::parse(own).unwrap().with_mold().unwrap().is_none());
        let tight = Config::parse("build.jobs = 2").unwrap();
        assert!(tight.with_jobs_cap(4).unwrap().is_none());
        assert_eq!(cap("build.jobs = -2"), "build.jobs = 4");
        assert_eq!(cap("build.jobs = 'default'"), "build.jobs = 4");
    }

    #[test]
    fn malformed_or_unsupported_toml_is_refused() {
        for text in [
            "build.jobs = 4\n[ build ]\njobs = 8\n",
            "[build]\n[ build ]\n",
            "build.jobs = 08\n",
            "build.jobs = [1,, 2]\n",
            "build.jobs = 8\n[build.jobs]\n",
            "include = [{ path = \"mold.toml\", path = \"b\" }]\n",
            "include = \"\"\"multiline\"\"\"\n",
        ] {
            assert!(Config::parse(text).is_err(), "{text}");
        }
        for text in ["build.jobs = \"2\"", "build = { incremental = false }"] {
            assert!(
                Config::parse(text).unwrap().with_jobs_cap(4).is_err(),
                "{text}"
            );
        }
    }
}
