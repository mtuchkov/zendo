//! The tests of the pillars as the checks of the components see them.
use super::{children, declared, hidden_components};
use std::collections::BTreeSet;
use std::path::Path;
use std::{env, fs};
use zendo::runtime::test_folder;

// COMP-1: the checks name a child of a pillar by its module alone, so no two components of the
// core have one name: no child of a pillar is named as a module of `src/core` or as a child of
// another pillar.
#[test]
fn each_child_of_a_pillar_has_a_name_of_its_own() {
    let top: BTreeSet<String> = fs::read_dir("src/core")
        .unwrap()
        .flatten()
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

// COMP-1, COMP-2: the `mod.rs` of a pillar declares each child component
// `pub(in crate::core::<pillar>)` or wider: a module with no visibility or with `pub(self)` that
// defines a model would be a part of the group, and no check would see it as a component.
#[test]
fn a_pillar_declares_each_component_visibly() {
    let hidden = hidden_components(Path::new("src/core"));
    assert!(
        hidden.is_empty(),
        "these modules of a pillar define a model and have no visibility or `pub(self)`, so the \
         checks take them as a part of the group of the pillar: declare each \
         `pub(in crate::core::<pillar>) mod`, or wider where code outside the pillar names it \
         (tests/governance/pillars.rs):\n{hidden:#?}"
    );
}

// COMP-1: the media pillar has its two children (the move of #363 keeps them components).
#[test]
fn the_media_pillar_has_the_attention_and_the_music() {
    let want: BTreeSet<String> = ["attention", "music"].map(str::to_string).into();
    assert_eq!(children().get("media"), Some(&want));
}

// COMP-1: the guard of the convention finds a private module of a pillar that defines a model, and
// passes a private part of the group that only changes the model of the group.
#[test]
fn a_private_module_with_a_model_fails_the_guard() {
    let core = test_folder::own(
        env::temp_dir().join(format!("zendo-pillars-hidden-{}", test_folder::tag())),
    );
    let _ = fs::remove_dir_all(&core);
    let pillar = core.join("p");
    fs::create_dir_all(&pillar).unwrap();
    let files = [
        ("mod.rs", "mod hidden;\nmod part;\npub(super) mod shown;\n"),
        (
            "hidden.rs",
            "pub struct H;\nimpl H { pub fn update(&mut self) {} }\n",
        ),
        ("part.rs", "pub(super) fn update(group: &mut super::G) {}\n"),
        (
            "shown.rs",
            "pub struct S;\nimpl S { pub fn update(&mut self) {} }\n",
        ),
    ];
    for (name, text) in files {
        fs::write(pillar.join(name), text).unwrap();
    }
    let found = hidden_components(&core);
    let _ = fs::remove_dir_all(&core);
    assert_eq!(
        found,
        [format!("{}: mod hidden", pillar.join("mod.rs").display())]
    );
}
