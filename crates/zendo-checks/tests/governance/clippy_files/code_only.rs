//! The comments and literals of a Rust text (CORE-1, ADR 0049), for the checks of the crate roots
//! and of the doc comments of base and the core: a lint in a comment of the list or a forbid line
//! in the text of a doc attribute is no part of the forbid.

/// The kind of a span of a Rust text that is no code.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Kind {
    /// `//` to the end of the line, also `///` and `//!`.
    LineComment,
    /// `/* … */`, with the comments nested in it, also `/**` and `/*!`.
    BlockComment,
    /// A string, a raw string or a char literal.
    Literal,
}

/// A comment or a literal of a Rust text: its kind and its byte range.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Span {
    pub(super) kind: Kind,
    pub(super) start: usize,
    pub(super) end: usize,
}

/// The comments and literals of `text`, in their order; an open one runs to the end.
pub(super) fn spans(text: &str) -> Vec<Span> {
    let mut found = Vec::new();
    let mut at = 0;
    while let Some(c) = text[at..].chars().next() {
        match skipped(&text[at..], ident_before(&text[..at])) {
            Some((kind, len)) => {
                found.push(Span {
                    kind,
                    start: at,
                    end: at + len,
                });
                at += len;
            }
            None => at += c.len_utf8(),
        }
    }
    found
}

/// `text` with each comment and literal as spaces; the newlines stay, so each line keeps its
/// place.
pub(super) fn code_only(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut last = 0;
    for span in spans(text) {
        out.push_str(&text[last..span.start]);
        let blank = |c: char| if c == '\n' { '\n' } else { ' ' };
        out.extend(text[span.start..span.end].chars().map(blank));
        last = span.end;
    }
    out.push_str(&text[last..]);
    out
}

/// The identifier, or the end of one, at the end of `text`.
fn ident_before(text: &str) -> &str {
    let start = text
        .char_indices()
        .rev()
        .take_while(|&(_, c)| c.is_alphanumeric() || c == '_')
        .last()
        .map_or(text.len(), |(at, _)| at);
    &text[start..]
}

/// The kind and the length of the comment or literal at the start of `rest`, if one starts there;
/// `before` is the identifier that ends right before it: a raw string starts after none, or after
/// the `b` or `c` of a raw byte string or a raw C string.
fn skipped(rest: &str, before: &str) -> Option<(Kind, usize)> {
    if rest.starts_with("//") {
        return Some((Kind::LineComment, rest.find('\n').unwrap_or(rest.len())));
    }
    if rest.starts_with("/*") {
        return Some((Kind::BlockComment, block_comment(rest)));
    }
    let len = match rest.chars().next()? {
        '"' => Some(string(rest)),
        '\'' => char_literal(rest),
        'r' if matches!(before, "" | "b" | "c") => raw_string(rest),
        _ => None,
    };
    len.map(|len| (Kind::Literal, len))
}

/// The length of the block comment at the start of `rest`, with the comments nested in it.
fn block_comment(rest: &str) -> usize {
    let mut depth = 0usize;
    let mut at = 0;
    while at < rest.len() {
        let here = &rest[at..];
        if here.starts_with("/*") {
            depth += 1;
            at += 2;
        } else if here.starts_with("*/") {
            depth -= 1;
            at += 2;
            if depth == 0 {
                return at;
            }
        } else {
            at += here.chars().next().map_or(1, char::len_utf8);
        }
    }
    rest.len()
}

/// The length of the string at the start of `rest`, from its quote to its closing quote; a quote
/// after a backslash does not close it.
fn string(rest: &str) -> usize {
    let mut escaped = false;
    rest.char_indices()
        .skip(1)
        .find(|&(_, c)| {
            let closes = c == '"' && !escaped;
            escaped = c == '\\' && !escaped;
            closes
        })
        .map_or(rest.len(), |(at, _)| at + 1)
}

