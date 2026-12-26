//! The `use` items that the short paths need: a new item for the names of one module, or the
//! names added to a private `use` item of the scope that names that module already.

use std::collections::{BTreeMap, BTreeSet};

use super::plan::Import;
use super::scan::{Insert, Scan};
use super::text::Edit;

/// The condition of a `use` that paths with the conditions `gates` need: none when one path has
/// no condition, else each condition, all of whose parts hold.
fn condition(gates: &BTreeSet<Vec<String>>) -> Option<String> {
    let all = |gate: &Vec<String>| {
        if gate.len() == 1 {
            gate[0].clone()
        } else {
            format!("all({})", gate.join(", "))
        }
    };
    if gates.iter().any(Vec::is_empty) {
        return None;
    }
    let each: Vec<String> = gates.iter().map(all).collect();
    Some(if each.len() == 1 {
        each[0].clone()
    } else {
        format!("any({})", each.join(", "))
    })
}

/// `use <prefix>::<entries>;`.
fn line(prefix: &[String], entries: &BTreeSet<String>) -> String {
    let list: Vec<&str> = entries.iter().map(String::as_str).collect();
    match &list[..] {
        [one] => format!("use {}::{one};", prefix.join("::")),
        _ => format!("use {}::{{{}}};", prefix.join("::"), list.join(", ")),
    }
}

/// The edits that add the `imports` to the scopes of `scan`.
pub fn edits(scan: &Scan, imports: Vec<Import>) -> Vec<Edit> {
    type Key = (usize, Option<String>, Vec<String>);
    let mut groups: BTreeMap<Key, BTreeSet<String>> = BTreeMap::new();
    for import in imports {
        let (prefix, last) = import.path.split_at(import.path.len() - 1);
        let entry = if last[0] == import.name {
            import.name
        } else {
            format!("{} as {}", last[0], import.name)
        };
        groups
            .entry((import.scope, condition(&import.gates), prefix.to_vec()))
            .or_default()
            .insert(entry);
    }
    let mut edits = Vec::new();
    let mut lines: BTreeMap<usize, Vec<String>> = BTreeMap::new();
    let mut merged = BTreeSet::new();
    for ((scope, gate, prefix), entries) in groups {
        let flat = scan.scopes[scope].flat.iter().enumerate().find(|(at, f)| {
            gate.is_none() && f.prefix == prefix && !merged.contains(&(scope, *at))
        });
        if let Some((at, flat)) = flat {
            merged.insert((scope, at));
            let all = flat.entries.iter().cloned().chain(entries).collect();
            edits.push(Edit {
                from: flat.from,
                to: flat.to,
                with: line(&prefix, &all),
            });
            continue;
        }
        let text = line(&prefix, &entries);
        let text = gate.map_or(text.clone(), |gate| format!("#[cfg({gate})]\n{text}"));
        lines.entry(scope).or_default().push(text);
    }
    for (scope, lines) in lines {
        let at = scan.scopes[scope]
            .at
            .as_ref()
            .expect("a scope with paths has an item");
        let indented = |indent: &str| {
            lines
                .iter()
                .flat_map(|l| l.lines())
                .map(|l| format!("{indent}{l}"))
                .collect::<Vec<_>>()
        };
        edits.push(match at {
            Insert::After(at, indent) => Edit {
                from: *at,
                to: *at,
                with: indented(indent).iter().map(|l| format!("\n{l}")).collect(),
            },
            Insert::Before(at, indent) => Edit {
                from: *at,
                to: *at,
                with: format!("{}\n\n", indented(indent).join("\n")),
            },
        });
    }
    edits
}
