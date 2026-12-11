//! The rules of `[find]` in the settings (docs/zendo/find-code.md): `exclude` for every mode, and
//! `include` and `exclude` for each of Notes, Docs and Code, each a list of extensions and of globs.
use globset::{GlobBuilder, GlobSet, GlobSetBuilder};
use serde::{Deserialize, Deserializer, Serialize};

/// A part of `[find]` with an error costs only itself: it reads as empty, and the other rules stay
/// (CMD-17).
fn lenient<'de, D: Deserializer<'de>, T: serde::de::DeserializeOwned + Default>(d: D) -> Result<T, D::Error> {
    Ok(toml::Value::deserialize(d).ok().and_then(|v| v.try_into().ok()).unwrap_or_default())
}

/// The table `[find]` of the settings.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct FindConfig {
    /// The files that are in no mode (FIND-52).
    #[serde(default, deserialize_with = "lenient", skip_serializing_if = "Rule::is_empty")]
    pub exclude: Rule,
    #[serde(default, deserialize_with = "lenient", skip_serializing_if = "ModeRules::is_empty")]
    pub notes: ModeRules,
    #[serde(default, deserialize_with = "lenient", skip_serializing_if = "ModeRules::is_empty")]
    pub docs: ModeRules,
    #[serde(default, deserialize_with = "lenient", skip_serializing_if = "ModeRules::is_empty")]
    pub code: ModeRules,
}

/// The rules of one mode (FIND-51).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ModeRules {
    #[serde(default, deserialize_with = "lenient", skip_serializing_if = "Rule::is_empty")]
    pub include: Rule,
    #[serde(default, deserialize_with = "lenient", skip_serializing_if = "Rule::is_empty")]
    pub exclude: Rule,
}

impl ModeRules {
    fn is_empty(&self) -> bool {
        self.include.is_empty() && self.exclude.is_empty()
    }
}

/// A rule: file extensions without the dot, and globs from the root of the repository.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Rule {
    #[serde(default, deserialize_with = "lenient", skip_serializing_if = "Vec::is_empty")]
    pub ext: Vec<String>,
    #[serde(default, deserialize_with = "lenient", skip_serializing_if = "Vec::is_empty")]
    pub glob: Vec<String>,
}

impl Rule {
    fn is_empty(&self) -> bool {
        self.ext.is_empty() && self.glob.is_empty()
    }
}

/// A rule, ready to match a path from the root of the repository.
#[derive(Clone, Debug, Default)]
struct Matcher {
    ext: Vec<String>,
    globs: GlobSet,
}

impl Matcher {
    /// A glob that does not compile costs only itself (CMD-17).
    fn of(rule: &Rule) -> Self {
        let mut globs = GlobSetBuilder::new();
        rule.glob.iter().filter_map(|g| GlobBuilder::new(g).literal_separator(true).build().ok()).for_each(|g| {
            globs.add(g);
        });
        Self { ext: rule.ext.iter().map(|e| e.trim_start_matches('.').to_lowercase()).collect(), globs: globs.build().unwrap_or_default() }
    }

    /// An `ext` matches the whole name or an end of it after a `.`, as the extensions of a syntax
    /// do; a glob the whole path (FIND-56).
    fn matches(&self, file: &File) -> bool {
        let ends = file.name.match_indices('.').map(|(i, _)| &file.name[i + 1..]);
        let by_ext = !self.ext.is_empty() && std::iter::once(file.name.as_str()).chain(ends).any(|end| self.ext.iter().any(|e| e == end));
        by_ext || self.globs.is_match(file.shown)
    }
}

/// A file as the rules match it: its path from the root, and its name in lower case.
struct File<'a> {
    shown: &'a str,
    name: String,
}

impl<'a> File<'a> {
    fn of(shown: &'a str) -> Self {
        Self { shown, name: shown.rsplit('/').next().unwrap_or(shown).to_lowercase() }
    }
}

/// What the rules say about a file in one mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// An exclude matches: the file is not in the mode.
    Out,
    /// The include of the mode matches: the file is in the mode by path and by text.
    In,
    /// No rule matches: the default of the mode.
    Default,
}

