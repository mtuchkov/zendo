//! ADR 0049: the crates of the app beside the root package. The graph reads their sources as
//! modules of one app, each below the module that the crate stands for, so that a crate that
//! leaves `src` keeps its nodes, its keys and the edges to it. In a file of such a crate,
//! `crate::x` is `crate::<module>::x`; in any file, `<crate>::x` is `crate::<module>::x`. A crate
//! whose modules keep the paths that they have in the root crate (base: `core::shared`, `text`,
//! `keys`; the core: `core`, `responsiveness`; the runtime: `runtime`, `setup` and the other
//! modules of IO) stands for the root itself: its module is empty, and `<crate>::x` is
//! `crate::x`.

use crate::pillars;
use std::path::{Path, PathBuf};
use std::str::FromStr;

use proc_macro2::{Group, Ident, Punct, Spacing, TokenStream, TokenTree};

/// A crate of the app in `crates/`: its source folder, its name in a path, and its module in the
/// graph, empty for a crate that stands for the root.
pub struct Member {
    pub src: &'static str,
    pub name: &'static str,
    pub module: &'static str,
}

/// The crates of the app beside the root package. The checks and the support of the tests are no
/// part of the app.
pub const MEMBERS: [Member; 5] = [
    Member {
        src: "crates/zendo-runtime/src",
        name: "zendo_runtime",
        module: "",
    },
    Member {
        src: "crates/zendo-platform/src",
        name: "zendo_platform",
        module: "",
    },
    Member {
        src: "crates/zendo-core/src",
        name: "zendo_core",
        module: "",
    },
    Member {
        src: "crates/zendo-base/src",
        name: "zendo_base",
        module: "",
    },
    Member {
        src: "crates/zendo-tea-demo/src",
        name: "zendo_tea_demo",
        module: "tea_demo",
    },
];

/// The crate of the app that holds `file`, by its path from the root; none: the root package.
pub fn member_of(file: &Path) -> Option<&'static Member> {
    MEMBERS.iter().find(|member| file.starts_with(member.src))
}

/// The source folders of the app: `src`, then the folder of each crate of `MEMBERS`.
pub fn folders() -> Vec<PathBuf> {
    let members = MEMBERS.iter().map(|member| PathBuf::from(member.src));
    [PathBuf::from("src")].into_iter().chain(members).collect()
}

/// The source `text` of the file `file`, parsed, with each path into a crate of `MEMBERS` written
/// from the `crate` of the app.
pub fn parse(file: &Path, text: &str) -> syn::File {
    let tokens =
        TokenStream::from_str(text).unwrap_or_else(|error| panic!("{}: {error}", file.display()));
    let tokens = rooted(tokens, member_of(file));
    syn::parse2(tokens).unwrap_or_else(|error| panic!("{}: {error}", file.display()))
}

/// `tokens` with `crate ::` of the crate `own` and `<member> ::` of each member as
/// `crate :: <module> ::` (`crate ::` for an empty module), also in the groups and in the
/// arguments of the macros.
fn rooted(tokens: TokenStream, own: Option<&Member>) -> TokenStream {
    let tokens: Vec<TokenTree> = tokens.into_iter().collect();
    let mut out = Vec::with_capacity(tokens.len());
    for (at, token) in tokens.iter().enumerate() {
        let joins = matches!(
            (tokens.get(at + 1), tokens.get(at + 2)),
            (Some(TokenTree::Punct(a)), Some(TokenTree::Punct(b)))
                if a.as_char() == ':' && b.as_char() == ':'
        );
        let after_a_dollar = at > 0
            && matches!(&tokens[at - 1], TokenTree::Punct(dollar) if dollar.as_char() == '$');
        let module = match token {
            TokenTree::Ident(name) if joins && name == "crate" && !after_a_dollar => {
                own.map(|member| member.module)
            }
            TokenTree::Ident(name) if joins => MEMBERS
                .iter()
                .find(|member| name == member.name)
                .map(|member| member.module),
            _ => None,
        };
        match (token, module) {
            (TokenTree::Ident(name), Some("")) => {
                out.push(TokenTree::Ident(Ident::new("crate", name.span())));
            }
            (TokenTree::Ident(name), Some(module)) => {
                let span = name.span();
                out.push(TokenTree::Ident(Ident::new("crate", span)));
                let colons = [Spacing::Joint, Spacing::Alone].map(|spacing| {
                    let mut colon = Punct::new(':', spacing);
                    colon.set_span(span);
                    TokenTree::Punct(colon)
                });
                out.extend(colons);
                out.push(TokenTree::Ident(Ident::new(module, span)));
            }
            (TokenTree::Group(group), _) => {
                let mut inner = Group::new(group.delimiter(), rooted(group.stream(), own));
                inner.set_span(group.span());
                out.push(TokenTree::Group(inner));
            }
            _ => out.push(token.clone()),
        }
    }
    out.into_iter().collect()
}

/// The crates of `crates/` that are no app code, so that the graph does not read them.
const NOT_THE_APP: [&str; 2] = ["crates/zendo-checks", "crates/zendo-test-support"];

