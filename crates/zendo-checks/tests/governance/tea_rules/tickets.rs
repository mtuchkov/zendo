//! TICKET-1: each answer of the runtime has a ticket, or a reason why no older answer can take the
//! place of a newer one. The answers are the variants of the `Msg` of the root that the runtime
//! names; the ticket is found in the type of each field, also inside another type of the core.

use super::{parse, paths, pillars, sources};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use syn::visit;
use syn::visit::Visit;

/// The messages that the runtime sends to the core: each `Msg::Name` in each file of
/// `src/runtime` that is not a test, that names a variant of `Msg` of the core (S81-120). A new
/// file of the runtime is read by default.
fn answers_of_the_runtime() -> Vec<String> {
    let variants: Vec<String> = parse(Path::new("src/core/app/msg.rs"))
        .items
        .iter()
        .filter_map(|item| {
            if let syn::Item::Enum(e) = item {
                Some(e)
            } else {
                None
            }
        })
        .filter(|e| e.ident == "Msg")
        .flat_map(|e| e.variants.iter().map(|v| v.ident.to_string()))
        .collect();
    let mut files = Vec::new();
    sources(Path::new("src/runtime"), &mut files);
    // `zendo::core::docs::library::Msg::` is no `Msg::`: the char before the name ends a word.
    let named = |text: &str| -> Vec<String> {
        text.match_indices("Msg::")
            .filter(|(at, _)| {
                !text[..*at].ends_with(|c: char| c.is_ascii_alphanumeric() || c == '_')
            })
            .filter_map(|(at, _)| {
                text[at + 5..]
                    .split(|c: char| !c.is_ascii_alphanumeric())
                    .next()
                    .map(str::to_string)
            })
            .collect()
    };
    // The runtime builds the message of a group of the root with its constructor (#304, #187).
    let built = |name: String| match name.as_str() {
        "docs" => "Docs".to_string(),
        "agent" => "Agent".to_string(),
        "code" => "Code".to_string(),
        "leaving" => "Leaving".to_string(),
        "look" => "Look".to_string(),
        "sound" => "Sound".to_string(),
        _ => name,
    };
    let mut names: Vec<String> = files
        .iter()
        .flat_map(|file| named(&fs::read_to_string(zendo_checks::at(file)).unwrap()))
        .map(built)
        .filter(|name| variants.contains(name))
        .collect();
    names.sort();
    names.dedup();
    names
}

/// Finds a `Ticket` in a type.
struct TicketIn(bool);

impl<'ast> Visit<'ast> for TicketIn {
    fn visit_path_segment(&mut self, segment: &'ast syn::PathSegment) {
        // A `Latest<…>` holds its own ticket: the type inside it does not count.
        if segment.ident == "Latest" {
            return;
        }
        self.0 |= segment.ident == "Ticket";
        visit::visit_path_segment(self, segment);
    }
}

/// Whether the type `ty` names a `Ticket` itself, outside a `Latest`.
pub(crate) fn names_a_ticket(ty: &syn::Type) -> bool {
    let mut found = TicketIn(false);
    found.visit_type(ty);
    found.0
}

/// The names of the types of the core that the type `ty` names: a name alone, which `msg.rs`
/// takes from the core, or the path of a type of `crate::core` without `crate`; `Box<Why>` names
/// `Box` and `Why`, `crate::core::media::music::Msg` names `core::media::music::Msg`, and
/// `crate::docs::grep::Out` names none. A path that starts with a name of a `use` item of the
/// file, `uses`, starts with the path of that item: `link_open::News` with
/// `use crate::core::docs::link_open;` names `core::docs::link_open::News` (issue #304).
fn type_names(ty: &syn::Type, uses: &BTreeMap<String, Vec<String>>) -> Vec<String> {
    struct Names<'a>(Vec<String>, &'a BTreeMap<String, Vec<String>>);
    impl<'ast> Visit<'ast> for Names<'_> {
        fn visit_type_path(&mut self, path: &'ast syn::TypePath) {
            let mut segments: Vec<String> = path
                .path
                .segments
                .iter()
                .map(|s| s.ident.to_string())
                .collect();
            if let Some(used) = self.1.get(&segments[0]).filter(|_| segments.len() > 1) {
                segments = used.iter().chain(&segments[1..]).cloned().collect();
            }
            match segments.split_first() {
                Some((_, [])) => self.0.extend(segments.last().cloned()),
                Some((first, rest))
                    if first == "crate" && rest.first().is_some_and(|s| s == "core") =>
                {
                    self.0.push(rest.join("::"))
                }
                _ => {}
            }
            visit::visit_type_path(self, path);
        }
    }
    let mut names = Names(Vec::new(), uses);
    names.visit_type(ty);
    names.0
}

