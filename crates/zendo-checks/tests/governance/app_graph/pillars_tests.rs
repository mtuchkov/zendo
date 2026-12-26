//! The tests of the pillars as the graph of the app sees them.
use super::{children, component_in, declared, module_in, module_of, of_the_core};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::{env, fs};
use zendo_test_support::test_folder;

// COMP-1: the graph names a child of a pillar by its module alone, so no two components of the
// core have one name: no child of a pillar is named as a module of `src/core` or as a child of
// another pillar.
#[test]
fn each_child_of_a_pillar_has_a_name_of_its_own() {
    let top: BTreeSet<String> = zendo_checks::app_folders("src/core")
        .iter()
        .flat_map(|core| fs::read_dir(zendo_checks::at(core)).unwrap().flatten())
        .filter_map(|e| Some(e.path().file_stem()?.to_string_lossy().into_owned()))
        .collect();
    let mut seen = BTreeSet::new();
    let twice: Vec<&String> = children()
        .values()
        .flatten()
        .filter(|child| top.contains(*child) || !seen.insert(*child))
        .collect();
    assert!(
        twice.is_empty(),
        "these children of a pillar have the name of another module of the core: {twice:?}"
    );
}

// COMP-1: a module that the `mod.rs` of a pillar declares with `pub` or a restricted visibility
// other than `self` is a component of its own, `pub(in crate::core::<pillar>)` too (the
// convention); a module with no visibility or with `pub(self)`, and a module of the unit tests,
// are not.
#[test]
fn a_visible_module_of_a_pillar_is_a_component() {
    let text = "pub mod a;\npub(crate) mod b;\npub(super) mod c;\npub(in crate::core) mod d;\n\
                pub(in crate::core::p) mod g;\n\
                pub(self) mod e;\nmod f;\n#[cfg(test)]\npub mod tests;\n";
    let found = declared(&syn::parse_file(text).unwrap());
    let want: BTreeSet<String> = ["a", "b", "c", "d", "g"].map(str::to_string).into();
    assert_eq!(found, want);
}

// COMP-1: the media pillar has its two children (the move of #363 keeps them components).
#[test]
fn the_media_pillar_has_the_attention_and_the_music() {
    let want: BTreeSet<String> = ["attention", "music"].map(str::to_string).into();
    assert_eq!(children().get("media"), Some(&want));
}

// COMP-1 (#363): each of the four questions of the Machine setup pillar is a child of the pillar, a
// component of its own.
#[test]
fn the_machine_pillar_has_its_four_questions() {
    let want: BTreeSet<String> = ["codex_trust", "syntax_ask", "version", "watch_limit"]
        .map(str::to_string)
        .into();
    assert_eq!(children().get("machine"), Some(&want));
    assert_eq!(module_of("version"), ["machine", "version"]);
}

// COMP-1 (#363): a child of a pillar with a folder that has a `mod.rs` is a group too: the look
// group of Screen and input keeps the font list and the theme picker as its children, and each
// of the nine modules of the pillar is a child of the pillar.
#[test]
fn a_group_in_a_pillar_has_children_of_its_own() {
    let screen: BTreeSet<String> = [
        "copies", "help", "key_seq", "look", "pointer", "rekey", "side", "status", "tips",
    ]
    .map(str::to_string)
    .into();
    assert_eq!(children().get("screen"), Some(&screen));
    let look: BTreeSet<String> = ["fonts", "picker"].map(str::to_string).into();
    assert_eq!(children().get("look"), Some(&look));
    assert_eq!(module_of("fonts"), ["screen", "look", "fonts"]);
    assert_eq!(module_of("look"), ["screen", "look"]);
    assert_eq!(module_of("screen"), ["screen"]);
}

// COMP-1: the component of a module goes down the groups while each next name is a child of the
// group: a child of a group in a pillar is its own component, a part of a group is the group.
#[test]
fn a_child_of_a_group_in_a_pillar_is_its_component() {
    let set = |names: &[&str]| names.iter().map(|n| n.to_string()).collect::<BTreeSet<_>>();
    let groups = BTreeMap::from([
        ("p".to_string(), set(&["g", "c"])),
        ("g".to_string(), set(&["k"])),
    ]);
    let of = |path: &str| {
        let names: Vec<String> = path.split("::").map(str::to_string).collect();
        component_in(&groups, &names).map(str::to_string)
    };
    assert_eq!(of("p::g::k::x").as_deref(), Some("k"));
    assert_eq!(of("p::g::k").as_deref(), Some("k"));
    assert_eq!(of("p::g").as_deref(), Some("g"));
    assert_eq!(of("p::g::part").as_deref(), Some("g"));
    assert_eq!(
        of("p::c::k").as_deref(),
        Some("c"),
        "k is a child of g, not of c"
    );
    assert_eq!(of("p::part").as_deref(), Some("p"));
    assert_eq!(of("q::k").as_deref(), Some("q"));
    assert_eq!(component_in(&groups, &[]), None);
    assert_eq!(module_in(&groups, "k"), ["p", "g", "k"]);
    assert_eq!(module_in(&groups, "c"), ["p", "c"]);
    assert_eq!(module_in(&groups, "p"), ["p"]);
}

