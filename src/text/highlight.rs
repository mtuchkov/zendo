//! Code highlighting for fenced code blocks and front matter.
//!
//! Every language is a plugin: a Sublime syntax definition. zendo ships the definitions of syntect
//! and turns on `sh`, `rust`, `java`, `python`, `go`, `yaml` and `json`. `[highlight] languages` in
//! `~/.zendo/config.toml` turns on others of them by name, and a `.sublime-syntax` file in
//! `~/.zendo/syntaxes/` adds a language that is on at once. A whole file in the note pane uses every
//! language that zendo knows. The colors come from the zendo theme.

use crate::core::shared::theme::Theme;
#[cfg(test)]
use crate::text::markdown;
use ratatui::style::{Modifier, Style};
use serde::{Deserialize, Serialize};
use std::cell;
use std::collections::hash_map::DefaultHasher;
use std::collections::{BTreeSet, HashMap};
use std::hash::{Hash, Hasher};
use std::sync::Mutex;
use syntect::parsing::{ParseState, ScopeStack, SyntaxSet};

pub const DEFAULT_LANGUAGES: [&str; 7] = ["sh", "rust", "java", "python", "go", "yaml", "json"];

/// `[highlight]` in the config.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Config {
    /// The languages that are on, by name or file extension. The default is DEFAULT_LANGUAGES.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub languages: Option<Vec<String>>,
    /// The extensions whose syntax the user does not want: zendo does not ask about them again
    /// (SYNTAX-4).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub declined: Option<Vec<String>>,
}

pub use crate::text::syntaxes::generation;
use crate::text::syntaxes::{PROCESS, Syntaxes, find};

/// The pieces under the name of the syntax, the load of the syntaxes and the hash of the lines: a
/// parse of the old syntaxes that ends after a reload does not fill the key of the new ones.
pub(crate) type Cache = HashMap<(String, u64, u64), Rows>;

/// The pieces of each line of a code block.
pub type Rows = Vec<Vec<(Kind, String)>>;

impl Config {
    /// Add `exts` to `declined`, each once, in order (SYNTAX-4).
    pub fn decline(&mut self, exts: &[String]) {
        let mut all: BTreeSet<String> = self
            .declined
            .take()
            .unwrap_or_default()
            .into_iter()
            .collect();
        all.extend(
            exts.iter()
                .map(|e| e.trim_start_matches('.').to_lowercase()),
        );
        self.declined = Some(all.into_iter().collect());
    }
}

/// Whether a syntax of zendo covers the extension or the name `lang`, on or not (SYNTAX-1).
pub fn knows(lang: &str) -> bool {
    PROCESS.knows(lang)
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
    } else if starts("constant.numeric")
        || starts("constant.language")
        || starts("constant.character")
        || starts("constant.other")
    {
        Kind::Constant
    } else if starts("keyword") || starts("storage") {
        Kind::Keyword
    } else if starts("entity.name")
        || starts("support.function")
        || starts("support.type")
        || starts("support.class")
        || starts("entity.other.attribute-name")
    {
        Kind::Name
    } else {
        Kind::Plain
    }
}

/// The lines of a code block, cut into pieces of a kind. None when the language is off or unknown.
pub fn pieces(lang: &str, lines: &[String]) -> Option<Rows> {
    PROCESS.pieces(lang, lines, false)
}

/// The lines of a whole file in the note pane: every language that zendo knows is on. `lang` is the
/// extension of the file, or its name when it has none (`Makefile`).
pub fn file_pieces(lang: &str, lines: &[String]) -> Option<Rows> {
    PROCESS.pieces(lang, lines, true)
}

impl Syntaxes {
    /// Whether a syntax of these covers the extension or the name `lang`, on or not (SYNTAX-1).
    pub(crate) fn knows(&self, lang: &str) -> bool {
        find(&self.engine().set, lang).is_some()
    }