/// The path of each name that a `use` item at the top of `file` brings.
fn uses_of(file: &syn::File) -> BTreeMap<String, Vec<String>> {
    fn walk(
        prefix: &mut Vec<String>,
        tree: &syn::UseTree,
        out: &mut BTreeMap<String, Vec<String>>,
    ) {
        let path = |prefix: &[String], name: &syn::Ident| {
            prefix
                .iter()
                .cloned()
                .chain((name != "self").then(|| name.to_string()))
                .collect::<Vec<_>>()
        };
        match tree {
            syn::UseTree::Path(p) => {
                prefix.push(p.ident.to_string());
                walk(prefix, &p.tree, out);
                prefix.pop();
            }
            syn::UseTree::Name(n) => {
                let full = path(prefix, &n.ident);
                out.insert(full.last().cloned().unwrap_or_default(), full);
            }
            syn::UseTree::Rename(r) => {
                out.insert(r.rename.to_string(), path(prefix, &r.ident));
            }
            syn::UseTree::Group(g) => g.items.iter().for_each(|item| walk(prefix, item, out)),
            syn::UseTree::Glob(_) => {}
        }
    }
    let mut out = BTreeMap::new();
    for item in &file.items {
        if let syn::Item::Use(used) = item {
            walk(&mut Vec::new(), &used.tree, &mut out);
        }
    }
    out
}

/// A struct or an enum of the core: its module (`core::app::cmd`), its name, and, when it holds a
/// `Ticket` in a field, its parts: for an enum each of its variants and whether the variant holds
/// one, for a struct none.
struct Defined {
    module: String,
    name: String,
    parts: Option<Vec<(String, bool)>>,
}

/// The module of the source file `file` of `src`, without `crate`: `src/core/app/cmd.rs` is
/// `core::app::cmd`, `src/core/media/mod.rs` is `core::media`, and a file that a sibling mounts with
/// `#[path]` is the module that the sibling declares (`src/core/app/fork_io.rs` is
/// `core::app::forks::io`).
fn module_of(file: &Path) -> String {
    let module = paths::module_of(file);
    module
        .iter()
        .skip(1)
        .cloned()
        .collect::<Vec<_>>()
        .join("::")
}

/// The structs and the enums of the files of the core, in the order of their paths.
fn types_of_the_core() -> Vec<Defined> {
    let mut files = Vec::new();
    for core in zendo_checks::app_folders("src/core") {
        sources(&core, &mut files);
    }
    files.sort();
    let holds = |fields: &syn::Fields| fields.iter().any(|f| names_a_ticket(&f.ty));
    let mut types = Vec::new();
    for file in &files {
        let module = module_of(file);
        for item in parse(file).items {
            let (name, parts) = match item {
                syn::Item::Struct(s) => (s.ident.to_string(), holds(&s.fields).then(Vec::new)),
                syn::Item::Enum(e) => {
                    let parts: Vec<(String, bool)> = e
                        .variants
                        .iter()
                        .map(|v| (v.ident.to_string(), holds(&v.fields)))
                        .collect();
                    (
                        e.ident.to_string(),
                        parts.iter().any(|(_, holds)| *holds).then_some(parts),
                    )
                }
                _ => continue,
            };
            types.push(Defined {
                module: module.clone(),
                name,
                parts,
            });
        }
    }
    types
}

