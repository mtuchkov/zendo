//! Links in a line of text: markdown links, note links, web addresses, and paths with a line
//! reference (docs/zendo/panes/links.md: LINK-5, LINK-6). The parser only reads the text: it gives
//! the candidates at a column, best first, and the app keeps the first one whose file exists
//! (LINK-3, ADR 0031).
use regex::{Captures, Regex};
use std::iter;
use std::sync::LazyLock;

/// What a link opens.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    /// A web address.
    Url(String),
    /// The name of a note link `[[name]]` (NOTE-11).
    Note(String),
    /// A path as the text has it, with the line and the column of its reference.
    Path {
        path: String,
        line: Option<u32>,
        col: Option<u32>,
    },
    /// A heading by its slug, `#slug`: of the document of the text where the path is empty
    /// (JUMP-3).
    Heading { path: String, slug: String },
}

/// A candidate link: its span in chars, end exclusive, and its target.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    pub start: usize,
    pub end: usize,
    pub target: Target,
    /// The text says that it is a link (markdown or note link): a missing target is an error to
    /// show (LINK-11), not a word that is no link.
    pub explicit: bool,
}

/// A line reference after a path (LINK-6).
const REF: &str = r":\d+(?::\d+|-\d+)?|#L\d+(?:C\d+|-L\d+)?|\(\d+(?:,\s*\d+)?\)";

fn re(s: &str) -> Regex {
    Regex::new(s).expect("a valid pattern")
}

static MARKDOWN: LazyLock<Regex> =
    LazyLock::new(|| re(r"\[[^\]\[]*\]\(([^)\s]+(?:\([^)\s]*\))?)\)"));