    /// The lines of a code block in `lang` cut into pieces with these syntaxes; `every` for a whole
    /// file, where every language is on. None when the language is off or unknown.
    pub(crate) fn pieces(&self, lang: &str, lines: &[String], every: bool) -> Option<Rows> {
        #[cfg(test)]
        markdown::rendered();
        let e = self.engine();
        let syntax = find(&e.set, lang).filter(|s| every || e.on.contains(&s.name))?;
        let mut h = DefaultHasher::new();
        Hash::hash(lines, &mut h);
        let key = (syntax.name.clone(), e.generation, Hasher::finish(&h));
        let cache = self.cache.get_or_init(|| Mutex::new(HashMap::new()));
        if let Some(v) = cache.lock().unwrap().get(&key).cloned() {
            return Some(v);
        }
        let mut carry = Carry {
            state: ParseState::new(syntax),
            stack: ScopeStack::new(),
            generation: e.generation,
        };
        let out = carry.run(self, lines)?;
        let mut c = cache.lock().unwrap();
        if c.len() > 200 {
            c.clear();
        }
        c.insert(key, out.clone());
        drop(c);
        Some(out)
    }

    /// `start_in` with these syntaxes.
    pub(crate) fn start(&self, lang: &str, every: bool) -> (u64, Option<Carry>) {
        let e = self.engine();
        let carry = find(&e.set, lang)
            .filter(|s| every || e.on.contains(&s.name))
            .map(|syntax| Carry {
                state: ParseState::new(syntax),
                stack: ScopeStack::new(),
                generation: e.generation,
            });
        (e.generation, carry)
    }
}

/// The state of the highlight at a line of a code block: where the parse of its language is, and
/// the scopes. A part of a code block goes on from the state at its first line, and its lines get
/// the pieces that they get in the whole block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Carry {
    state: ParseState,
    stack: ScopeStack,
    /// The load of the syntaxes that the state is of: after a reload, it does not go on (SYNTAX-5).
    generation: u64,
}

/// The state at the first line of a code block in `lang`; `every` for a whole file, where every
/// language is on. None when the language is off or unknown.
pub fn start(lang: &str, every: bool) -> Option<Carry> {
    start_in(lang, every).1
}

/// `start`, with the number of the load of the syntaxes that it saw: a cache keys the state, or the
/// language that is off, by the load that found it, never by a newer one (SYNTAX-5).
pub fn start_in(lang: &str, every: bool) -> (u64, Option<Carry>) {
    PROCESS.start(lang, every)
}

impl Carry {
    /// The number of the load of the syntaxes that the state is of.
    pub fn generation(&self) -> u64 {
        self.generation
    }

    /// The lines from this state on, cut into pieces of a kind, and the state after them. None
    /// when the parse fails.
    pub fn pieces<S: AsRef<str>>(
        &self,
        lines: impl IntoIterator<Item = S>,
    ) -> Option<(Rows, Carry)> {
        self.pieces_with(&PROCESS, lines)
    }

    /// `pieces` with the syntaxes `syntaxes`: None also when they are not the ones of the state.
    pub(crate) fn pieces_with<S: AsRef<str>>(
        &self,
        syntaxes: &Syntaxes,
        lines: impl IntoIterator<Item = S>,
    ) -> Option<(Rows, Carry)> {
        let mut next = self.clone();
        let out = next.run(syntaxes, lines)?;
        Some((out, next))
    }

    fn run<S: AsRef<str>>(
        &mut self,
        syntaxes: &Syntaxes,
        lines: impl IntoIterator<Item = S>,
    ) -> Option<Rows> {
        let e = syntaxes.engine();
        if e.generation != self.generation {
            return None;
        }
        let set = &e.set;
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
    static PARSED: cell::Cell<usize> = const { cell::Cell::new(0) };
}

/// The lines that the highlight parsed on this thread so far: a test sees that the loop of the UI
/// parses none (ASYNC-4).
pub fn parsed() -> usize {
    PARSED.with(cell::Cell::get)
}

#[cfg(test)]
#[path = "highlight_tests.rs"]
mod tests;