/// A folder of its own for a fixture core of the test `name`, empty.
fn fixture_core(name: &str) -> PathBuf {
    let core = test_folder::own(
        env::temp_dir().join(format!("zendo-pillars-{name}-{}", test_folder::tag())),
    );
    let _ = fs::remove_dir_all(&core);
    core
}

/// A model: a type with an `update` (MODEL-1).
const MODEL: &str = "pub struct H;\nimpl H { pub fn update(&mut self) {} }\n";

/// Writes each file of `files` under `core`, with its folders. An empty file gets a model, and so
/// does a module that a file declares and that has no file yet, so that a visible module of a
/// group is a child component (`kids_of`).
fn write_all(core: &Path, files: &[(&str, &str)]) {
    for (name, text) in files {
        let path = core.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, if text.is_empty() { MODEL } else { text }).unwrap();
    }
    for (name, text) in files {
        let path = core.join(name);
        let dir = if path.ends_with("mod.rs") {
            path.parent().unwrap().to_path_buf()
        } else {
            path.with_extension("")
        };
        let tree = syn::parse_file(text).unwrap();
        let declared = declared(&tree).into_iter().chain(super::parts(&tree));
        let missing: Vec<String> = declared
            .filter(|m| {
                !zendo_checks::at(dir.join(format!("{m}.rs"))).is_file()
                    && !zendo_checks::at(dir.join(m).join("mod.rs")).is_file()
            })
            .collect();
        for m in missing {
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join(format!("{m}.rs")), MODEL).unwrap();
        }
    }
}

// COMP-1 (#363): the layout does not make a group: a child in the `x.rs` + `x/` layout whose
// visible modules define a model is a group as one in `x/mod.rs` is, and these modules are its
// children (the chat input, the jumps of the code, the library and the tabs).
#[test]
fn a_child_in_the_flat_layout_with_models_is_a_group() {
    let kids = |g: &str| children().get(g).cloned().unwrap_or_default();
    let want = |names: &[&str]| names.iter().map(|n| n.to_string()).collect::<BTreeSet<_>>();
    assert!(want(&["composer"]).is_subset(&kids("chat_input")));
    assert!(want(&["comments", "hover", "occ"]).is_subset(&kids("nav")));
    assert!(want(&["peek"]).is_subset(&kids("library")));
    assert!(want(&["whose"]).is_subset(&kids("tabs")));
    assert_eq!(module_of("peek"), ["docs", "navigation", "library", "peek"]);
}

// COMP-1 (#363): in either layout, a visible module of a group that defines a model is a child
// component, also one whose `update` sits in another file of the group; a visible module with no
// model is a part, and so is a private module with a model. A child with a folder is a group only
// when it has children of its own.
#[test]
fn the_group_rule_is_the_same_in_both_layouts() {
    let core = fixture_core("flat");
    let model = MODEL;
    write_all(
        &core,
        &[
            (
                "p/mod.rs",
                "pub(super) mod f;\npub(super) mod g;\npub(super) mod lone;\n",
            ),
            (
                "p/f.rs",
                "pub(super) mod k;\npub(super) mod m;\npub(super) mod n;\npub(super) mod plain;\n\
                 mod m_msg;\nmod part;\nimpl n::N { pub fn update(&mut self) {} }\n",
            ),
            ("p/f/k.rs", model),
            ("p/f/m.rs", "pub struct M;\n"),
            ("p/f/n.rs", "pub struct N;\n"),
            (
                "p/f/m_msg.rs",
                "impl super::m::M { pub fn update(&mut self) {} }\n",
            ),
            ("p/f/plain.rs", "pub struct P;\n"),
            (
                "p/f/part.rs",
                "pub struct Q;\nimpl Q { pub fn update(&mut self) {} }\n",
            ),
            ("p/g/mod.rs", "pub(super) mod k2;\n"),
            ("p/g/k2.rs", model),
            (
                "p/lone.rs",
                "mod inner;\npub struct L;\nimpl L { pub fn update(&mut self) {} }\n",
            ),
            ("p/lone/inner.rs", "pub struct I;\n"),
        ],
    );
    let groups = of_the_core(&core);
    let _ = fs::remove_dir_all(&core);
    let set = |names: &[&str]| names.iter().map(|n| n.to_string()).collect::<BTreeSet<_>>();
    let want = BTreeMap::from([
        ("f".to_string(), set(&["k", "m", "n"])),
        ("g".to_string(), set(&["k2"])),
        ("p".to_string(), set(&["f", "g", "lone"])),
    ]);
    assert_eq!(groups, Ok(want));
}

