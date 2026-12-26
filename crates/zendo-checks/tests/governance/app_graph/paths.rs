//! The module of a file of the app, from `crate`, as the graph of the app reads it (ADR 0040).
use std::path::{Path, PathBuf};
use std::{fs, iter};

use super::members;

/// The module of a file of the app: `src/core/docs/editor/read.rs` is
/// `crate::core::docs::editor::read`, a file that a sibling includes with `#[path]` is the
/// module that the sibling declares (`editor/geometry_make.rs` is
/// `crate::core::docs::editor::geometry::make`), and `lib.rs` is `crate`. A file of a crate of
/// the app in `crates/` is below the module of its crate (`app_graph::members`):
/// `crates/zendo-tea-demo/src/core/ui.rs` is `crate::tea_demo::core::ui`.
pub fn module_of(file: &Path) -> Vec<String> {
    if let Some((includer, name)) = included_by(file) {
        return module_of(&includer)
            .into_iter()
            .chain(iter::once(name))
            .collect();
    }
    let member = members::member_of(file);
    let folder = member.map_or("src", |member| member.src);
    let rest = file.strip_prefix(folder).unwrap().with_extension("");
    let root = rest == Path::new("lib");
    iter::once("crate".to_string())
        .chain(member.map(|member| member.module.to_string()))
        .filter(|part| !part.is_empty())
        .chain(rest.iter().map(|part| part.to_string_lossy().into_owned()))
        .filter(|part| part != "mod" && !(root && part == "lib"))
        .collect()
}

/// The sibling file that includes `file` with `#[path = "<name>"]`, and the name of the module
/// that it declares there.
fn included_by(file: &Path) -> Option<(PathBuf, String)> {
    let (dir, name) = (
        file.parent()?,
        file.file_name()?.to_string_lossy().into_owned(),
    );
    let mark = format!("#[path = \"{name}\"]");
    let siblings = fs::read_dir(zendo_checks::at(dir))
        .ok()?
        .flatten()
        .map(|entry| dir.join(entry.file_name()))
        .filter(|path| path != file && path.extension().is_some_and(|x| x == "rs"));
    siblings.into_iter().find_map(|sibling| {
        let text = fs::read_to_string(zendo_checks::at(&sibling)).ok()?;
        let after = &text[text.find(&mark)? + mark.len()..];
        let line = after.lines().map(str::trim).find(|line| !line.is_empty())?;
        let module = line
            .split("mod ")
            .nth(1)?
            .trim_end_matches(';')
            .trim()
            .to_string();
        Some((sibling, module))
    })
}
