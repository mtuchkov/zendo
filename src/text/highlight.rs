//! Code highlighting for fenced code blocks and front matter.
//!
//! Every language is a plugin: a Sublime syntax definition. zendo ships the definitions of syntect
//! and turns on `sh`, `rust`, `java`, `python`, `go`, `yaml` and `json`. `[highlight] languages` in
//! `~/.zendo/config.toml` turns on others of them by name, and a `.sublime-syntax` file in
//! `~/.zendo/syntaxes/` adds a language that is on at once. A whole file in the note pane uses every
//! language that zendo knows. The colors come from the zendo theme.

use crate::core::ui::theme::Theme;
use ratatui::style::{Modifier, Style};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use syntect::parsing::{ParseState, ScopeStack, SyntaxDefinition, SyntaxReference, SyntaxSet};

pub const DEFAULT_LANGUAGES: [&str; 7] = ["sh", "rust", "java", "python", "go", "yaml", "json"];

/// `[highlight]` in the config.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Config {
    /// The languages that are on, by name or file extension. The default is DEFAULT_LANGUAGES.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub languages: Option<Vec<String>>,
}

struct Engine {
    set: SyntaxSet,
    /// The names of the syntaxes that are on.
    on: BTreeSet<String>,
    /// Plugin files that did not load, with the reason.
    problems: Vec<String>,
}

const TOML_SYNTAX: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/resources/toml.sublime-syntax"));

static ENGINE: OnceLock<Engine> = OnceLock::new();
type Cache = HashMap<(String, u64), Rows>;

/// The pieces of each line of a code block.
pub type Rows = Vec<Vec<(Kind, String)>>;
static CACHE: OnceLock<Mutex<Cache>> = OnceLock::new();

pub fn plugin_dir() -> PathBuf {
    crate::setup::config::config_dir().join("syntaxes")
}

fn build(cfg: Option<&Config>, plugins: &Path) -> Engine {
    let (set, plugin_names, mut problems) = syntax_set(plugins);
    let wanted: Vec<String> = cfg.and_then(|c| c.languages.clone()).unwrap_or_else(|| DEFAULT_LANGUAGES.iter().map(|s| s.to_string()).collect());
    let mut on: BTreeSet<String> = plugin_names.into_iter().collect();
    for w in wanted {
        match find(&set, &w) {
            Some(s) => {
                on.insert(s.name.clone());
            }
            None => problems.push(format!("[highlight] languages: no syntax for \"{w}\"")),
        }
    }
    Engine { set, on, problems }
}

/// Every syntax that zendo knows: those of syntect, TOML, and the plugins of the folder
/// `plugins`; with the names of the plugins, and the plugin files that did not load.
pub(crate) fn syntax_set(plugins: &Path) -> (SyntaxSet, Vec<String>, Vec<String>) {
    let mut builder = SyntaxSet::load_defaults_newlines().into_builder();
    let (defs, plugin_names, problems) = extra_defs(plugins);
    defs.into_iter().for_each(|def| builder.add(def));
    (builder.build(), plugin_names, problems)
}

/// The syntaxes that syntect does not ship: TOML, and the plugins of the folder `plugins`; with
/// the names of the plugins, and the plugin files that did not load.
pub(crate) fn extra_defs(plugins: &Path) -> (Vec<SyntaxDefinition>, Vec<String>, Vec<String>) {
    let load = |t: &str| SyntaxDefinition::load_from_str(t, true, None).map_err(|e| e.to_string());
    let mut defs: Vec<SyntaxDefinition> = load(TOML_SYNTAX).into_iter().collect();
    let (mut names, mut problems) = (Vec::new(), Vec::new());
    let files = std::fs::read_dir(plugins).into_iter().flatten().flatten().map(|e| e.path());
    for p in files.filter(|p| p.extension().is_some_and(|x| x == "sublime-syntax")) {
        match std::fs::read_to_string(&p).map_err(|e| e.to_string()).and_then(|t| load(&t)) {
            Ok(def) => {
                names.push(def.name.clone());
                defs.push(def);
            }
            Err(e) => problems.push(format!("{}: {e}", p.display())),
        }
    }
    (defs, names, problems)
}