// COMP-1: the groups are named by their module alone, so two groups with one name, or a child with
// the name of its group or of a group above it, fail with a message that names them.
#[test]
fn the_names_of_the_groups_are_their_own() {
    let core = fixture_core("names");
    write_all(
        &core,
        &[
            ("p/mod.rs", "pub(super) mod g;\n"),
            ("p/g/mod.rs", "pub(super) mod x;\n"),
            ("q/mod.rs", "pub(super) mod g;\n"),
            ("q/g/mod.rs", "pub(super) mod y;\n"),
        ],
    );
    let twice = of_the_core(&core).expect_err("two groups `g`");
    write_all(&core, &[("q/g/mod.rs", "pub(super) mod q;\n")]);
    fs::remove_dir_all(core.join("p")).unwrap();
    let above = of_the_core(&core).expect_err("the child `q` under the pillar `q`");
    write_all(&core, &[("q/g/mod.rs", "pub(super) mod g;\n")]);
    let own = of_the_core(&core).expect_err("the child `g` of the group `g`");
    write_all(&core, &[("q/g/mod.rs", "pub(super) mod y;\n")]);
    let fine = of_the_core(&core);
    let _ = fs::remove_dir_all(&core);
    assert!(twice.contains("two groups have the name `g`"), "{twice}");
    assert!(above.contains("child `q`"), "{above}");
    assert!(own.contains("child `g`"), "{own}");
    assert!(fine.is_ok(), "{fine:?}");
}

// COMP-1: a name is a child of one group only, no child has the name of a module of the root of
// `src/core` that is no pillar (`app`, a private `version`, a nested group `look` of `p` beside the
// root's `look`), and the name of a group is a child only in the
// folder of its parent: a child of `p` named as the pillar `q`, a child of two groups, and two
// pillars that name each other as children fail, so `module_in` cannot loop.
#[test]
fn a_name_is_a_child_of_one_group_only() {
    let core = fixture_core("children");
    write_all(
        &core,
        &[
            ("p/mod.rs", "pub(super) mod q;\n"),
            ("p/q.rs", ""),
            ("q/mod.rs", "pub(super) mod x;\n"),
            ("q/x.rs", ""),
        ],
    );
    let pillar = of_the_core(&core).expect_err("the child `q` of `p` names the pillar `q`");
    write_all(
        &core,
        &[("q/mod.rs", "pub(super) mod p;\n"), ("q/p.rs", "")],
    );
    let cross = of_the_core(&core).expect_err("`p` and `q` name each other");
    write_all(
        &core,
        &[
            ("p/mod.rs", "pub(super) mod x;\n"),
            ("p/x.rs", ""),
            ("q/mod.rs", "pub(super) mod x;\n"),
        ],
    );
    let two = of_the_core(&core).expect_err("`x` is a child of `p` and of `q`");
    write_all(
        &core,
        &[
            (
                "mod.rs",
                "pub mod app;\npub mod look;\npub mod p;\npub mod q;\nmod version;\n",
            ),
            ("look.rs", ""),
            ("app/mod.rs", ""),
            ("version.rs", ""),
            ("p/mod.rs", "pub(super) mod app;\npub(super) mod version;\n"),
            ("p/app.rs", ""),
            ("p/version.rs", ""),
        ],
    );
    let root = of_the_core(&core).expect_err("the children `app` and `version` of `p`");
    write_all(&core, &[("p/mod.rs", "pub(super) mod version;\n")]);
    let file = of_the_core(&core).expect_err("the private child `version` of `p`");
    write_all(
        &core,
        &[
            ("p/mod.rs", "pub(super) mod look;\n"),
            ("p/look/mod.rs", ""),
        ],
    );
    let group = of_the_core(&core).expect_err("the group `look` of `p`");
    let _ = fs::remove_dir_all(&core);
    assert!(pillar.contains("child `q`"), "{pillar}");
    assert!(cross.contains("child `"), "{cross}");
    assert!(
        two.contains("`x` is a child of more than one group"),
        "{two}"
    );
    assert!(root.contains("module of the root"), "{root}");
    assert!(
        file.contains("child `version`") && file.contains("module of the root"),
        "{file}"
    );
    assert!(
        group.contains("child `look`") && group.contains("module of the root"),
        "{group}"
    );
}
