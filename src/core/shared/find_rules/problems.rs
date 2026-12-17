//! The errors of the table `[find]` as the user wrote it (CMD-17, PROFILE-15).

use globset::GlobBuilder;

/// The keys of `[find]` that a find document names (find-code.md, find-sort.md, find-pages.md).
const KEYS: [&str; 8] = [
    "exclude",
    "notes",
    "docs",
    "code",
    "sort",
    "rank_by_path",
    "rank_by_text",
    "page",
];

/// The errors of the table `[find]` as the user wrote it: each part with an error and each glob that
/// does not compile, named; zendo reads the rest (CMD-17, PROFILE-15).
pub fn problems(v: &toml::Value) -> Vec<String> {
    let Some(table) = v.as_table() else {
        return vec!["find is a table, [find]".into()];
    };
    let mut out: Vec<String> = table
        .keys()
        .filter(|k| !KEYS.contains(&k.as_str()))
        .map(|k| format!("find.{k} is no setting of the find panel: zendo does not use it"))
        .collect();
    out.extend(
        table
            .get("exclude")
            .map(|r| rule_problems("find.exclude", r))
            .unwrap_or_default(),
    );
    out.extend(
        table
            .get("sort")
            .filter(|v| !matches!(v.as_str(), Some("rank" | "dir")))
            .map(|_| "find.sort is \"rank\" or \"dir\", so zendo sorts by rank".to_string()),
    );
    for key in ["rank_by_path", "rank_by_text", "page"] {
        let bad = table
            .get(key)
            .filter(|v| v.as_integer().is_none_or(|n| n < 1));
        out.extend(
            bad.map(|_| format!("find.{key} is a number of 1 or more, so zendo takes its default")),
        );
    }
    out.extend(
        ["notes", "docs", "code"]
            .into_iter()
            .filter_map(|mode| Some((mode, table.get(mode)?)))
            .flat_map(|(mode, m)| mode_problems(mode, m)),
    );
    out
}

/// The errors of the table of one mode: its keys other than `include` and `exclude`, and the errors
/// of each of those two rules.
fn mode_problems(mode: &str, m: &toml::Value) -> Vec<String> {
    let Some(m) = m.as_table() else {
        return vec![format!(
            "find.{mode} is a table, [find.{mode}], so zendo skips it"
        )];
    };
    let unknown = m
        .keys()
        .filter(|k| !["include", "exclude"].contains(&k.as_str()))
        .map(|k| format!("find.{mode}.{k} is no rule of a mode: zendo does not use it"));
    let rules = ["include", "exclude"]
        .into_iter()
        .filter_map(|part| Some((part, m.get(part)?)))
        .flat_map(|(part, r)| rule_problems(&format!("find.{mode}.{part}"), r));
    unknown.chain(rules).collect()
}

/// The errors of one rule: a table of the lists `ext` and `glob` of texts, each glob a pattern.
fn rule_problems(name: &str, v: &toml::Value) -> Vec<String> {
    let Some(rule) = v.as_table() else {
        return vec![format!(
            "{name} is a table {{ ext = [...], glob = [...] }}, so zendo skips it"
        )];
    };
    let list = |k: &str| {
        rule.get(k).map(|l| {
            l.as_array()
                .filter(|a| a.iter().all(toml::Value::is_str))
                .ok_or(format!("{name}.{k} is a list of texts, so zendo skips it"))
        })
    };
    let mut out: Vec<String> = rule
        .keys()
        .filter(|k| !["ext", "glob"].contains(&k.as_str()))
        .map(|k| format!("{name}.{k} is no part of a rule: zendo does not use it"))
        .collect();
    out.extend(
        ["ext", "glob"]
            .iter()
            .filter_map(|k| list(k).and_then(Result::err)),
    );
    let globs = list("glob")
        .and_then(Result::ok)
        .into_iter()
        .flatten()
        .filter_map(toml::Value::as_str);
    out.extend(globs.filter_map(|g| {
        GlobBuilder::new(g)
            .build()
            .err()
            .map(|e| format!("{name}.glob: {g} is no glob ({e}), so zendo skips it"))
    }));
    out
}
