//! The paths in the tokens of a macro, which syn does not parse: each run of names joined by
//! `::`, as `crate::core::docs::News`.

use proc_macro2::{Ident, TokenStream, TokenTree};
use std::collections::BTreeSet;

/// The macros whose tokens are text or the code of a fixture, not code of the file.
pub const TEXT_MACROS: [&str; 13] = [
    "macro_rules",
    "stringify",
    "concat",
    "include",
    "include_str",
    "include_bytes",
    "env",
    "option_env",
    "module_path",
    "quote",
    "quote_spanned",
    "parse_quote",
    "parse_quote_spanned",
];

/// Whether the tokens at `at` call a macro of `TEXT_MACROS`: its name, `!` and a group.
fn text_macro(tokens: &[TokenTree], at: usize) -> bool {
    let named = matches!(&tokens[at], TokenTree::Ident(name) if TEXT_MACROS.contains(&name.to_string().as_str()));
    let bang = matches!(tokens.get(at + 1), Some(TokenTree::Punct(p)) if p.as_char() == '!');
    named && bang && matches!(tokens.get(at + 2), Some(TokenTree::Group(_)))
}

/// Each run of at least three names joined by `::` in `stream` and in its groups, whose first
/// name is in `roots`. A run after `$` (`$crate`) or after `::`, and the path of a macro call
/// (`std::println!`), are no path, and nor is a path in a macro of `TEXT_MACROS`.
pub fn paths(stream: TokenStream, roots: &BTreeSet<String>, out: &mut Vec<Vec<Ident>>) {
    let tokens: Vec<TokenTree> = stream.into_iter().collect();
    let mut at = 0;
    while at < tokens.len() {
        match &tokens[at] {
            _ if text_macro(&tokens, at) => at += 2,
            TokenTree::Group(group) => paths(group.stream(), roots, out),
            TokenTree::Ident(first)
                if !after_path_mark(&tokens, at) && roots.contains(&first.to_string()) =>
            {
                let (run, next) = run(&tokens, at);
                let called =
                    matches!(tokens.get(next), Some(TokenTree::Punct(p)) if p.as_char() == '!');
                let text = called && TEXT_MACROS.contains(&run[run.len() - 1].to_string().as_str());
                if run.len() >= 3 && !called {
                    out.push(run);
                }
                // A macro of text: past its `!` and its group.
                at = if text { next + 1 } else { next - 1 };
            }
            _ => {}
        }
        at += 1;
    }
}

/// Whether the token before `at` is `$` or the second `:` of `::`.
fn after_path_mark(tokens: &[TokenTree], at: usize) -> bool {
    let punct = |i: usize| match tokens.get(i) {
        Some(TokenTree::Punct(p)) => Some(p.as_char()),
        _ => None,
    };
    at > 0
        && (punct(at - 1) == Some('$')
            || (at > 1 && punct(at - 1) == Some(':') && punct(at - 2) == Some(':')))
}

/// The names of the run of `name :: name ...` that starts at `at`, and the index after it.
fn run(tokens: &[TokenTree], at: usize) -> (Vec<Ident>, usize) {
    let mut names = Vec::new();
    let mut next = at;
    while let Some(TokenTree::Ident(name)) = tokens.get(next) {
        names.push(name.clone());
        let colons = [next + 1, next + 2]
            .iter()
            .all(|i| matches!(tokens.get(*i), Some(TokenTree::Punct(p)) if p.as_char() == ':'));
        if !colons || !matches!(tokens.get(next + 3), Some(TokenTree::Ident(_))) {
            return (names, next + 1);
        }
        next += 3;
    }
    (names, next)
}

/// The names that the items in the tokens of an item macro define (`thread_local!`): each name
/// after `fn`, `static`, `const`, `struct`, `enum`, `type`, `mod` or `trait`.
pub fn defined(stream: TokenStream, out: &mut Vec<String>) {
    let mut keyword = false;
    for token in stream {
        match token {
            TokenTree::Group(group) => defined(group.stream(), out),
            TokenTree::Ident(name) => {
                let text = name.to_string();
                if keyword {
                    out.push(text.clone());
                }
                keyword = [
                    "fn", "static", "const", "struct", "enum", "type", "mod", "trait",
                ]
                .contains(&text.as_str());
                continue;
            }
            TokenTree::Punct(_) | TokenTree::Literal(_) => {}
        }
        keyword = false;
    }
}