/// The length of the char literal at the start of `rest`: a quote, one char or one escape (`\'`,
/// `\\`, `\n`, `\x41`, `\u{22}`, …), and a quote. None for a lifetime or a label, as `'a` or
/// `'outer:`, which has no closing quote there.
fn char_literal(rest: &str) -> Option<usize> {
    let body = rest.strip_prefix('\'')?;
    let len = match body.strip_prefix('\\') {
        Some(escape) if escape.starts_with("u{") => 1 + escape.find('}')? + 1,
        Some(escape) if escape.starts_with('x') => 4,
        Some(escape) => 1 + escape.chars().next()?.len_utf8(),
        None => body
            .chars()
            .next()
            .filter(|c| *c != '\'' && *c != '\n')?
            .len_utf8(),
    };
    body.get(len..)?.starts_with('\'').then_some(1 + len + 1)
}

/// The length of the raw string at the start of `rest`, as `r"…"` or `r#"…"#`, if one starts there;
/// the prefix `b` or `c` of `br"…"` and `cr"…"` is before `rest`.
fn raw_string(rest: &str) -> Option<usize> {
    let hashes = rest
        .strip_prefix('r')?
        .chars()
        .take_while(|&c| c == '#')
        .count();
    let open = 1 + hashes;
    rest[open..].strip_prefix('"')?;
    let close = format!("\"{}", "#".repeat(hashes));
    let body = open + 1;
    Some(
        rest[body..]
            .find(&close)
            .map_or(rest.len(), |at| body + at + close.len()),
    )
}

// CORE-1, ADR 0049: a char literal is no start of a string: `'"'`, `'\''`, `'\\'` and `'\u{..}'`
// are blanked as literals, and so is the string after them.
#[test]
fn a_char_literal_opens_no_string() {
    let text = "f('\"', '\\'', '\\\\', '\\u{22}', \"s\");";
    assert_eq!(code_only(text), "f(   ,     ,     ,         ,    );");
}

// CORE-1, ADR 0049: a lifetime and a label are code, and the string after them is blanked.
#[test]
fn a_lifetime_and_a_label_are_code() {
    let text = "fn f<'a>(x: &'a str) { 'outer: loop { break 'outer; } \"s\" }";
    assert_eq!(
        code_only(text),
        "fn f<'a>(x: &'a str) { 'outer: loop { break 'outer; }     }"
    );
}

// CORE-1, ADR 0049 (the plant of the critic of round 5): a `'"'` in a doc attribute does not open
// a string that would show a forbid line inside a later string.
#[test]
fn a_forbid_in_a_string_after_a_quote_char_is_no_forbid() {
    let text = "#![doc = concat!(\"a\", '\"', \"b\")]\npub mod real {}\nconst S: &str = \"\n\
                #![forbid(clippy::dbg_macro)]\n\";\n";
    assert!(!code_only(text).contains("#![forbid("));
}

// CORE-1, ADR 0049 (the plant of the critic of round 6 of C6): `br"…"` and `cr"…"` are raw
// strings, so a backslash before their quote escapes nothing and the string after them is
// blanked; an `r` right after another identifier opens no raw string.
#[test]
fn a_byte_or_c_raw_string_is_a_raw_string() {
    let text = "f(br\"\\\", cr\"\\\", br#\"\"\"#, \"s\", ar);";
    assert_eq!(code_only(text), "f(b    , c    , b      ,    , ar);");
}

// CORE-1, ADR 0049 (the plant `lib_brplant.rs` of the critic of round 6 of C6): a `br"\"` in an
// attribute of the header does not open a string that would show a forbid line inside a later
// string.
#[test]
fn a_forbid_in_a_string_after_a_byte_raw_string_is_no_forbid() {
    let text = "#![cfg_attr(any(), x(br\"\\\"))]\npub mod real {}\nconst S: &str = \"\n\
                #![forbid(clippy::dbg_macro)]\n\";\n";
    assert!(!code_only(text).contains("#![forbid("));
}