static NOTE: LazyLock<Regex> = LazyLock::new(|| re(r"\[\[([^\]]+)\]\]"));
static AUTO: LazyLock<Regex> = LazyLock::new(|| re(r"<([^<>\s]+)>"));
static URL: LazyLock<Regex> = LazyLock::new(|| re(r#"https?://[^\s<>"'`]+"#));
static PYTHON: LazyLock<Regex> = LazyLock::new(|| re(r#""([^"]+)", line (\d+)"#));
static PATH: LazyLock<Regex> = LazyLock::new(|| re(&format!(r"([\w.\-+@~/]+)({REF})?")));
static TARGET: LazyLock<Regex> = LazyLock::new(|| re(&format!(r"^(.+?)({REF})?$")));
static DIGITS: LazyLock<Regex> = LazyLock::new(|| re(r"\d+"));
static NAME: LazyLock<Regex> =
    LazyLock::new(|| re(r"\[(?:`?([A-Za-z_][\w:]*(?:\(\))?!?)`?|[^\]\[]*)\](?:\(([^)\s]*)\))?"));

/// The candidate links that cover the char `col` of `text`, best first.
pub fn links_at(text: &str, col: usize) -> Vec<Found> {
    let spans = Spans { text, col };
    let mut out = Vec::new();
    out.extend(spans.of(&MARKDOWN, |c| target(&c[1]), true));
    out.extend(spans.of(&NOTE, |c| Some(Target::Note(c[1].trim().to_string())), true));
    // `<String>` or `<br>` is no autolink: only a target with a `/`, a `.` or a `:` counts, and it
    // must exist, as a path in the text (LINK-3).
    out.extend(spans.of(
        &AUTO,
        |c| {
            c[1].contains(['/', '.', ':'])
                .then(|| target(&c[1]))
                .flatten()
        },
        false,
    ));
    out.extend(urls(&spans));
    out.extend(spans.of(
        &PYTHON,
        |c| Some(path(&c[1], c[2].parse().ok(), None)),
        false,
    ));
    out.extend(paths(&spans));
    out
}

/// A text and the char column that a link must cover.
struct Spans<'a> {
    text: &'a str,
    col: usize,
}

impl Spans<'_> {
    /// The char span of the bytes `a..b`, when it covers the column.
    fn covers(&self, a: usize, b: usize) -> Option<(usize, usize)> {
        let start = self.text[..a].chars().count();
        let end = start + self.text[a..b].chars().count();
        (start..end).contains(&self.col).then_some((start, end))
    }

    /// The matches of `re` that cover the column, with the target that `make` reads.
    fn of(
        &self,
        re: &Regex,
        make: impl Fn(&Captures) -> Option<Target>,
        explicit: bool,
    ) -> Vec<Found> {
        re.captures_iter(self.text)
            .filter_map(|c| {
                let m = c.get(0)?;
                let (start, end) = self.covers(m.start(), m.end())?;
                Some(Found {
                    start,
                    end,
                    target: make(&c)?,
                    explicit,
                })
            })
            .collect()
    }
}

/// Web addresses without the marks of the sentence at their end.
fn urls(spans: &Spans) -> Vec<Found> {
    URL.find_iter(spans.text)
        .filter_map(|m| {
            let url = trim_url(m.as_str());
            let (start, end) = spans.covers(m.start(), m.start() + url.len())?;
            Some(Found {
                start,
                end,
                target: Target::Url(url.to_string()),
                explicit: false,
            })
        })
        .collect()
}

/// A web address without a mark of the sentence or a bracket that it does not open.
fn trim_url(url: &str) -> &str {
    let mut u = url;
    loop {
        let open = |o| u.matches(o).count();
        let cut = match u.chars().last() {
            Some('.' | ',' | ';' | ':' | '!' | '?') => true,
            Some(')') => open('(') < open(')'),
            Some(']') => open('[') < open(']'),
            _ => false,
        };
        if !cut {
            return u;
        }
        u = &u[..u.len() - 1];
    }
}

/// Paths: the whole word and its forms without the marks at its end, longest first. A word is a
/// path only with a `/`, a `.` or a line reference, so that plain words cost no look at the disk.
fn paths(spans: &Spans) -> Vec<Found> {
    let in_url = |a: usize| {
        URL.find_iter(spans.text)
            .any(|u| (u.start()..u.end()).contains(&a))
    };
    PATH.captures_iter(spans.text)
        .filter(|c| !in_url(c.get(0).map_or(0, |m| m.start())))
        .filter_map(|c| {
            let (m, word) = (c.get(0)?, c.get(1)?);
            let (start, end) = spans.covers(m.start(), m.end())?;
            let (line, col) = c.get(2).map_or((None, None), |r| line_ref(r.as_str()));
            let path_like = c.get(2).is_some() || word.as_str().contains(['/', '.']);
            path_like.then(|| {
                forms(word.as_str()).map(move |p| Found {
                    start,
                    end,
                    target: path(p, line, col),
                    explicit: false,
                })
            })
        })
        .flatten()
        .collect()
}

/// The word, then the word without each mark of the sentence at its end.
fn forms(word: &str) -> impl Iterator<Item = &str> {
    iter::successors(Some(word), |w| {
        let t = w.strip_suffix(['.', ',', ';', ':', '!', '?'])?;
        (!t.is_empty()).then_some(t)
    })
}

/// The target of a markdown link: a web address, a path with its line reference, or a heading,
/// `path#heading` or `#heading` of the same document (JUMP-3).
fn target(t: &str) -> Option<Target> {
    if t.starts_with("http://") || t.starts_with("https://") || t.starts_with("mailto:") {
        return Some(Target::Url(t.to_string()));
    }
    let t = t.strip_prefix("file://").unwrap_or(t);
    if let Some(c) = TARGET.captures(t).filter(|c| c.get(2).is_some()) {
        let (line, col) = line_ref(&c[2]);
        return Some(path(&c[1], line, col));
    }
    match t.split_once('#') {
        Some((p, s)) if !s.is_empty() => Some(Target::Heading {
            path: p.to_string(),
            slug: s.to_lowercase(),
        }),
        Some((p, _)) => (!p.is_empty()).then(|| path(p, None, None)),
        None => (!t.is_empty()).then(|| path(t, None, None)),
    }
}

/// The slug of a heading, as GitHub makes it: lower case, a space is `-`, and only letters,
/// digits, `-` and `_` stay (JUMP-3).
pub fn slug(heading: &str) -> String {
    heading
        .trim()
        .to_lowercase()
        .chars()
        .filter_map(|c| match c {
            ' ' => Some('-'),
            c if c.is_alphanumeric() || c == '-' || c == '_' => Some(c),
            _ => None,
        })
        .collect()
}

/// The line and the column of a reference: `:12:5`, `#L12C5` and `(12,5)` have a column;
/// `:12-20` and `#L12-L20` a range, of which the line is the first.
fn line_ref(r: &str) -> (Option<u32>, Option<u32>) {
    let nums: Vec<u32> = DIGITS
        .find_iter(r)
        .filter_map(|m| m.as_str().parse().ok())
        .collect();
    let has_col = r.contains(['C', ',']) || r.matches(':').count() == 2;
    (
        nums.first().copied(),
        nums.get(1).copied().filter(|_| has_col),
    )
}

fn path(p: &str, line: Option<u32>, col: Option<u32>) -> Target {
    Target::Path {
        path: p.to_string(),
        line,
        col,
    }
}

/// A link to a name in a comment of documentation, `[Note]`, `` [`Note`] `` or
/// `[the note](crate::Note)`, at the char `col` of `text`: the char where the name starts, where a
/// language server finds its definition (FILES-122). A link to a web address or a path is no link
/// to a name.
pub fn name_at(text: &str, col: usize) -> Option<usize> {
    let chars = |b: usize| text[..b].chars().count();
    let found = NAME.captures_iter(text).find(|c| {
        c.get(0)
            .is_some_and(|m| (chars(m.start())..chars(m.end())).contains(&col))
    })?;
    let name = match found.get(2) {
        Some(target) if target.as_str().contains(['/', '.', '#']) => return None,
        Some(target) if !target.as_str().is_empty() => target,
        _ => found.get(1)?,
    };
    Some(chars(name.start()))
}

#[cfg(test)]
#[path = "link_ref_tests.rs"]
mod tests;
