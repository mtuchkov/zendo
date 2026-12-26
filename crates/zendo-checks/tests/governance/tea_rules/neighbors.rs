//! COMP-2: a component names no type of its parent, of the root or of a sibling; the shared types
//! of base name no component. The paths of each file are read in its module (`paths`), and the
//! components come from the folders of the core and the groups of the pillars (`pillars`).

use super::{CORE, code, paths, pillars, sources};
use std::fs;
use std::path::{Path, PathBuf};

/// The lines of each component of `src/core` that name its parent, the root, or a sibling: the
/// parents (`jobs`, and each group, `crate::pillars`: the group of each pillar and `look` in
/// `screen`) and the modules of the root (`app`, `ui`, `work`) are not components; a parent stays
/// one when it is a child of a pillar (`jobs` in `agent`). The leaving group and the ending are
/// code of the root (`app::leaving_group`, `app::ending`, #363), which this check does not read;
/// the ending names no neighbour.
fn neighbors() -> Vec<(String, usize)> {
    let (files, components) = component_files();
    // The aliases of `src/core/mod.rs` (`pub use editor::read as reader`) name their component.
    let aliases = aliases();
    files
        .iter()
        .map(|path| {
            let text = fs::read_to_string(zendo_checks::at(path)).unwrap();
            // The component of a file is the one of its module: a file that a component includes
            // with `#[path]` is a part of it.
            let me = owner(path);
            (
                path.display().to_string(),
                paths::named(&text, &paths::module_of(path))
                    .iter()
                    .filter(|p| names_a_neighbor(&me, p, &components, &aliases))
                    .count(),
            )
        })
        .filter(|(_, n)| *n > 0)
        .collect()
}

/// The component of a file of `src/core`, by its module: a child of a pillar too.
fn owner(path: &Path) -> String {
    let module = paths::module_of(path);
    let names = module.get(2..).unwrap_or_default();
    pillars::component_in_core(names)
        .unwrap_or_default()
        .to_string()
}

/// The files of the components of `src/core`, and the names of the components.
fn component_files() -> (Vec<PathBuf>, Vec<String>) {
    let core = Path::new("src/core");
    let top: Vec<(PathBuf, String)> = code(&CORE)
        .into_iter()
        .filter(|(path, _)| {
            CORE.iter()
                .any(|folder| path.parent() == Some(Path::new(folder)))
        })
        .collect();
    let stem = |path: &Path| path.file_stem().unwrap().to_string_lossy().into_owned();
    let parents = ["mod", "jobs", "shared"];
    // A child of a group is its file and its folder in the folder of the group; a child that is a
    // group itself (`look` in `screen`) is a parent.
    let groups = pillars::children();
    let children: Vec<(String, String)> = groups
        .values()
        .flatten()
        .filter(|c| !parents.contains(&c.as_str()) && !groups.contains_key(*c))
        .map(|c| (pillars::module_of(c).join("/"), c.clone()))
        .collect();
    let components: Vec<String> = top
        .iter()
        .map(|(path, _)| stem(path))
        .filter(|s| !parents.contains(&s.as_str()))
        .chain(children.iter().map(|(_, c)| c.clone()))
        .collect();
    // A file in the folder of a component (`src/core/agent/terms_io/terminals.rs`) is a part of
    // it; a child of a pillar is its file and its folder in the folder of the pillar.
    let homes = components
        .iter()
        .filter(|c| !children.iter().any(|(_, kid)| kid == *c))
        .cloned()
        .chain(children.iter().map(|(home, _)| home.clone()));
    let inner: Vec<(PathBuf, String)> = homes
        .flat_map(|home| {
            let file = core.join(format!("{home}.rs"));
            let folder = core.join(&home);
            let own =
                zendo_checks::at(&file).is_file() && !top.iter().any(|(path, _)| path == &file);
            let own = if own {
                code(&[&file.display().to_string()])
            } else {
                Vec::new()
            };
            let inside = if zendo_checks::at(&folder).is_dir() {
                code(&[&folder.display().to_string()])
            } else {
                Vec::new()
            };
            own.into_iter().chain(inside)
        })
        .collect();
    let files: Vec<PathBuf> = top
        .into_iter()
        .chain(inner)
        .map(|(path, _)| path)
        .filter(|path| components.contains(&owner(path)))
        .collect();
    (files, components)
}

