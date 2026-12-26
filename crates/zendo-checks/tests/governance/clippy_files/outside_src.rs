//! The code that base and the core would take from outside their `src` (CORE-1, ADR 0049): the
//! checks of the source, as the check of the doc tests, read only the files of `src`. So no file of
//! either crate pastes the tokens of a file with `include!`, and no `#[path]` names a file outside
//! the `src` of its crate. `include_str!` and `include_bytes!` stay: they carry data, no tokens.

use proc_macro2::{Delimiter, TokenStream, TokenTree};
use std::fs;
use std::path::{Component, Path, PathBuf};

/// The forms of `text`, the file `file` of the folder `src`, that take code from outside `src`:
/// each `include!`, and each `#[path = …]` that names a file outside `src`, also in a `cfg_attr`;
/// each with its line, from 1.
fn outside_src(src: &Path, file: &Path, text: &str) -> Vec<(usize, String)> {
    let Ok(tokens) = text.parse::<TokenStream>() else {
        return vec![(1, "a text that is no Rust tokens".to_string())];
    };
    let mut found = Vec::new();
    let folder = file.parent().unwrap_or(Path::new(""));
    in_tokens(tokens, &mut |line, path| {
        let Some(path) = path else {
            found.push((line, "`include!`".to_string()));
            return;
        };
        if !inside(src, &folder.join(&path)) {
            found.push((line, format!("`#[path = {path:?}]`")));
        }
    });
    found
}

/// Each `include!` of `tokens` with no path, and each path of an attribute `path = "…"`, with the
/// line of each, also in a group.
fn in_tokens(tokens: TokenStream, each: &mut impl FnMut(usize, Option<String>)) {
    let list: Vec<TokenTree> = tokens.into_iter().collect();
    for (at, tree) in list.iter().enumerate() {
        match (tree, list.get(at + 1), list.get(at + 2)) {
            (TokenTree::Ident(word), Some(TokenTree::Punct(bang)), _)
                if word == "include" && bang.as_char() == '!' =>
            {
                each(word.span().start().line, None);
            }
            (TokenTree::Punct(hash), Some(TokenTree::Group(group)), _)
                if hash.as_char() == '#' && group.delimiter() == Delimiter::Bracket =>
            {
                paths(group.stream(), &mut |line, path| each(line, Some(path)));
            }
            (
                TokenTree::Punct(hash),
                Some(TokenTree::Punct(bang)),
                Some(TokenTree::Group(group)),
            ) if hash.as_char() == '#'
                && bang.as_char() == '!'
                && group.delimiter() == Delimiter::Bracket =>
            {
                paths(group.stream(), &mut |line, path| each(line, Some(path)));
            }
            _ => {}
        }
        if let TokenTree::Group(group) = tree {
            in_tokens(group.stream(), each);
        }
    }
}

/// The value of each `path = "…"` of the tokens of an attribute, also in a `cfg_attr`.
fn paths(attribute: TokenStream, each: &mut impl FnMut(usize, String)) {
    let list: Vec<TokenTree> = attribute.into_iter().collect();
    for (at, tree) in list.iter().enumerate() {
        if let (TokenTree::Ident(word), Some(TokenTree::Punct(eq)), Some(TokenTree::Literal(text))) =
            (tree, list.get(at + 1), list.get(at + 2))
            && word == "path"
            && eq.as_char() == '='
        {
            let value = syn::parse_str::<syn::LitStr>(&text.to_string());
            each(
                word.span().start().line,
                value.map_or_else(|_| text.to_string(), |v| v.value()),
            );
        }
        if let TokenTree::Group(group) = tree {
            paths(group.stream(), each);
        }
    }
}

/// Whether `path`, relative and without `..` past its start, stays in the folder `src`.
fn inside(src: &Path, path: &Path) -> bool {
    let mut parts: Vec<Component> = Vec::new();
    for part in path.components() {
        match part {
            Component::Normal(_) => parts.push(part),
            Component::CurDir => {}
            Component::ParentDir if parts.pop().is_some() => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => return false,
        }
    }
    parts.iter().collect::<PathBuf>().starts_with(src)
}

/// The Rust files of `dir`, the unit tests too.
fn files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(zendo_checks::at(dir)).unwrap().flatten() {
        let path = dir.join(entry.file_name());
        if zendo_checks::at(&path).is_dir() {
            files(&path, out);
        } else if path.extension().is_some_and(|x| x == "rs") {
            out.push(path);
        }
    }
}

// CORE-1, ADR 0049: no file of base or of the core, its unit tests too, takes code from outside
// its `src`, where the checks of the source do not read it.
#[test]
fn base_and_the_core_take_no_code_from_outside_src() {
    let found: Vec<String> = ["crates/zendo-base/src", "crates/zendo-core/src"]
        .iter()
        .flat_map(|src| {
            let mut sources = Vec::new();
            files(Path::new(src), &mut sources);
            sources.into_iter().flat_map(move |file| {
                let text = fs::read_to_string(zendo_checks::at(&file)).unwrap();
                outside_src(Path::new(src), &file, &text)
                    .into_iter()
                    .map(move |(line, form)| format!("{}:{line}: {form}", file.display()))
            })
        })
        .collect();
    assert!(
        found.is_empty(),
        "base or the core takes code from outside its src, which the checks of the source do not read: paste no file with `include!`, and keep each `#[path]` in the src of its crate; `include_str!` and `include_bytes!` may carry data (CORE-1, ADR 0049): {found:#?}"
    );
}

// CORE-1, ADR 0049: each `include!`, also by a path, and each `#[path]` out of `src`, also through
// `..`, in a `cfg_attr`, in a module or absolute, is found; `include_str!`, `include_bytes!`, a
// `#[path]` in `src`, and `include!` in a string, a comment or a name are not.
#[test]
fn an_include_or_a_path_out_of_src_is_found() {
    let text = "\
include!(\"outside.rs\");
const S: &str = core::include!(concat!(env!(\"OUT\"), \"/x.rs\"));
#[path = \"../../outside.rs\"]
mod up;
mod inner {
    #[cfg_attr(test, path = \"/abs/x.rs\")]
    mod abs;
}
#[path = r\"../keys/../../x.rs\"]
mod raw;
const K: &str = include_str!(\"../../keymap.toml\");
const B: &[u8] = include_bytes!(\"../../font.bin\");
#[path = \"resolve.rs\"]
mod resolve;
#[path = \"../text/x.rs\"]
mod sibling;
const T: &str = \"include!(x)\";
// include!(\"x.rs\");
fn include() {}
#[doc = \"path = \\\"../../x.rs\\\"\"]
fn documented() {}
";
    let src = Path::new("crates/zendo-base/src");
    let found = outside_src(src, &src.join("keys/act.rs"), text);
    let want = [
        (1, "`include!`"),
        (2, "`include!`"),
        (3, "`#[path = \"../../outside.rs\"]`"),
        (6, "`#[path = \"/abs/x.rs\"]`"),
        (9, "`#[path = \"../keys/../../x.rs\"]`"),
    ];
    assert_eq!(found, want.map(|(line, form)| (line, form.to_string())));
}