/// The rules of `[find]`, ready to match.
#[derive(Clone, Debug, Default)]
pub struct FindRules {
    exclude: Matcher,
    /// The include and the exclude of Notes, Docs and Code, in this order.
    modes: [(Matcher, Matcher); 3],
}

impl FindRules {
    pub fn of(cfg: &FindConfig) -> Self {
        let mode = |m: &ModeRules| (Matcher::of(&m.include), Matcher::of(&m.exclude));
        Self { exclude: Matcher::of(&cfg.exclude), modes: [mode(&cfg.notes), mode(&cfg.docs), mode(&cfg.code)] }
    }

    /// `[find] exclude` names the file `shown`, its path from the root (FIND-52).
    pub fn excluded(&self, shown: &str) -> bool {
        self.exclude.matches(&File::of(shown))
    }

    /// The verdicts for the file `shown` in Notes, Docs and Code, in this order: the first rule
    /// that matches wins (FIND-55).
    pub fn verdicts(&self, shown: &str) -> [Verdict; 3] {
        let file = File::of(shown);
        let out = self.exclude.matches(&file);
        self.modes.each_ref().map(|(include, exclude)| {
            if out || exclude.matches(&file) {
                Verdict::Out
            } else if include.matches(&file) {
                Verdict::In
            } else {
                Verdict::Default
            }
        })
    }

    /// An include of some mode names the file: the search reads its text (FIND-51).
    pub fn included(&self, shown: &str) -> bool {
        self.verdicts(shown).contains(&Verdict::In)
    }
}

/// The keys of `[find]` that a find document names (find-code.md, find-sort.md, find-pages.md).
const KEYS: [&str; 8] = ["exclude", "notes", "docs", "code", "sort", "rank_by_path", "rank_by_text", "page"];

/// The errors of the table `[find]` as the user wrote it: each part with an error and each glob that
/// does not compile, named; zendo reads the rest (CMD-17, PROFILE-15).
pub fn problems(v: &toml::Value) -> Vec<String> {
    let Some(table) = v.as_table() else { return vec!["find is a table, [find]".into()] };
    let mut out: Vec<String> = table.keys().filter(|k| !KEYS.contains(&k.as_str())).map(|k| format!("find.{k} is no setting of the find panel: zendo does not use it")).collect();
    out.extend(table.get("exclude").map(|r| rule_problems("find.exclude", r)).unwrap_or_default());
    for mode in ["notes", "docs", "code"] {
        let Some(m) = table.get(mode) else { continue };
        let Some(m) = m.as_table() else {
            out.push(format!("find.{mode} is a table, [find.{mode}], so zendo skips it"));
            continue;
        };
        out.extend(m.keys().filter(|k| !["include", "exclude"].contains(&k.as_str())).map(|k| format!("find.{mode}.{k} is no rule of a mode: zendo does not use it")));
        for part in ["include", "exclude"] {
            out.extend(m.get(part).map(|r| rule_problems(&format!("find.{mode}.{part}"), r)).unwrap_or_default());
        }
    }
    out
}

/// The errors of one rule: a table of the lists `ext` and `glob` of texts, each glob a pattern.
fn rule_problems(name: &str, v: &toml::Value) -> Vec<String> {
    let Some(rule) = v.as_table() else { return vec![format!("{name} is a table {{ ext = [...], glob = [...] }}, so zendo skips it")] };
    let list = |k: &str| rule.get(k).map(|l| l.as_array().filter(|a| a.iter().all(toml::Value::is_str)).ok_or(format!("{name}.{k} is a list of texts, so zendo skips it")));
    let mut out: Vec<String> = rule.keys().filter(|k| !["ext", "glob"].contains(&k.as_str())).map(|k| format!("{name}.{k} is no part of a rule: zendo does not use it")).collect();
    out.extend(["ext", "glob"].iter().filter_map(|k| list(k).and_then(Result::err)));
    let globs = list("glob").and_then(Result::ok).into_iter().flatten().filter_map(toml::Value::as_str);
    out.extend(globs.filter_map(|g| GlobBuilder::new(g).build().err().map(|e| format!("{name}.glob: {g} is no glob ({e}), so zendo skips it"))));
    out
}

#[cfg(test)]
#[path = "find_rules_tests.rs"]
mod tests;