/// Whether the `path` that the component `me` names is its parent, the root, or a sibling, with
/// the `aliases` of `src/core/mod.rs`. A path into a child of a pillar, or of a group in it, names
/// the child; a path into a group elsewhere names the group, a parent.
fn names_a_neighbor(
    me: &str,
    path: &[String],
    components: &[String],
    aliases: &[(String, String)],
) -> bool {
    let part = |name: &str| {
        aliases
            .iter()
            .find(|(alias, _)| alias == name)
            .map_or(name.to_string(), |(_, of)| of.clone())
    };
    let first = path.get(2).map(|name| part(name)).into_iter();
    let names: Vec<String> = first.chain(path.iter().skip(3).cloned()).collect();
    let named = pillars::component_in_core(&names);
    let parent =
        |name: &str| ["app", "jobs"].contains(&name) || pillars::children().contains_key(name);
    match (path.get(1).map(String::as_str), named) {
        (Some("app"), _) => true,
        (Some("core"), Some(name)) => {
            parent(name)
                || (components.iter().any(|c| c == name)
                    && name != me
                    && !name.starts_with(&format!("{me}_")))
        }
        _ => false,
    }
}

/// The aliases of `src/core/mod.rs`: the alias, and the component that it names.
fn aliases() -> Vec<(String, String)> {
    let text = fs::read_to_string(zendo_checks::at("src/core/mod.rs")).unwrap();
    let alias = |line: &str| {
        let rest = line.trim().strip_prefix("pub use ")?.strip_suffix(';')?;
        let (path, name) = rest.split_once(" as ")?;
        Some((name.to_string(), path.split("::").next()?.to_string()))
    };
    text.lines().filter_map(alias).collect()
}

// COMP-2: the shared types name no component (ADR 0050: until the graph goes, then the compiler,
// since base is below the core).
#[test]
fn the_shared_types_name_no_component() {
    // COMP-2: what every component uses knows none of them, and nothing of the root: the files
    // of `core/shared.rs` of base and of its folder, with their `super` paths.
    let mut files = vec![PathBuf::from("crates/zendo-base/src/core/shared.rs")];
    sources(Path::new("crates/zendo-base/src/core/shared"), &mut files);
    let named: Vec<String> = files
        .iter()
        .flat_map(|path| {
            let text = fs::read_to_string(zendo_checks::at(path)).unwrap();
            let found = paths::named(&text, &paths::module_of(path))
                .into_iter()
                .filter(|p| {
                    p.get(1).is_some_and(|r| r == "app")
                        || (p.get(1).is_some_and(|r| r == "core")
                            && p.get(2).is_some_and(|c| c != "shared"))
                });
            found
                .map(|p| format!("{}: {}", path.display(), p.join("::")))
                .collect::<Vec<_>>()
        })
        .collect();
    assert!(
        named.is_empty(),
        "a shared type of the core names a part of the core: {named:#?}"
    );
}

// COMP-2: the check of the neighbors sees each child of a pillar as a component with its files,
// and a path into the group of its pillar as a path into its parent (#363).
#[test]
fn the_neighbors_of_a_child_of_a_pillar_are_checked() {
    let (files, components) = component_files();
    let model = Path::new("src/core/media/music/model.rs");
    assert!(
        ["attention", "music"]
            .iter()
            .all(|c| components.iter().any(|n| n == c)),
        "attention and music are components: {components:?}"
    );
    assert!(files.iter().any(|f| f == model), "the files hold {model:?}");
    assert_eq!(owner(model), "music");
    let path = |text: &str| text.split("::").map(str::to_string).collect::<Vec<_>>();
    let into = |p: &str| names_a_neighbor("music", &path(p), &components, &[]);
    assert!(into("crate::core::media::Msg"), "the group is the parent");
    assert!(
        into("crate::core::media::attention::Msg"),
        "the attention is a sibling"
    );
    assert!(
        !into("crate::core::media::music::Msg"),
        "the music is the music itself"
    );
}