/// The type that the name `name` of `type_names` names, and its parts when it holds a ticket.
/// A path names the type of its own module, or else the one type of that name in a module under
/// it, which the module gives on (`crate::core::app::Why` is the `Why` of `core::app::cmd`, and a
/// group can give on a type of its child). Where more than one module under it defines the name,
/// only those of the component of the path count (`crate::core::codenav::Msg` is the `Msg` of the
/// group, not the `Msg` of its child `nav`); where none of them is of that component, all count. A
/// name alone names the one type of that name that holds a ticket. Two candidates fail: the check
/// does not guess.
fn ticket_parts<'a>(
    types: &'a [Defined],
    name: &str,
) -> Option<(&'a str, &'a Vec<(String, bool)>)> {
    ticket_parts_in(types, name, pillars::children())
}

/// `ticket_parts` with `kids`, each group and its child components (`pillars::children`).
fn ticket_parts_in<'a>(
    types: &'a [Defined],
    name: &str,
    kids: &BTreeMap<String, BTreeSet<String>>,
) -> Option<(&'a str, &'a Vec<(String, bool)>)> {
    let (module, bare) = name
        .rsplit_once("::")
        .map_or((None, name), |(module, bare)| (Some(module), bare));
    let named = types.iter().filter(|t| t.name == bare);
    let found: Vec<&Defined> = match module {
        None => named.filter(|t| t.parts.is_some()).collect(),
        Some(m) => {
            let (own, under): (Vec<&Defined>, Vec<&Defined>) = named
                .filter(|t| {
                    t.module == m
                        || t.module
                            .strip_prefix(m)
                            .is_some_and(|rest| rest.starts_with("::"))
                })
                .partition(|t| t.module == m);
            let mine = |t: &&Defined| component_of(&t.module, kids) == component_of(m, kids);
            match (own.is_empty(), under.len()) {
                (true, 2..) => {
                    let of_mine: Vec<&Defined> = under.iter().copied().filter(mine).collect();
                    if of_mine.is_empty() { under } else { of_mine }
                }
                (true, _) => under,
                (false, _) => own,
            }
        }
    };
    let modules: Vec<&str> = found.iter().map(|t| t.module.as_str()).collect();
    assert!(
        found.len() <= 1,
        "`{name}` names a type in more than one module of the core: {modules:?}"
    );
    found
        .first()
        .and_then(|t| t.parts.as_ref().map(|parts| (t.name.as_str(), parts)))
}

/// The component of the module `module` of the core, with `kids`, each group and its child
/// components (`core::codenav::nav::hover` is `nav`).
fn component_of(module: &str, kids: &BTreeMap<String, BTreeSet<String>>) -> Option<String> {
    let names: Vec<String> = module.split("::").skip(1).map(String::from).collect();
    pillars::component_in(kids, &names).map(String::from)
}

/// The parts of each variant of `Msg` that carry no ticket, by the name of the variant: none for
/// a variant with a ticket in a field, also inside the type of a field, as `Why::Peek` in
/// `WasRead`; `Variant(Type::Part)` for each part with no ticket of a field whose enum has other
/// parts with one; the variant alone for a variant with no ticket (TICKET-1, TICKET-2).
fn parts_without_a_ticket() -> BTreeMap<String, Vec<String>> {
    parts_of(
        &parse(Path::new("src/core/app/msg.rs")),
        &types_of_the_core(),
    )
}

/// `parts_without_a_ticket` of the `Msg` of `file`, with the types of the core `types`.
fn parts_of(file: &syn::File, types: &[Defined]) -> BTreeMap<String, Vec<String>> {
    let uses = uses_of(file);
    let variants = file
        .items
        .iter()
        .filter_map(|item| {
            if let syn::Item::Enum(e) = item {
                Some(e)
            } else {
                None
            }
        })
        .filter(|e| e.ident == "Msg")
        .flat_map(|e| e.variants.iter());
    variants
        .map(|v| {
            let name = v.ident.to_string();
            let direct = v
                .fields
                .iter()
                .any(|f| f.ident.as_ref().is_some_and(|i| i == "ticket") || names_a_ticket(&f.ty));
            let inner: Vec<(&str, &Vec<(String, bool)>)> = v
                .fields
                .iter()
                .flat_map(|f| type_names(&f.ty, &uses))
                .filter_map(|t| ticket_parts(types, &t))
                .collect();
            let parts = match () {
                () if direct || inner.iter().any(|(_, parts)| parts.is_empty()) => Vec::new(),
                () if inner.is_empty() => vec![name.clone()],
                () => inner
                    .iter()
                    .flat_map(|(ty, parts)| {
                        parts
                            .iter()
                            .filter(|(_, holds)| !holds)
                            .map(|(part, _)| format!("{name}({ty}::{part})"))
                            .collect::<Vec<_>>()
                    })
                    .collect(),
            };
            (name, parts)
        })
        .collect()
}

