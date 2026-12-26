//! The names that the `use` items of a file of the app bring, with their paths from `crate`, as the
//! graph of the app reads them (ADR 0040). They hold no rule of the core (ADR 0050).

/// The names that the `use` items of a file bring, each with its path from `crate`, with no
/// `crate`; a name of another crate (`std`, `ratatui`) has none; a glob is the name `*` with its
/// module.
pub(crate) fn uses_of(file: &syn::File, module: &[String]) -> Vec<(String, Option<Vec<String>>)> {
    fn tree(prefix: &[String], tree: &syn::UseTree, out: &mut Vec<(String, Vec<String>)>) {
        let at = |name: &syn::Ident| {
            prefix
                .iter()
                .cloned()
                .chain([name.to_string()])
                .collect::<Vec<_>>()
        };
        match tree {
            syn::UseTree::Path(p) => tree_of(&at(&p.ident), &p.tree, out),
            syn::UseTree::Name(n) if n.ident == "self" => {
                out.push((prefix.last().cloned().unwrap_or_default(), prefix.to_vec()))
            }
            syn::UseTree::Name(n) => out.push((n.ident.to_string(), at(&n.ident))),
            syn::UseTree::Rename(r) => out.push((r.rename.to_string(), at(&r.ident))),
            // A glob: the name `*` with its module.
            syn::UseTree::Glob(_) => out.push(("*".to_string(), prefix.to_vec())),
            syn::UseTree::Group(g) => g.items.iter().for_each(|item| tree_of(prefix, item, out)),
        }
    }
    fn tree_of(prefix: &[String], t: &syn::UseTree, out: &mut Vec<(String, Vec<String>)>) {
        tree(prefix, t, out);
    }
    let mut found = Vec::new();
    file.items.iter().for_each(|item| {
        if let syn::Item::Use(u) = item {
            tree(&[], &u.tree, &mut found)
        }
    });
    found
        .into_iter()
        .map(|(name, path)| (name, from_crate(&path, module)))
        .collect()
}

/// `path` from `crate`, with no `crate`, resolved from the module `module`; none for a path of
/// another crate.
fn from_crate(path: &[String], module: &[String]) -> Option<Vec<String>> {
    match path.first().map(String::as_str)? {
        "crate" => Some(path[1..].to_vec()),
        "self" => Some(module.iter().chain(&path[1..]).cloned().collect()),
        "super" => {
            let up = path.iter().take_while(|part| *part == "super").count();
            Some(
                module[..module.len().saturating_sub(up)]
                    .iter()
                    .chain(&path[up..])
                    .cloned()
                    .collect(),
            )
        }
        _ => None,
    }
}
