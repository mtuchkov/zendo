//! The files of the settings one over another (docs/zendo/profile-files.md,
//! docs/zendo/profile-errors.md, docs/zendo/repo-config.md): each file over the ones before it, a
//! table key by key, and the check of the setting that results.

use super::layers::{Layered, Off};
use super::parts::{OWN, Origin, check, parts, used_in};
use super::read::{Problem, Raw};
use std::collections::{BTreeMap, BTreeSet};
use std::mem;

/// Put the setting `v` of a file over `into`: a table key by key, any other value in its place
/// (PROFILE-11, REPO-1).
pub(super) fn lay(into: &mut toml::Table, k: String, v: toml::Value) {
    match (into.get_mut(&k), v) {
        (Some(toml::Value::Table(a)), toml::Value::Table(b)) => {
            b.into_iter().for_each(|(k, v)| lay(a, k, v))
        }
        (_, v) => drop(into.insert(k, v)),
    }
}

/// The files read so far.
#[derive(Default)]
struct Stack {
    /// Each value of the files, also with an error, each file over the ones before it; not `[env]`
    /// of the config, which is used nowhere (PROFILE-24).
    raw: toml::Table,
    /// The settings with a line that does not read in a file, while no later file replaced them.
    torn: BTreeSet<String>,
    /// The file and the line of the last file that set each setting.
    whence: BTreeMap<String, (Origin, Option<usize>)>,
    /// The settings without an error.
    good: toml::Table,
    l: Layered,
}

/// The settings of a run from the config `config` and the files `overs` over it, in their order.
pub(super) fn stack(config: Raw, overs: Vec<(Origin, Raw)>) -> Layered {
    let mut s = Stack::default();
    let base = parts(config.clone(), Origin::Config);
    s.l.torn_profiles = base.torn_profiles.clone();
    s.good = base.good;
    s.l.off = base
        .bad
        .iter()
        .filter(|(k, _)| !OWN.contains(&k.as_str()))
        .map(|(k, p)| {
            (
                k.clone(),
                Off {
                    origin: Origin::Config,
                    problem: p.clone(),
                },
            )
        })
        .collect();
    s.l.problems = base
        .problems
        .into_iter()
        .map(|p| (Origin::Config, p))
        .collect();
    s.under(Origin::Config, &config);
    for (origin, raw) in overs {
        s.over(origin, raw);
    }
    s.l.cfg = toml::Value::Table(s.good).try_into().unwrap_or_default();
    s.l
}

impl Stack {
    /// Put the file `raw` of `origin` over the files before it (PROFILE-11, REPO-9).
    fn over(&mut self, origin: Origin, mut raw: Raw) {
        let alone = raw.clone();
        // PROFILE-11: a table lies over the table before it, and the check is of the result; a
        // setting of zendo itself lies over the one before it that has no error. The variables of
        // the agents add up apart (REPO-7).
        for (k, v) in raw.all.iter_mut().filter(|(k, _)| k.as_str() != "env") {
            let below = if OWN.contains(&k.as_str()) {
                self.good.get(k)
            } else {
                self.raw.get(k)
            };
            if let (Some(below @ toml::Value::Table(_)), toml::Value::Table(_)) = (below, &*v) {
                let mut t = toml::Table::from_iter([(k.clone(), below.clone())]);
                lay(
                    &mut t,
                    k.clone(),
                    mem::replace(v, toml::Value::Boolean(false)),
                );
                *v = t.remove(k).unwrap_or(toml::Value::Boolean(false));
            }
        }
        let over = parts(raw, origin);
        for (k, v) in over.good {
            self.good_one(k, v, &alone.all);
        }
        // A setting of zendo itself keeps the one before it; any other is off.
        for (k, p) in over.bad.iter().filter(|(k, _)| !OWN.contains(&k.as_str())) {
            self.bad_one(origin, k, p, &alone);
        }
        self.l
            .problems
            .extend(over.problems.into_iter().map(|p| (origin, p)));
        self.under(origin, &alone);
    }

    /// The setting `k` of a file, without an error.
    fn good_one(&mut self, k: String, v: toml::Value, alone: &toml::Table) {
        if let ("env", toml::Value::Table(vars)) = (k.as_str(), &v) {
            let vars = vars
                .iter()
                .filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string())));
            self.l.env.get_or_insert_default().extend(vars);
            return;
        }
        // A table before it with a line that does not read keeps its error under a table: the
        // result would miss that line (PROFILE-14).
        if self.torn.contains(&k)
            && !OWN.contains(&k.as_str())
            && alone.get(&k).is_some_and(toml::Value::is_table)
        {
            self.good.remove(&k);
            return;
        }
        self.l.off.remove(&k);
        self.good.insert(k, v);
    }

    /// The strict setting `k` of the file `alone` of `origin`, with the error `p`. The error is of
    /// a file before it when the setting of this file alone has none (PROFILE-14, REPO-9).
    fn bad_one(&mut self, origin: Origin, k: &str, p: &Problem, alone: &Raw) {
        self.good.remove(k);
        let here = Off {
            origin,
            problem: p.clone(),
        };
        if k == "env" {
            // The variables of a file with an error are not used, and no agent starts (PROFILE-21).
            self.l.off.entry(k.to_string()).or_insert(here);
            return;
        }
        let of_before = !alone.torn.contains_key(k)
            && self.raw.contains_key(k)
            && alone
                .all
                .get(k)
                .is_some_and(|v| check(k, v.clone()).is_ok());
        let before = |s: &Self| {
            s.l.off.get(k).cloned().or_else(|| {
                s.whence.get(k).map(|(o, line)| Off {
                    origin: *o,
                    problem: Problem {
                        line: *line,
                        error: p.error.clone(),
                    },
                })
            })
        };
        let off = if of_before {
            before(self).unwrap_or(here)
        } else {
            here
        };
        self.l.off.insert(k.to_string(), off);
    }

    /// The file `alone` of `origin` under the files after it.
    fn under(&mut self, origin: Origin, alone: &Raw) {
        for (k, v) in alone.all.iter().filter(|(k, _)| used_in(origin, k)) {
            if !v.is_table() {
                self.torn.remove(k);
            }
            self.whence
                .insert(k.clone(), (origin, alone.at.get(k).copied()));
            lay(&mut self.raw, k.clone(), v.clone());
        }
        self.torn
            .extend(alone.torn.keys().filter(|k| used_in(origin, k)).cloned());
    }
}
