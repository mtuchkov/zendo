//! The rules of `[find]` in the settings (docs/zendo/find-code.md): `exclude` for every mode, and
//! `include` and `exclude` for each of Notes, Docs and Code, each a list of extensions and of globs.
use globset::{GlobBuilder, GlobSet, GlobSetBuilder};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize};
use std::iter;

/// A part of `[find]` with an error costs only itself: it reads as empty, and the other rules stay
/// (CMD-17).
fn lenient<'de, D: Deserializer<'de>, T: DeserializeOwned + Default>(d: D) -> Result<T, D::Error> {
    Ok(toml::Value::deserialize(d)
        .ok()
        .and_then(|v| v.try_into().ok())
        .unwrap_or_default())
}

/// The table `[find]` of the settings.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct FindConfig {
    /// The files that are in no mode (FIND-52).
    #[serde(
        default,
        deserialize_with = "lenient",
        skip_serializing_if = "Rule::is_empty"
    )]
    pub exclude: Rule,
    #[serde(
        default,
        deserialize_with = "lenient",
        skip_serializing_if = "ModeRules::is_empty"
    )]
    pub notes: ModeRules,
    #[serde(
        default,
        deserialize_with = "lenient",
        skip_serializing_if = "ModeRules::is_empty"
    )]
    pub docs: ModeRules,
    #[serde(
        default,
        deserialize_with = "lenient",
        skip_serializing_if = "ModeRules::is_empty"
    )]
    pub code: ModeRules,
    /// The order of the list at each open of the panel (FIND-60).
    #[serde(
        default,
        deserialize_with = "lenient",
        skip_serializing_if = "Option::is_none"
    )]
    pub sort: Option<Order>,
    /// The most matches by path and in the text of a mode in rank (FIND-61).
    #[serde(
        default,
        deserialize_with = "lenient",
        skip_serializing_if = "Option::is_none"
    )]
    pub rank_by_path: Option<i64>,
    #[serde(
        default,
        deserialize_with = "lenient",
        skip_serializing_if = "Option::is_none"
    )]
    pub rank_by_text: Option<i64>,
    /// The files of a page of dir (find-pages.md).
    #[serde(
        default,
        deserialize_with = "lenient",
        skip_serializing_if = "Option::is_none"
    )]
    pub page: Option<i64>,
}

/// The order of the list of the find panel (FIND-59).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Order {
    /// The matches by path, then in the text, each with a limit (FIND-61).
    #[default]
    Rank,
    /// One row for each file, in the order of the paths (FIND-62).
    Dir,
}

impl Order {
    /// The other order: the button switches to it.
    pub fn other(self) -> Self {
        match self {
            Order::Rank => Order::Dir,
            Order::Dir => Order::Rank,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Order::Rank => "rank",
            Order::Dir => "dir",
        }
    }
}

/// The defaults of `rank_by_path`, `rank_by_text` and `page` (FIND-73).
const LIMITS: (usize, usize, usize) = (50, 200, 100);

/// A number of the settings that is at least 1, or the default (FIND-73).
fn positive(n: Option<i64>, default: usize) -> usize {
    n.and_then(|n| usize::try_from(n).ok())
        .filter(|n| *n >= 1)
        .unwrap_or(default)
}

/// The rules of one mode (FIND-51).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ModeRules {
    #[serde(
        default,
        deserialize_with = "lenient",
        skip_serializing_if = "Rule::is_empty"
    )]
    pub include: Rule,
    #[serde(
        default,
        deserialize_with = "lenient",
        skip_serializing_if = "Rule::is_empty"
    )]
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
    #[serde(
        default,
        deserialize_with = "lenient",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub ext: Vec<String>,
    #[serde(
        default,
        deserialize_with = "lenient",
        skip_serializing_if = "Vec::is_empty"
    )]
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
        rule.glob
            .iter()
            .filter_map(|g| GlobBuilder::new(g).literal_separator(true).build().ok())
            .for_each(|g| {
                globs.add(g);
            });
        Self {
            ext: rule
                .ext
                .iter()
                .map(|e| e.trim_start_matches('.').to_lowercase())
                .collect(),
            globs: globs.build().unwrap_or_default(),
        }
    }

    /// An `ext` matches the whole name or an end of it after a `.`, as the extensions of a syntax
    /// do; a glob the whole path (FIND-56).
    fn matches(&self, file: &Shown) -> bool {
        let ends = file
            .name
            .match_indices('.')
            .map(|(i, _)| &file.name[i + 1..]);
        let by_ext = !self.ext.is_empty()
            && iter::once(file.name.as_str())
                .chain(ends)
                .any(|end| self.ext.iter().any(|e| e == end));
        by_ext || self.globs.is_match(file.shown)
    }
}

/// A file as the rules match it: its path from the root, and its name in lower case.
struct Shown<'a> {
    shown: &'a str,
    name: String,
}

impl<'a> Shown<'a> {
    fn of(shown: &'a str) -> Self {
        Self {
            shown,
            name: shown.rsplit('/').next().unwrap_or(shown).to_lowercase(),
        }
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

/// The rules of `[find]`, ready to match, with the order and the limits of the list.
#[derive(Clone, Debug)]
pub struct FindRules {
    exclude: Matcher,
    /// The include and the exclude of Notes, Docs and Code, in this order.
    modes: [(Matcher, Matcher); 3],
    order: Order,
    /// `rank_by_path`, `rank_by_text` and `page`, each at least 1.
    limits: (usize, usize, usize),
}

impl Default for FindRules {
    fn default() -> Self {
        Self::of(&FindConfig::default())
    }
}

impl FindRules {
    /// A setting that is not valid takes its default (FIND-73).
    pub fn of(cfg: &FindConfig) -> Self {
        let mode = |m: &ModeRules| (Matcher::of(&m.include), Matcher::of(&m.exclude));
        let limits = (
            positive(cfg.rank_by_path, LIMITS.0),
            positive(cfg.rank_by_text, LIMITS.1),
            positive(cfg.page, LIMITS.2),
        );
        Self {
            exclude: Matcher::of(&cfg.exclude),
            modes: [mode(&cfg.notes), mode(&cfg.docs), mode(&cfg.code)],
            order: cfg.sort.unwrap_or_default(),
            limits,
        }
    }

    /// The order of each open of the panel (FIND-60).
    pub fn order(&self) -> Order {
        self.order
    }

    /// The most matches by path of a mode in rank (FIND-61).
    pub fn rank_by_path(&self) -> usize {
        self.limits.0
    }

    /// The most matches in the text of a mode in rank (FIND-61).
    pub fn rank_by_text(&self) -> usize {
        self.limits.1
    }

    /// The files of a page of dir (FIND-62).
    pub fn page(&self) -> usize {
        self.limits.2
    }

    /// `[find] exclude` names the file `shown`, its path from the root (FIND-52).
    pub fn excluded(&self, shown: &str) -> bool {
        self.exclude.matches(&Shown::of(shown))
    }

    /// The verdicts for the file `shown` in Notes, Docs and Code, in this order: the first rule
    /// that matches wins (FIND-55).
    pub fn verdicts(&self, shown: &str) -> [Verdict; 3] {
        let file = Shown::of(shown);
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

mod problems;
pub use problems::problems;

#[cfg(test)]
#[path = "find_rules_tests.rs"]
mod tests;
