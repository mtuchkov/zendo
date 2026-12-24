//! ADR 0049: the crates of the workspace and their dependencies, as `cargo metadata` gives them.
//! The checks and the support of the tests depend on no crate of zendo, so that a change of a
//! document or a rule runs the checks without a build of the app; the tea demo depends on none
//! either (TEA-1), nor does base, the layer below the core; the support of the tests is a
//! dev-dependency only, so that no user gets it.

use serde_json::Value;
use std::process::Command;

/// The crate of the checks.
const CHECKS: &str = "zendo-checks";
/// The crate of the support of the tests.
const SUPPORT: &str = "zendo-test-support";
/// The crate of the tea demo.
const DEMO: &str = "zendo-tea-demo";
/// The crate of base, the layer below the core.
const BASE: &str = "zendo-base";

/// A dependency of a crate of the workspace: the crate that depends, the crate that it needs, and
/// the kind of the dependency (`normal`, `dev` or `build`).
#[derive(Debug, PartialEq)]
struct Dependency {
    from: String,
    to: String,
    kind: String,
}

/// The dependencies of each crate of the workspace in the text `metadata` of
/// `cargo metadata --format-version 1 --no-deps`.
fn dependencies(metadata: &str) -> Vec<Dependency> {
    let metadata: Value = serde_json::from_str(metadata).expect("the metadata of cargo");
    let packages = metadata["packages"].as_array().cloned().unwrap_or_default();
    packages
        .iter()
        .flat_map(|package| {
            let from = package["name"].as_str().unwrap_or_default().to_owned();
            let needs = package["dependencies"]
                .as_array()
                .cloned()
                .unwrap_or_default();
            needs.into_iter().map(move |need| Dependency {
                from: from.clone(),
                to: need["name"].as_str().unwrap_or_default().to_owned(),
                kind: need["kind"].as_str().unwrap_or("normal").to_owned(),
            })
        })
        .collect()
}

/// The names of the crates of the workspace in the text `metadata`.
fn members(metadata: &str) -> Vec<String> {
    let metadata: Value = serde_json::from_str(metadata).expect("the metadata of cargo");
    let packages = metadata["packages"].as_array().cloned().unwrap_or_default();
    packages
        .iter()
        .filter_map(|package| Some(package["name"].as_str()?.to_owned()))
        .collect()
}

/// The dependencies that break ADR 0049: a dependency of the checks, of the support of the tests,
/// of the demo or of base on a crate of the workspace, but the support of the tests as a
/// dev-dependency of the others; and a dependency on the support of the tests that is no
/// dev-dependency.
fn wrong(metadata: &str) -> Vec<Dependency> {
    let members = members(metadata);
    let tool = |name: &str| [CHECKS, SUPPORT, DEMO, BASE].contains(&name);
    let allowed = |d: &Dependency| d.from != SUPPORT && d.to == SUPPORT && d.kind == "dev";
    dependencies(metadata)
        .into_iter()
        .filter(|d| {
            let up = tool(&d.from) && members.contains(&d.to) && !allowed(d);
            up || (d.to == SUPPORT && d.kind != "dev")
        })
        .collect()
}

/// The metadata of the workspace of the repository, from `cargo metadata`.
fn metadata() -> String {
    let out = Command::new(env!("CARGO"))
        .args([
            "metadata",
            "--format-version",
            "1",
            "--no-deps",
            "--offline",
        ])
        .current_dir(zendo_checks::root())
        .output()
        .expect("cargo metadata starts");
    assert!(
        out.status.success(),
        "cargo metadata: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).expect("the metadata of cargo is UTF-8")
}

/// A crate of a sample: its name, and its dependencies, each a name and a kind (none: normal).
type Crate<'a> = (&'a str, &'a [(&'a str, Option<&'a str>)]);

/// The metadata of the crates `crates`.
fn sample(crates: &[Crate]) -> String {
    let packages: Vec<Value> = crates
        .iter()
        .map(|(name, needs)| {
            let needs: Vec<Value> = needs
                .iter()
                .map(|(to, kind)| serde_json::json!({ "name": to, "kind": kind }))
                .collect();
            serde_json::json!({ "name": name, "dependencies": needs })
        })
        .collect();
    serde_json::json!({ "packages": packages }).to_string()
}

// ADR 0049, TEA-1: the checks, the support of the tests, the demo and base depend on no crate of
// zendo; the support of the tests is a dev-dependency only.
#[test]
fn the_checks_and_the_test_support_depend_on_no_crate_of_zendo() {
    let metadata = metadata();
    let members = members(&metadata);
    assert!(
        [CHECKS, SUPPORT, DEMO, BASE, "zendo"]
            .iter()
            .all(|name| members.contains(&name.to_string())),
        "the crates of the workspace: {members:?}"
    );
    let wrong = wrong(&metadata);
    assert!(
        wrong.is_empty(),
        "dependencies that ADR 0049 does not allow: the checks, the support of the tests, the demo and base depend on no crate of zendo, and the support of the tests is a dev-dependency only:\n{wrong:#?}"
    );
}

// ADR 0049, TEA-1: a planted dependency of the checks, of the support of the tests, of the demo or
// of base on zendo, or a normal dependency on the support of the tests, is found; the
// dev-dependencies of the plan, the demo and base as dependencies of zendo, and the dependencies on
// crates outside the workspace are not.
#[test]
fn a_dependency_up_from_the_checks_is_found() {
    let plan: &[Crate] = &[
        (
            "zendo",
            &[
                (SUPPORT, Some("dev")),
                (DEMO, None),
                (BASE, None),
                (BASE, Some("dev")),
                ("tokio", None),
            ],
        ),
        (CHECKS, &[(SUPPORT, Some("dev")), ("syn", Some("dev"))]),
        (SUPPORT, &[("chrono", None)]),
        (DEMO, &[(SUPPORT, Some("dev")), ("ratatui", None)]),
        (BASE, &[(SUPPORT, Some("dev")), ("ratatui", None)]),
    ];
    assert_eq!(wrong(&sample(plan)), []);
    let planted: &[Crate] = &[
        ("zendo", &[(SUPPORT, None)]),
        (CHECKS, &[("zendo", Some("dev"))]),
        (SUPPORT, &[("zendo", None)]),
        (DEMO, &[("zendo", None)]),
        (BASE, &[("zendo", None)]),
    ];
    let found: Vec<(String, String)> = wrong(&sample(planted))
        .into_iter()
        .map(|d| (d.from, d.to))
        .collect();
    let want = [
        ("zendo", SUPPORT),
        (CHECKS, "zendo"),
        (SUPPORT, "zendo"),
        (DEMO, "zendo"),
        (BASE, "zendo"),
    ];
    assert_eq!(found, want.map(|(a, b)| (a.to_owned(), b.to_owned())));
}