#[test]
fn a_path_of_the_core_names_the_type_of_its_own_module() {
    // TICKET-1, COMP-5: a variant that wraps the message of a child names it with its path, and
    // each component calls its message `Msg`: `crate::core::media::music::Msg` is the `Msg` of the
    // music, not a `Msg` of another component that holds a ticket. A path names a type of its
    // module or of a module under it, as `crate::core::app::Why` names the `Why` of
    // `core::app::cmd`.
    let types = types_of_the_core();
    let parts = |ty: syn::Type| {
        type_names(&ty, &BTreeMap::new())
            .iter()
            .filter_map(|name| ticket_parts(&types, name))
            .count()
    };
    assert_eq!(
        parts(syn::parse_quote!(crate::core::media::music::Msg)),
        0,
        "the music has no message with a ticket"
    );
    assert_eq!(
        parts(syn::parse_quote!(
            crate::core::docs::editing::tabs::whose::Msg
        )),
        1,
        "the message of the colors of the tabs, a module of `tabs`, holds a ticket"
    );
    assert_eq!(
        parts(syn::parse_quote!(crate::core::app::Why)),
        1,
        "`Why` is in a module under `core::app`"
    );
    assert_eq!(
        parts(syn::parse_quote!(Box<Why>)),
        1,
        "a name alone, which `msg.rs` takes from the core"
    );
    let uses = BTreeMap::from([(
        "link_open".to_string(),
        ["crate", "core", "docs", "link_open"]
            .map(String::from)
            .to_vec(),
    )]);
    assert_eq!(
        type_names(&syn::parse_quote!(link_open::News), &uses),
        ["core::docs::link_open::News"],
        "a path from the name of a `use` (issue #304)"
    );
    assert!(
        types
            .iter()
            .any(|t| t.module == "core::app::forks::io" && t.name == "Then"),
        "a file that a sibling mounts with `#[path]` is the module that the sibling declares"
    );
}

/// A type of the module `module` named `name`, with a ticket or without one.
fn defined(module: &str, name: &str, ticket: bool) -> Defined {
    Defined {
        module: module.into(),
        name: name.into(),
        parts: ticket.then(|| vec![("Asked".to_string(), true)]),
    }
}

/// A pillar `p` with the child components `nav` and `lsp`, for the tests of `ticket_parts_in`.
fn a_pillar() -> BTreeMap<String, BTreeSet<String>> {
    let kids = ["nav", "lsp"].map(String::from).into_iter().collect();
    BTreeMap::from([("p".to_string(), kids)])
}

#[test]
fn a_path_names_its_own_module_before_a_module_under_it() {
    // TICKET-1, COMP-5: `crate::core::p::nav::Msg` is the `Msg` of `nav`, also where the modules
    // under it define a `Msg` too, in any order of the files.
    let types = [
        defined("core::p::nav::hover", "Msg", true),
        defined("core::p::nav", "Msg", false),
        defined("core::p::nav::occ", "Msg", true),
    ];
    assert!(
        ticket_parts_in(&types, "core::p::nav::Msg", &a_pillar()).is_none(),
        "the `Msg` of `nav` holds no ticket"
    );
    assert!(ticket_parts_in(&types, "core::p::nav::hover::Msg", &a_pillar()).is_some());
    let types = [
        defined("core::app::cmd", "Why", true),
        defined("core::app", "App", false),
    ];
    assert!(
        ticket_parts_in(&types, "core::app::Why", &a_pillar()).is_some(),
        "the one `Why` under `core::app`"
    );
}

#[test]
#[should_panic(expected = "more than one module")]
fn a_path_that_two_modules_under_it_answer_fails() {
    // TICKET-1: with no type of its own module, a path that names a type of two modules under it
    // fails: the check does not guess which one the module gives on.
    let types = [
        defined("core::p::nav::hover", "Msg", true),
        defined("core::p::nav::occ", "Msg", false),
    ];
    let _ = ticket_parts_in(&types, "core::p::nav::Msg", &a_pillar());
}