// COMP-2 (#363): a visibility restricted to the group (`pub(in crate::core::docs)`) names no item,
// so it names no neighbour; a path in the code does.
#[test]
fn a_visibility_names_no_neighbor() {
    let text = "pub(in crate::core::docs) fn f() {}\npub(in crate::core::docs) struct S;\n\
                fn g() -> crate::core::docs::Msg { todo!() }\n";
    let module: Vec<String> = ["core", "docs", "tabs"].map(str::to_string).into();
    let found = paths::named(text, &module);
    assert_eq!(
        found,
        [["crate", "core", "docs", "Msg"].map(str::to_string)]
    );
}

// COMP-2 (#363): a group in a pillar (`look` in `screen`) is a parent, as before its move: no
// component, and each of its children (`fonts`, `picker`) is a component with its files; a path
// into a child names the child, a path into the group elsewhere names the parent.
#[test]
fn the_children_of_a_group_in_a_pillar_are_checked() {
    let (files, components) = component_files();
    assert!(
        !components.iter().any(|c| c == "look"),
        "the look is a parent: {components:?}"
    );
    assert!(
        ["fonts", "picker", "tips", "rekey"]
            .iter()
            .all(|c| components.iter().any(|n| n == c)),
        "the children of the look and of the pillar are components: {components:?}"
    );
    let fonts = Path::new("src/core/screen/look/fonts.rs");
    assert!(files.iter().any(|f| f == fonts), "the files hold {fonts:?}");
    assert!(
        !files
            .iter()
            .any(|f| f == Path::new("src/core/screen/look/mod.rs")),
        "no file of the group is checked as a component"
    );
    assert_eq!(owner(fonts), "fonts");
    let path = |text: &str| text.split("::").map(str::to_string).collect::<Vec<_>>();
    let into = |p: &str| names_a_neighbor("fonts", &path(p), &components, &[]);
    assert!(
        into("crate::core::screen::look::Msg"),
        "the look is the parent"
    );
    assert!(
        into("crate::core::screen::look::picker::Msg"),
        "the picker is a sibling"
    );
    assert!(
        into("crate::core::screen::tips::Msg"),
        "a child of the pillar is a component"
    );
    assert!(
        !into("crate::core::screen::look::fonts::Msg"),
        "the fonts are the fonts themselves"
    );
}

// COMP-2 (#363): a parent that is a child of a group of a pillar (`jobs` in `background_work` of
// `agent`) stays a parent, as before its move: no component, and a path into it from its child
// names the parent.
#[test]
fn a_parent_in_a_pillar_is_no_component() {
    let (files, components) = component_files();
    assert!(
        pillars::is_child("background_work", "jobs"),
        "the jobs are a child of the background work of the agent pillar"
    );
    assert!(
        !components.iter().any(|c| c == "jobs"),
        "the jobs are a parent: {components:?}"
    );
    let jobs = Path::new("src/core/agent/background_work/jobs");
    assert!(
        !files
            .iter()
            .any(|f| f.starts_with(jobs) || f == &jobs.with_extension("rs")),
        "no file of the jobs is checked as a component"
    );
    assert!(components.iter().any(|c| c == "recaps"), "{components:?}");
    let path = "crate::core::agent::background_work::jobs::Msg"
        .split("::")
        .map(str::to_string);
    assert!(
        names_a_neighbor("recaps", &path.collect::<Vec<_>>(), &components, &[]),
        "the jobs are the parent of the recaps"
    );
}

// COMP-2, the acceptance test of components.md: a component names no type of its parent or of a
// sibling. Strict: the key "component_neighbors" stays at 0 (ADR 0050).
#[test]
fn a_component_names_no_neighbor() {
    let found = neighbors();
    assert!(
        found.is_empty(),
        "`component_neighbors`: a component names a neighbour: {found:?}"
    );
}