/// Each crate folder of `crates` that is neither a crate of `MEMBERS` nor in `NOT_THE_APP`.
fn unlisted(crates: &[PathBuf]) -> Vec<String> {
    let listed = |krate: &PathBuf| {
        NOT_THE_APP.iter().any(|tool| krate == Path::new(tool))
            || MEMBERS
                .iter()
                .any(|member| Path::new(member.src).parent() == Some(krate))
    };
    crates
        .iter()
        .filter(|krate| !krate.as_os_str().is_empty() && !listed(krate))
        .map(|krate| krate.display().to_string())
        .collect()
}

// ADR 0049: each crate of `crates/` is a crate of the app that the graph reads (`MEMBERS`), or a
// crate that is no app code: a new crate of C3 or C5 cannot leave the graph unseen.
#[test]
fn each_crate_is_read_by_the_graph_or_no_app_code() {
    let found = unlisted(&zendo_checks::crates());
    assert!(
        found.is_empty(),
        "crates of crates/ that are neither in MEMBERS nor in NOT_THE_APP of app_graph/members.rs: add each crate of the app to MEMBERS: {found:?}"
    );
}

// ADR 0049: a planted crate folder in neither list is found; the root and the listed crates are
// not.
#[test]
fn a_crate_in_neither_list_is_found() {
    let crates = [
        "",
        "crates/zendo-checks",
        "crates/zendo-tea-demo",
        "crates/zendo-test-support",
        "crates/zendo-base",
        "crates/zendo-core",
        "crates/zendo-runtime",
        "crates/zendo-platform",
        "crates/zendo-new",
    ]
    .map(PathBuf::from);
    assert_eq!(unlisted(&crates), ["crates/zendo-new"]);
}

// ADR 0049: base and the core stand for the root: a path into base from any file, and a path of a
// file of base from its own crate, are the paths of the root; a file of base or of the core is the
// file of `src` that it stands for, and each folder of `src` that both hold is read in both crates.
#[test]
fn a_path_into_base_is_a_path_of_the_root() {
    let rooted_text = |file: &str, text: &str| {
        let tokens = TokenStream::from_str(text).unwrap();
        rooted(tokens, member_of(Path::new(file))).to_string()
    };
    assert_eq!(
        rooted_text("src/lib.rs", "pub use zendo_base::{keys, text};"),
        "pub use crate :: { keys , text } ;"
    );
    assert_eq!(
        rooted_text(
            "crates/zendo-base/src/text/ink.rs",
            "use crate::core::shared::theme;"
        ),
        "use crate :: core :: shared :: theme ;"
    );
    assert_eq!(
        rooted_text("crates/zendo-tea-demo/src/core/ui.rs", "use crate::core;"),
        "use crate :: tea_demo :: core ;"
    );
    let base = Path::new("crates/zendo-base/src/core/shared/note.rs");
    assert_eq!(
        zendo_checks::in_app_src(base),
        Path::new("src/core/shared/note.rs")
    );
    assert_eq!(
        zendo_checks::in_app_src(Path::new("src/core/app/mod.rs")),
        Path::new("src/core/app/mod.rs")
    );
    assert_eq!(
        zendo_checks::app_folders("src/core"),
        [
            PathBuf::from("crates/zendo-core/src/core"),
            PathBuf::from("crates/zendo-base/src/core")
        ]
    );
    assert_eq!(
        zendo_checks::in_app_src(Path::new("crates/zendo-core/src/core/app/mod.rs")),
        Path::new("src/core/app/mod.rs")
    );
    assert_eq!(
        zendo_checks::at("src/core/app/mod.rs"),
        zendo_checks::at("crates/zendo-core/src/core/app/mod.rs")
    );
    assert_eq!(
        zendo_checks::at("src/core/shared/note.rs"),
        zendo_checks::at("crates/zendo-base/src/core/shared/note.rs")
    );
    assert_eq!(
        zendo_checks::app_folders("src/setup"),
        [
            PathBuf::from("src/setup"),
            PathBuf::from("crates/zendo-runtime/src/setup")
        ]
    );
}

// ADR 0049, PILLAR-18: the platform stands for the root too: a file of the platform is the file of
// `src` that it stands for, its folder `src/runtime` is read after the one of the runtime, and the
// pillars of the runtime are still its folders with a `mod.rs`: the platform is none.
#[test]
fn a_file_of_the_platform_is_a_file_of_the_root() {
    let lane = Path::new("crates/zendo-platform/src/runtime/platform/outbound/lane.rs");
    assert_eq!(
        zendo_checks::in_app_src(lane),
        Path::new("src/runtime/platform/outbound/lane.rs")
    );
    assert_eq!(
        member_of(lane).map(|member| member.name),
        Some("zendo_platform")
    );
    assert_eq!(
        zendo_checks::app_folders("src/runtime"),
        [
            PathBuf::from("crates/zendo-runtime/src/runtime"),
            PathBuf::from("crates/zendo-platform/src/runtime")
        ]
    );
    let pillars: Vec<&String> = pillars::pillars()["runtime"].iter().collect();
    assert_eq!(
        pillars,
        ["agent", "codenav", "docs", "machine", "media", "screen"]
    );
}