#[test]
fn a_path_into_a_pillar_names_a_type_of_its_group() {
    // TICKET-1, COMP-5: where more than one module under `crate::core::p` defines a `Msg`,
    // `crate::core::p::Msg` is the `Msg` that the group gives on from its part `msgs`; the child
    // components `nav` and `lsp` of the pillar define a `Msg` of their own, which a path into a
    // child names.
    let types = [
        defined("core::p::nav", "Msg", false),
        defined("core::p::msgs", "Msg", true),
        defined("core::p::lsp::msgs", "Msg", false),
    ];
    assert!(
        ticket_parts_in(&types, "core::p::Msg", &a_pillar()).is_some(),
        "the `Msg` of the group, not of a child"
    );
    assert!(ticket_parts_in(&types, "core::p::nav::Msg", &a_pillar()).is_none());
}

#[test]
fn the_one_type_under_a_path_is_its_type() {
    // TICKET-1: a group that gives on a type of its child (`pub use nav::Shown`), and a path into
    // `core` itself, name the one type of that name under the path.
    let types = [
        defined("core::p::nav", "Shown", true),
        defined("core::app::cmd", "Why", true),
    ];
    assert!(ticket_parts_in(&types, "core::p::Shown", &a_pillar()).is_some());
    assert!(ticket_parts_in(&types, "core::Why", &a_pillar()).is_some());
}

#[test]
#[should_panic(expected = "more than one module")]
fn a_path_into_a_group_that_two_children_answer_fails() {
    // TICKET-1: with no type of its own module and none of its component under it, a path into a
    // group that names a type of two children fails: the check does not guess which one the group
    // gives on.
    let types = [
        defined("core::p::nav", "Shown", true),
        defined("core::p::lsp", "Shown", false),
    ];
    let _ = ticket_parts_in(&types, "core::p::Shown", &a_pillar());
}

#[test]
fn a_ticket_inside_the_type_of_a_field_counts() {
    // TICKET-1 (S81-103, S81-74): `WasRead` carries the tickets of peek, of the head of the delta
    // and of the file of a step in `Why`; the read of a tab carries none. A variant with a field
    // named `ticket` has a ticket: no answer of the root has one since the open of the file of a
    // chip went to the agent group (#187), so a variant of the root `Msg` of its old form shows it.
    let parts = parts_without_a_ticket();
    assert_eq!(parts["WasRead"], ["WasRead(Why::Tab)"]);
    assert_eq!(parts["Tick"], ["Tick"]);
    let file: syn::File = syn::parse_quote! {
        pub enum Msg {
            ChipOpened { session: usize, ticket: u64, label: String },
            Tick,
        }
    };
    let parts = parts_of(&file, &types_of_the_core());
    assert!(parts["ChipOpened"].is_empty(), "{parts:?}");
    assert_eq!(parts["Tick"], ["Tick"]);
}

// The reasons of the answers of `NAMED` that take a short reason.
const WHY_CHANGE: &str = "the end of a change that the core asked for: each is applied once";
const WHY_ONCE: &str = "asked once, at the start or by one key: no second request overtakes it";
const WHY_KEYED: &str =
    "matched by the key that it names: an answer for another key does not fill the field";
const WHY_INPUT: &str = "an input of the terminal or of the loop, not the answer of a request";

