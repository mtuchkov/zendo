//! `project-structure.toml`: the project's folders and key files, each with a description for
//! people and instructions for Claude. Entries with `main = true` are the default file tree. The
//! data, with no IO: `docs::structure` reads and checks the file.

use globset::Glob;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct Structure {
    #[serde(default)]
    pub project: Project,
    /// Free-form facts about the file itself, for example a date or a note.
    #[serde(default)]
    pub meta: BTreeMap<String, toml::Value>,
    #[serde(default, rename = "entry")]
    pub entries: Vec<Entry>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct Project {
    pub name: Option<String>,
    pub about: Option<String>,
    /// Rules for Claude that hold in the whole repository.
    pub claude: Option<String>,
    /// The forms of a requirement ID, regular expressions, for `#` in the find panel (FIND-34).
    pub tag_patterns: Option<Vec<String>>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Entry {
    /// A folder or a file, relative to the repo root, or a list of them: the locations of one
    /// material. `*` and `**` are allowed.
    #[serde(rename = "path", deserialize_with = "one_or_many")]
    pub paths: Vec<String>,
    /// A short name for the file tree. Default: the last part of the path.
    pub label: Option<String>,
    /// What this is, for people.
    pub about: Option<String>,
    /// What Claude must do or not do here.
    pub claude: Option<String>,
    /// A main material: shown at the top level of the default file tree.
    #[serde(default)]
    pub main: bool,
    /// The word limit of the documents here, in place of 1,000. 0: no limit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub words: Option<usize>,
    /// The template of new documents in this folder, relative to the repo root.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template: Option<String>,
}

/// `path = "docs"` or `path = ["docs/adr", "svc/*/docs/adr"]`.
fn one_or_many<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<String>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Paths {
        One(String),
        Many(Vec<String>),
    }
    Ok(match Paths::deserialize(d)? {
        Paths::One(p) => vec![p],
        Paths::Many(v) => v,
    })
}

pub fn is_glob(p: &str) -> bool {
    p.contains('*') || p.contains('?') || p.contains('[')
}

/// `p` covers `rel`: the same path, a path inside it, or a glob match.
pub fn path_covers(p: &str, rel: &Path) -> bool {
    let p = p.trim_end_matches('/');
    if is_glob(p) {
        let Ok(g) = Glob::new(p) else { return false };
        let m = g.compile_matcher();
        return rel.ancestors().any(|a| m.is_match(a));
    }
    rel == Path::new(p) || rel.starts_with(p)
}

impl Entry {
    /// The first location.
    pub fn path(&self) -> &str {
        self.paths.first().map_or("", String::as_str)
    }

    /// The locations, for people: `docs/adr, svc/*/docs/adr`.
    pub fn paths_label(&self) -> String {
        self.paths.join(", ")
    }

    /// An entry with more than one location: the file tree shows its files as one flat list.
    pub fn is_group(&self) -> bool {
        self.paths.len() > 1
    }

    pub fn label(&self) -> String {
        let p = self.path().trim_end_matches('/');
        self.label
            .clone()
            .unwrap_or_else(|| p.rsplit('/').next().unwrap_or(p).to_string())
    }

    pub fn is_glob(&self) -> bool {
        self.paths.iter().any(|p| is_glob(p))
    }

    /// One of the locations covers `rel`.
    pub fn covers(&self, rel: &Path) -> bool {
        self.paths.iter().any(|p| path_covers(p, rel))
    }

    fn depth(&self) -> usize {
        self.path().trim_end_matches('/').split('/').count()
    }
}

/// More tag patterns than this can slow the search with `#` (FIND-48).
pub const TAG_PATTERNS_MAX: usize = 5;

impl Structure {
    /// The name of the file at the root of the repository.
    pub const FILE: &str = "project-structure.toml";

    /// The structure of the text `text` of the file, or the first line of why it does not parse.
    pub fn parse(text: &str) -> Result<Structure, String> {
        toml::from_str(text).map_err(|e| e.to_string())
    }

    /// A warning for `zendo doctor` when there are so many tag patterns that `#` gets slow (FIND-48).
    pub fn tag_patterns_warning(&self) -> Option<String> {
        let n = self.project.tag_patterns.as_ref().map_or(0, Vec::len);
        (n > TAG_PATTERNS_MAX).then(|| format!("{n} tag patterns: zendo tests each one for each `#` query; more than {TAG_PATTERNS_MAX} can slow the search"))
    }

    /// The main materials: an entry with one location without `*`, or a group of locations.
    pub fn main(&self) -> impl Iterator<Item = &Entry> {
        self.entries
            .iter()
            .filter(|e| e.main && (e.is_group() || !e.is_glob()))
    }

    /// Entries that cover `rel`, from the most general to the most specific.
    pub fn covering(&self, rel: &Path) -> Vec<&Entry> {
        let mut v: Vec<&Entry> = self.entries.iter().filter(|e| e.covers(rel)).collect();
        v.sort_by_key(|e| e.depth());
        v
    }

    /// The word limit for `rel` from the most specific entry that sets one. None: the default.
    pub fn words_for(&self, rel: &Path) -> Option<usize> {
        self.covering(rel).into_iter().rev().find_map(|e| e.words)
    }

    /// The template of a new document at `rel`: from the most specific entry that names one.
    pub fn template_for(&self, rel: &Path) -> Option<&str> {
        self.covering(rel)
            .into_iter()
            .rev()
            .find_map(|e| e.template.as_deref())
    }

    /// Every template, with the folder of the entry that names it.
    pub fn templates(&self) -> impl Iterator<Item = (&str, &str)> {
        self.entries
            .iter()
            .filter_map(|e| e.template.as_deref().map(|t| (t, e.path())))
    }

    /// The description of the most specific entry for `rel`.
    pub fn about(&self, rel: &Path) -> Option<&str> {
        self.covering(rel)
            .into_iter()
            .rev()
            .find_map(|e| e.about.as_deref())
    }

    /// The Claude rules for a file: project rules, then each covering entry.
    pub fn rules_for(&self, rel: &Path) -> String {
        let mut out = String::new();
        if let Some(c) = self
            .project
            .claude
            .as_deref()
            .filter(|c| !c.trim().is_empty())
        {
            out.push_str("Project rules:\n");
            out.push_str(c.trim());
            out.push('\n');
        }
        let here: Vec<&Entry> = self
            .covering(rel)
            .into_iter()
            .filter(|e| e.claude.as_deref().is_some_and(|c| !c.trim().is_empty()))
            .collect();
        if !here.is_empty() {
            out.push_str(&format!(
                "Rules for {} (from {}):\n",
                rel.display(),
                Self::FILE
            ));
            for e in here {
                out.push_str(&format!(
                    "- {}: {}\n",
                    e.paths_label(),
                    e.claude.as_deref().unwrap_or("").trim().replace('\n', " ")
                ));
            }
        }
        out
    }
}