/// The words that zendo reads as another word of a syntax: a name of a language, or a file
/// extension whose files read better in the colors of a near syntax. The find panel counts their
/// files as code too (FIND-50).
pub(crate) const ALIASES: [(&str, &str); 20] = [
    ("shell", "sh"), ("bash", "sh"), ("zsh", "sh"), ("console", "sh"), ("yml", "yaml"), ("py", "python"), ("rs", "rust"), ("golang", "go"),
    ("ts", "js"), ("tsx", "js"), ("jsx", "js"), ("mjs", "js"), ("cjs", "js"), ("typescript", "js"),
    ("ini", "properties"), ("cfg", "properties"), ("conf", "properties"), ("dockerfile", "sh"), ("containerfile", "sh"), ("env", "sh"),
];

fn find<'a>(set: &'a SyntaxSet, lang: &str) -> Option<&'a SyntaxReference> {
    let l = lang.trim().to_lowercase();
    let l = ALIASES.iter().find(|(a, _)| *a == l).map_or(l.as_str(), |(_, t)| t);
    set.find_syntax_by_token(l).or_else(|| set.syntaxes().iter().find(|s| s.name.to_lowercase() == l))
}

/// Set up the languages from the config and the plugin folder. Without a call, the defaults apply.
pub fn init(cfg: Option<&Config>) {
    let _ = ENGINE.set(build(cfg, &plugin_dir()));
}

fn engine() -> &'static Engine {
    ENGINE.get_or_init(|| build(None, &plugin_dir()))
}

/// What is wrong with the plugins and the language list, for `zendo doctor`.
pub fn problems(cfg: Option<&Config>) -> (Vec<String>, Vec<String>) {
    let e = build(cfg, &plugin_dir());
    (e.on.into_iter().collect(), e.problems)
}

/// The kind of a piece of code; the theme gives it a color.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    #[default]
    Plain,
    Comment,
    String,
    Constant,
    Keyword,
    Name,
}

impl Kind {
    pub fn style(self, base: Style, t: &Theme) -> Style {
        match self {
            Kind::Plain => base,
            Kind::Comment => base.fg(t.dim).add_modifier(Modifier::ITALIC),
            Kind::String => base.fg(t.add),
            Kind::Constant => base.fg(t.del),
            Kind::Keyword => base.fg(t.acc),
            Kind::Name => base.fg(t.acc2),
        }
    }
}

fn kind_of(stack: &ScopeStack) -> Kind {
    for s in stack.as_slice().iter().rev() {
        let name = s.build_string();
        let k = classify(&name);
        if k != Kind::Plain {
            return k;
        }
    }
    Kind::Plain
}

fn classify(scope: &str) -> Kind {
    let starts = |p: &str| scope == p || scope.starts_with(&format!("{p}."));
    if starts("comment") {
        Kind::Comment
    } else if starts("string") || starts("markup.raw") {
        Kind::String
    } else if starts("constant.numeric") || starts("constant.language") || starts("constant.character") || starts("constant.other") {
        Kind::Constant
    } else if starts("keyword") || starts("storage") {
        Kind::Keyword
    } else if starts("entity.name") || starts("support.function") || starts("support.type") || starts("support.class") || starts("entity.other.attribute-name") {
        Kind::Name
    } else {
        Kind::Plain
    }
}

/// The lines of a code block, cut into pieces of a kind. None when the language is off or unknown.
pub fn pieces(lang: &str, lines: &[String]) -> Option<Rows> {
    pieces_in(lang, lines, false)
}