/// The answers of the runtime with no ticket, or the parts of them with none, each with the reason
/// why no older answer can take the place of a newer one, or as an exception to TICKET-2 that
/// waits for the user (`each_answer_of_the_runtime_has_a_ticket_or_a_reason`). The list stays in
/// alphabetical order.
const NAMED: [(&str, &str); 31] = [
    (
        "Agent",
        "the news of the message board: its source tells each change of the journal and of the posts in order, from one thread, and the journal worker sends the lines of the journal in their order and the answer of each ask with its ticket, which the board link takes only while it waits for it (TICKET-1); the answer about the checkouts of the forks to one action of the user: the root keeps the action by the ticket of its question, and it goes on or stops once (TICKET-1); and the answers to the chat inputs: the files of the repository for the suggestions, matched by the slot that they name, the file of a chip with the ticket of its open, which the chip window takes only while it waits for it (TICKET-1), and the files of a paste, asked once by the paste, which the held input waits for; and the news of the terminals: what is new in them and the screens that changed, the news of a service and not the answer of a request, and a program that did not start, the end of a change that the core asked for, applied once; and the news of the link: the light models on the machine and the check of the login of the light model, each asked once, at the start, and the answer of the light model to one question, matched by the question that it names, which the link keeps open until its answer comes; and the news of the jobs: the input of a recap, matched by the key that it names: an answer for another key does not fill the field; and the events of the agent, the news of a service and not the answer of a request, and a question that did not go to the agent, the end of a change that the core asked for, applied once; and the news of the source of the processes and the end of a stop: one thread scans after another, each scan is the whole state, and a refused stop is applied once; a line of the start or of a stop that did not go into the log of the agent: the log shows the first failure of a run, and no request waits for it (COMMAND-8); new background processes with their threads, a step of a test with no scan; and the open of the chat panel and the chat of an agent session that shows, steps of a test with no key, which no request waits for",
    ),
    ("Clipboard", WHY_ONCE),
    (
        "Code",
        "the news of the language servers, which the code group takes: the languages of a checkout, keyed by the checkout, and the events of one start of a server, which the core takes only from the start that runs; an answer carries the ticket of the client, which the `Latest` of its kind checks",
    ),
    (
        "Codex",
        "the answer of a question about the machine, the trust of the hooks of zendo in Codex or the font recipe: one check or record of the trust runs at a time, the check of the font recipe runs once, at the start (CMD-31), and the model applies an answer only while it waits for it (TICKET-1)",
    ),
    ("ConfigSet", WHY_CHANGE),
    (
        "Copies",
        "a copy that no tool of the clipboard took: the copies show the first failure of a run, and no request waits for it (COMMAND-8)",
    ),
    (
        "Docs",
        "the answers that the docs group takes: room for the text of the next save, which the editor takes while it keeps less; the answer of a source of annotations, with the ticket of its ask and the version of the text, which the editor takes only while it waits for it (TICKET-1, DOC-24); the answers of the large documents, each with the ticket of its request, which the owner of the document takes only while it waits for it (TICKET-1); the end of a command of a backup, the end of a change that the core asked for, applied once; the answer of the light model to the question of a backup about its lost changes, with the ticket of the question, which the backups take only while it waits for it (TICKET-1); and the facts of the files of a question of the tabs, with the ticket of the question, which the tabs take only while they wait for it (TICKET-1); the answers of the writes of a document: the end of a write and the end of the requests of a path, each applied once, and the file of a write that did not run, matched by the path that it names; the answers of the work: a diff of the delta pane or its failure, matched by the key of the input that it names, the text of the changes of the note, the answer of one press of the key, which adds its own text to the question once, and the text of a base, with the ticket of its read, which the work takes only while it waits for it (TICKET-1); the answers of the find panel: the file of its preview, with the ticket of its read, which the panel takes only while it waits for it (TICKET-1); the titles of files, which add to a cache with the path as its key, where the panel asks for a path once while it is open (`asked`): only an answer asked before a close and a new open can come after a newer one, with the title of the same file read a moment earlier; and what its worker found, an exception to TICKET-2 that waits for the user (S81-74): the panel takes the matches by the `seq` of its search and the files by the number of its open (TICKET-1), in fields that are not a `Latest`; the answers of the file tree: `project-structure.toml`, a whole state that the next one replaces, in the order of the lane, and the answer of a scan, an exception to TICKET-2 that waits for the user (S81-74): the tree takes a scan by its own `pending` and `watched` (TICKET-1), in fields that are not a `Latest`; the answers of the library: the documents of a load, the end of a load that failed, an open and the marks of the tree, each with the ticket of its request, which the library takes only while it waits for it (TICKET-1); what a look found, a whole state that the next one replaces, in the order of the lane, with the number of its look; the hash of a text, matched by the text that it names: a note of another text does not take the hash; the folders of a question and the changes of a worktree, matched by the folder and the worktree that they name; and the label of the sync of the notes, the news of a service; the answer of git for the base window: matched by the checkout and the name that it names, a list of branches by the ticket of the open of the window, and a fetch by the last choice of the user (TICKET-1); the open of a web address by the search of a link, the end of a change that the core asked for, applied once; and the one news that is a request of a test, not a fact of the runtime, a step of a test with no key: the message of a child of the group that the test driver sends, narrowed for each child to the requests that a test sends, with no text or line that a child saves, no path of a file that a delete, a rename or a move changes, and no news of the runtime, which no request waits for; the render of rows of the read view, the ask of annotations and the keep of a document as it is, which the core composes and which write nothing, keep a plain form",
    ),
    ("Drawn", WHY_INPUT),
    ("FileDone", WHY_CHANGE),
    ("Focus", WHY_INPUT),
    ("Frame", WHY_INPUT),
    ("Highlighted", WHY_KEYED),
    ("Key", WHY_INPUT),
    ("Keyboard", WHY_INPUT),
    (
        "Leaving",
        "an input of the loop, not the answer of a request: the way out at an error of its draw and the end of the writes of the exit; the quit and the end of the actions, steps of a test with no key, which no request waits for; what the steps of the quit decided is the answer of the root to the group, which only the root sends and the runtime cannot build",
    ),
    (
        "Look",
        "the answer of a look at the fonts, which one open of the theme picker asks for: a late older look read the same machine; and the end of a set of a font by the recipe, applied once",
    ),
    (
        "Mouse",
        "the short timer of a drag at the edge of the transcript, an input of the loop, and the answer of a read of the last frame: the loop does each read itself, in the order of the asks; and the focus of a pane, a step of a test with no click, which no request waits for",
    ),
    ("Paste", WHY_INPUT),
    ("Pointer", WHY_INPUT),
    (
        "Rekey",
        "the end of a write of the keys, applied once, and the answer of the light model, which the float takes only for the generation of its open question (REKEY-5)",
    ),
    ("Resize", WHY_INPUT),
    (
        "Sound",
        "the news of the player of the music, the news of a service and not the answer of a request; and a message of the attention, a step of a test: the driver tells the attention what the parts of the core tell it, and no request waits for it",
    ),
    ("StateLoaded", WHY_ONCE),
    (
        "Status",
        "a failure that the status bar shows: the end of a command that ended by a defect of zendo, applied once, the news of the source of the disk or of the tree that a watch does not start, told once, and the words of what the exit gave up, told once at its end; and a message that the status bar shows, a step of a test with no key, which no request waits for",
    ),
    (
        "Syntax",
        "asked once, at the start: the question takes the extensions only while the start waits for them (TICKET-1, SYNTAX-1); the news of the source of the plugin folder, which asks for a load (SYNTAX-5); and the end of a load, which changes nothing in the model",
    ),
    ("Tick", WHY_INPUT),
    ("Tips", WHY_ONCE),
    (
        "Version",
        "asked once, at the start: the check for a newer zendo",
    ),
    (
        "WasRead(Why::Tab)",
        "matched by the key that it names: it counts only while the active tab is its file",
    ),
    (
        "WatchLimit",
        "the news of the source of the tree: the limit of the watches stopped the watch; the question asks once in a run (FILES-104)",
    ),
    ("Wrote", WHY_CHANGE),
];

#[test]
fn each_answer_of_the_runtime_has_a_ticket_or_a_reason() {
    // TICKET-1, TICKET-2 (S81-74, S81-103): an answer that a newer request can overtake carries a
    // ticket, and its field takes only the latest one; each other answer of the runtime, or the
    // part of it with no ticket, is named in `NAMED` with the reason why no older answer can take
    // the place of a newer one, or as an exception to TICKET-2 that waits for the user.
    let parts = parts_without_a_ticket();
    let without: Vec<String> = answers_of_the_runtime()
        .iter()
        .flat_map(|name| {
            parts
                .get(name)
                .cloned()
                .unwrap_or_else(|| vec![name.clone()])
        })
        .collect();
    let listed: Vec<String> = NAMED.iter().map(|(name, _)| (*name).to_string()).collect();
    assert_eq!(
        without, listed,
        "an answer of the runtime with no ticket needs its reason in this list"
    );
}
