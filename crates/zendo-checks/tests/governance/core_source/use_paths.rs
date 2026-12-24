//! The `use` items of a text as one line for each path that they bring, so that a mark of IO
//! such as `std::process` is found in a group too: `use std::{env, process};` is
//! `use std::env;` and `use std::process;` (CORE-1, issue #304).

use syn::visit::Visit;

/// The paths of the `use` items of a file, as `a::b::c`; a glob is `a::b::*`, and `self` the
/// path before it.
#[derive(Default)]
struct Paths(Vec<String>);

impl Paths {
    fn tree(&mut self, prefix: &mut Vec<String>, tree: &syn::UseTree) {
        let at = |prefix: &[String], name: &syn::Ident| {
            let own = name == "self";
            prefix
                .iter()
                .cloned()
                .chain((!own).then(|| name.to_string()))
                .collect::<Vec<_>>()
                .join("::")
        };
        match tree {
            syn::UseTree::Path(p) => {
                prefix.push(p.ident.to_string());
                self.tree(prefix, &p.tree);
                prefix.pop();
            }
            syn::UseTree::Name(n) => self.0.push(at(prefix, &n.ident)),
            syn::UseTree::Rename(r) => self.0.push(at(prefix, &r.ident)),
            syn::UseTree::Glob(_) => self.0.push(format!("{}::*", prefix.join("::"))),
            syn::UseTree::Group(g) => g.items.iter().for_each(|item| self.tree(prefix, item)),
        }
    }
}

impl<'ast> Visit<'ast> for Paths {
    fn visit_item_use(&mut self, item: &'ast syn::ItemUse) {
        self.tree(&mut Vec::new(), &item.tree);
    }
}

/// `text` with one line `use <path>;` after it for each path of its `use` items; a text that
/// does not parse stays as it is.
pub fn expanded(text: &str) -> String {
    let Ok(file) = syn::parse_file(text) else {
        return text.to_string();
    };
    let mut paths = Paths::default();
    paths.visit_file(&file);
    let lines: String = paths
        .0
        .iter()
        .map(|path| format!("\nuse {path};"))
        .collect();
    format!("{text}{lines}")
}

// CORE-1, issue #304: each path of a `use` is a line of its own: in a group, in a function and
// under a new name.
#[test]
fn each_path_of_a_use_is_a_line() {
    let text = "use std::{env, process as p};\nfn f() {\n    use std::{fs::{self, File}};\n}\n";
    let all = expanded(text);
    let lines: Vec<&str> = all
        .lines()
        .skip(4)
        .filter(|line| !line.is_empty())
        .collect();
    assert_eq!(
        lines,
        [
            "use std::env;",
            "use std::process;",
            "use std::fs;",
            "use std::fs::File;"
        ]
    );
}