/// The lines of a whole file in the note pane: every language that zendo knows is on. `lang` is the
/// extension of the file, or its name when it has none (`Makefile`).
pub fn file_pieces(lang: &str, lines: &[String]) -> Option<Rows> {
    pieces_in(lang, lines, true)
}

fn pieces_in(lang: &str, lines: &[String], every: bool) -> Option<Rows> {
    #[cfg(test)]
    crate::text::markdown::rendered();
    let e = engine();
    let syntax = find(&e.set, lang).filter(|s| every || e.on.contains(&s.name))?;
    let mut h = std::collections::hash_map::DefaultHasher::new();
    std::hash::Hash::hash(lines, &mut h);
    let key = (syntax.name.clone(), std::hash::Hasher::finish(&h));
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some(v) = cache.lock().ok().and_then(|c| c.get(&key).cloned()) {
        return Some(v);
    }
    let mut carry = Carry { state: ParseState::new(syntax), stack: ScopeStack::new() };
    let out = carry.run(lines)?;
    if let Ok(mut c) = cache.lock() {
        if c.len() > 200 {
            c.clear();
        }
        c.insert(key, out.clone());
    }
    Some(out)
}

/// The state of the highlight at a line of a code block: where the parse of its language is, and
/// the scopes. A part of a code block goes on from the state at its first line, and its lines get
/// the pieces that they get in the whole block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Carry {
    state: ParseState,
    stack: ScopeStack,
}

/// The state at the first line of a code block in `lang`; `every` for a whole file, where every
/// language is on. None when the language is off or unknown.
pub fn start(lang: &str, every: bool) -> Option<Carry> {
    let e = engine();
    let syntax = find(&e.set, lang).filter(|s| every || e.on.contains(&s.name))?;
    Some(Carry { state: ParseState::new(syntax), stack: ScopeStack::new() })
}

impl Carry {
    /// The lines from this state on, cut into pieces of a kind, and the state after them. None
    /// when the parse fails.
    pub fn pieces<S: AsRef<str>>(&self, lines: impl IntoIterator<Item = S>) -> Option<(Rows, Carry)> {
        let mut next = self.clone();
        let out = next.run(lines)?;
        Some((out, next))
    }

    fn run<S: AsRef<str>>(&mut self, lines: impl IntoIterator<Item = S>) -> Option<Rows> {
        let set = &engine().set;
        let line = |line: S| {
            PARSED.with(|n| n.set(n.get() + 1));
            self.line(line.as_ref(), set)
        };
        lines.into_iter().map(line).collect()
    }

    fn line(&mut self, line: &str, set: &SyntaxSet) -> Option<Vec<(Kind, String)>> {
        let text = format!("{line}\n");
        let ops = self.state.parse_line(&text, set).ok()?;
        let mut row: Vec<(Kind, String)> = Vec::new();
        let mut pos = 0;
        let push = |row: &mut Vec<(Kind, String)>, k: Kind, s: &str| {
            let s = s.trim_end_matches('\n');
            if s.is_empty() {
                return;
            }
            match row.last_mut() {
                Some((lk, ls)) if *lk == k => ls.push_str(s),
                _ => row.push((k, s.to_string())),
            }
        };
        for (at, op) in ops {
            if at > pos {
                push(&mut row, kind_of(&self.stack), &text[pos..at]);
                pos = at;
            }
            let _ = self.stack.apply(&op);
        }
        if pos < text.len() {
            push(&mut row, kind_of(&self.stack), &text[pos..]);
        }
        Some(row)
    }
}

thread_local! {
    /// The lines that the highlight parsed on this thread: a test counts the work of a render.
    static PARSED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The lines that the highlight parsed on this thread so far: a test sees that the loop of the UI
/// parses none (ASYNC-4).
pub fn parsed() -> usize {
    PARSED.with(std::cell::Cell::get)
}

#[cfg(test)]
#[path = "highlight_tests.rs"]
mod tests;
