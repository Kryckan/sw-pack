//! Interface text in plain text files, one per language.
//!
//! The built-in languages live in `assets/lang/<code>.txt` and are compiled
//! into the program. A file with the same format placed in the settings
//! folder's `lang` folder is loaded at start: a new code adds a language, an
//! existing code replaces single lines of it. English is the fallback for any
//! line a language lacks.

use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt::Display;
use std::path::Path;

const BUILT_IN: &[(&str, &str)] = &[
    ("en", include_str!("../assets/lang/en.txt")),
    ("sv", include_str!("../assets/lang/sv.txt")),
    ("de", include_str!("../assets/lang/de.txt")),
];

pub struct Language {
    pub code: String,
    pub name: String,
    text: HashMap<String, String>,
}

struct State {
    langs: Vec<Language>,
    current: usize,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State { langs: built_in(), current: 0 });
}

pub fn parse(src: &str) -> HashMap<String, String> {
    src.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .filter_map(|l| l.split_once('='))
        .map(|(k, v)| (k.trim().to_string(), v.trim().replace("\\n", "\n")))
        .collect()
}

fn make(code: &str, text: HashMap<String, String>) -> Language {
    let name = text.get("language.name").cloned().unwrap_or_else(|| code.to_string());
    Language { code: code.to_string(), name, text }
}

fn built_in() -> Vec<Language> {
    BUILT_IN.iter().map(|(c, s)| make(c, parse(s))).collect()
}

/// Load extra language files from `dir` (if it exists) and pick `code`.
pub fn init(dir: Option<&Path>, code: Option<&str>) {
    STATE.with(|st| {
        let mut st = st.borrow_mut();
        if let Some(entries) = dir.and_then(|d| std::fs::read_dir(d).ok()) {
            for e in entries.flatten() {
                let p = e.path();
                if p.extension().and_then(|x| x.to_str()) != Some("txt") {
                    continue;
                }
                let (Some(code), Ok(src)) = (p.file_stem().and_then(|s| s.to_str()), std::fs::read_to_string(&p)) else { continue };
                let text = parse(&src);
                match st.langs.iter_mut().find(|l| l.code == code) {
                    Some(l) => {
                        l.text.extend(text);
                        if let Some(n) = l.text.get("language.name") {
                            l.name = n.clone();
                        }
                    }
                    None => st.langs.push(make(code, text)),
                }
            }
        }
        st.current = code.and_then(|c| st.langs.iter().position(|l| l.code == c)).unwrap_or(0);
    });
}

/// (code, name) of every language, English first.
pub fn languages() -> Vec<(String, String)> {
    STATE.with(|st| st.borrow().langs.iter().map(|l| (l.code.clone(), l.name.clone())).collect())
}

pub fn current() -> String {
    STATE.with(|st| {
        let st = st.borrow();
        st.langs[st.current].code.clone()
    })
}

pub fn set(code: &str) {
    STATE.with(|st| {
        let mut st = st.borrow_mut();
        if let Some(i) = st.langs.iter().position(|l| l.code == code) {
            st.current = i;
        }
    });
}

/// The text for `key`; English if the language lacks it, the key itself if English does too.
pub fn t(key: &str) -> String {
    STATE.with(|st| {
        let st = st.borrow();
        st.langs[st.current].text.get(key).or_else(|| st.langs[0].text.get(key)).cloned().unwrap_or_else(|| key.to_string())
    })
}

/// `t(key)` with each `{name}` replaced.
pub fn tf(key: &str, args: &[(&str, &dyn Display)]) -> String {
    fill(t(key), args)
}

/// Number-dependent text: `key.one` for 1, `key.other` otherwise; `{n}` is the number.
pub fn tn(key: &str, n: usize, args: &[(&str, &dyn Display)]) -> String {
    let k = format!("{key}.{}", if n == 1 { "one" } else { "other" });
    fill(t(&k), args).replace("{n}", &n.to_string())
}

fn fill(mut s: String, args: &[(&str, &dyn Display)]) -> String {
    for (name, v) in args {
        s = s.replace(&format!("{{{name}}}"), &v.to_string());
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn every_language_has_every_key_and_placeholder() {
        let langs = built_in();
        let en = &langs[0];
        let placeholders = |s: &str| -> BTreeSet<String> {
            let mut out = BTreeSet::new();
            let mut rest = s;
            while let Some(i) = rest.find('{') {
                let Some(j) = rest[i..].find('}') else { break };
                out.insert(rest[i..i + j + 1].to_string());
                rest = &rest[i + j + 1..];
            }
            out
        };
        for l in &langs[1..] {
            for (k, v) in &en.text {
                let other = l.text.get(k).unwrap_or_else(|| panic!("{}: missing {k}", l.code));
                assert_eq!(placeholders(v), placeholders(other), "{}: placeholders differ in {k}", l.code);
            }
            for k in l.text.keys() {
                assert!(en.text.contains_key(k), "{}: unknown key {k}", l.code);
            }
        }
    }

    #[test]
    fn every_key_the_window_uses_exists() {
        let en = &built_in()[0];
        let src = include_str!("gui.rs");
        let mut missing = Vec::new();
        for (call, plural) in [("t(\"", false), ("tf(\"", false), ("tn(\"", true)] {
            for (i, _) in src.match_indices(call) {
                let before = src[..i].chars().last().unwrap_or(' ');
                if before.is_alphanumeric() || before == '_' || before == '.' {
                    continue; // another function, such as format( or .id_salt(
                }
                let part = &src[i + call.len()..];
                let key = &part[..part.find('"').unwrap()];
                let ok = if plural {
                    en.text.contains_key(&format!("{key}.one")) && en.text.contains_key(&format!("{key}.other"))
                } else {
                    en.text.contains_key(key)
                };
                if !ok {
                    missing.push(key.to_string());
                }
            }
        }
        assert!(missing.is_empty(), "keys missing from en.txt: {missing:?}");
    }

    #[test]
    fn plural_and_fallback() {
        set("en");
        assert_eq!(tn("details.parts", 1, &[]), "1 part");
        assert_eq!(tn("details.parts", 3, &[]), "3 parts");
        assert_eq!(t("no.such.key"), "no.such.key");
        set("sv");
        assert_eq!(tn("details.parts", 2, &[]), "2 detaljer");
        set("en");
    }
}
