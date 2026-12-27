//! ADR 0049: the crates of the workspace and their dependencies, as `cargo metadata` gives them.
//! The checks and the support of the tests depend on no crate of zendo, so that a change of a
//! document or a rule runs the checks without a build of the app; the tea demo depends on none
//! either (TEA-1), nor does base, the layer below the core; the core depends only on base, and the
//! runtime only on the core and base; the support of the tests is a dev-dependency only, so that no
//! user gets it. Base and the core depend on no crate of IO of zendo (the runtime, the processes,
//! the terminals, the sound, the agent), and have only the lib target, which their forbid of the
//! lints of clippy covers (CORE-1); the tree of base holds no crate of the terminal, also through
//! another crate and on each target (step K1).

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
/// The crate of the core.
const CORE: &str = "zendo-core";
/// The crate of the runtime.
const RUNTIME: &str = "zendo-runtime";
/// The crate of the platform, below the pillars of the runtime (PILLAR-18).
const PLATFORM: &str = "zendo-platform";

/// The crates of the workspace that a crate may depend on (ADR 0049, Layers), but the support of
/// the tests as a dev-dependency; a crate that is not here, the root, may depend on each.
const MAY_USE: [(&str, &[&str]); 7] = [
    (CHECKS, &[]),
    (SUPPORT, &[]),
    (DEMO, &[]),
    (BASE, &[]),
    (CORE, &[BASE]),
    (PLATFORM, &[BASE]),
    (RUNTIME, &[PLATFORM, CORE, BASE]),
];

/// A dependency of a crate of the workspace: the crate that depends, the crate that it needs, and
/// the kind of the dependency (`normal`, `dev` or `build`).
#[derive(Debug, PartialEq)]
pub(crate) struct Dependency {
    pub(crate) from: String,
    pub(crate) to: String,
    pub(crate) kind: String,
}

/// The dependencies of each crate of the workspace in the text `metadata` of
/// `cargo metadata --format-version 1 --no-deps`.
pub(crate) fn dependencies(metadata: &str) -> Vec<Dependency> {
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

/// The dependencies that break ADR 0049: a dependency of a crate of `MAY_USE` on a crate of the
/// workspace that its row does not name, but the support of the tests as a dev-dependency of the
/// others; and a dependency on the support of the tests that is no dev-dependency.
fn wrong(metadata: &str) -> Vec<Dependency> {
    let members = members(metadata);
    let support = |d: &Dependency| d.from != SUPPORT && d.to == SUPPORT && d.kind == "dev";
    let below = |d: &Dependency| {
        MAY_USE
            .iter()
            .find(|(from, _)| *from == d.from)
            .is_none_or(|(_, may)| may.contains(&d.to.as_str()))
    };
    dependencies(metadata)
        .into_iter()
        .filter(|d| {
            let up = members.contains(&d.to) && !support(d) && !below(d);
            up || (d.to == SUPPORT && d.kind != "dev")
        })
        .collect()
}

/// The crates of IO that the runtime uses and base and the core shall not depend on (ADR 0049,
/// steps C3 and C5): the async runtime, the watch of the files, the terminals of the sessions, the
/// system calls, the sound, the protocol of the agent, the terminal, and the walks and searches of
/// the files.
const IO: [&str; 10] = [
    "tokio",
    "notify",
    "portable-pty",
    "rustix",
    "libc",
    "cpal",
    "agent-client-protocol",
    "crossterm",
    "ignore",
    "grep-searcher",
];

/// The dependencies of base and of the core on a crate of `IO`, of each kind but the
/// dev-dependencies, on each target. A crate that they take through another one is not seen here:
/// `tree_of` shows that neither takes a terminal, also through ratatui.
fn io_below_the_runtime(metadata: &str) -> Vec<Dependency> {
    dependencies(metadata)
        .into_iter()
        .filter(|d| [BASE, CORE].contains(&d.from.as_str()))
        .filter(|d| d.kind != "dev" && IO.contains(&d.to.as_str()))
        .collect()
}

/// The crates that the tree of base shall not hold, also through another crate (ADR 0049, step
/// K1): the terminal and the system calls that it brings, which base needs for nothing since its
/// keys are its own types. `libc` is not here: on aarch64, `sha2` takes it through `cpufeatures`
/// to ask for the features of the processor, and the clippy file of base keeps the IO out of base.
const NOT_UNDER_BASE: [&str; 4] = ["crossterm", "rustix", "mio", "signal-hook"];

/// The crates of `NOT_UNDER_BASE` in the text `tree` of `cargo tree --prefix none --format {p}`,
/// one line for each crate as `<name> v<version>`, sorted and each once.
fn io_in(tree: &str) -> Vec<String> {
    let mut found: Vec<String> = tree
        .lines()
        .filter_map(|line| line.split_whitespace().next())
        .filter(|name| NOT_UNDER_BASE.contains(name))
        .map(str::to_owned)
        .collect();
    found.sort();
    found.dedup();
    found
}

/// The normal dependencies of the crate `package`, also through other crates, on each target
/// (`--target all`), with the features that it turns on itself: `cargo tree` resolves the features
/// of the crate alone, as a build of it does. `cargo metadata` would show the features of the
/// whole workspace, as the calendar of ratatui that the root turns on, which base does not build.
fn tree_of(package: &str) -> String {
    let out = Command::new(env!("CARGO"))
        .args(["tree", "--locked", "--edges", "normal", "--target", "all"])
        .args(["--prefix", "none"])
        .args(["--format", "{p}", "--package", package])
        .current_dir(zendo_checks::root())
        .output()
        .expect("cargo tree starts");
    assert!(
        out.status.success(),
        "cargo tree: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).expect("the tree of cargo is UTF-8")
}

/// The code of the crates `crates` in the text `metadata` outside their lib: each target other
/// than the lib, as `<crate>: <kinds> <name>`, an integration test, a bench, an example, a binary
/// or a `build.rs` (the kind `custom-build`); and the doc tests of the lib, which rustdoc builds as
/// crates of their own, as `<crate>: the doc tests of <name>`.
fn beside_the_lib(metadata: &str, crates: &[&str]) -> Vec<String> {
    let metadata: Value = serde_json::from_str(metadata).expect("the metadata of cargo");
    let packages = metadata["packages"].as_array().cloned().unwrap_or_default();
    packages
        .into_iter()
        .filter(|package| crates.contains(&package["name"].as_str().unwrap_or_default()))
        .flat_map(|package| {
            let name = package["name"].as_str().unwrap_or_default().to_owned();
            let targets = package["targets"].as_array().cloned().unwrap_or_default();
            targets.into_iter().filter_map(move |target| {
                let lib = target["kind"] == serde_json::json!(["lib"]);
                match (lib, target["doctest"] == true) {
                    (false, _) => Some(format!("{name}: {} {}", target["kind"], target["name"])),
                    (true, true) => Some(format!("{name}: the doc tests of {}", target["name"])),
                    (true, false) => None,
                }
            })
        })
        .collect()
}

/// The metadata of the workspace of the repository, from `cargo metadata`.
pub(crate) fn metadata() -> String {
    cargo_metadata(&["--no-deps"])
}

/// The output of `cargo metadata` with the arguments `more`, offline.
fn cargo_metadata(more: &[&str]) -> String {
    let out = Command::new(env!("CARGO"))
        .args(["metadata", "--format-version", "1", "--offline"])
        .args(more)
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

// ADR 0049, TEA-1, PILLAR-18: the checks, the support of the tests, the demo and base depend on no
// crate of zendo, the core and the platform only on base, and the runtime only on the platform, the
// core and base; the support of the tests is a dev-dependency only.
#[test]
fn the_checks_and_the_test_support_depend_on_no_crate_of_zendo() {
    let metadata = metadata();
    let members = members(&metadata);
    assert!(
        [
            CHECKS, SUPPORT, DEMO, BASE, CORE, PLATFORM, RUNTIME, "zendo"
        ]
        .iter()
        .all(|name| members.contains(&name.to_string())),
        "the crates of the workspace: {members:?}"
    );
    let wrong = wrong(&metadata);
    assert!(
        wrong.is_empty(),
        "dependencies that ADR 0049 does not allow: the checks, the support of the tests, the demo and base depend on no crate of zendo, the core and the platform only on base, the runtime only on the platform, the core and base, and the support of the tests is a dev-dependency only:\n{wrong:#?}"
    );
}

// ADR 0049, TEA-1, PILLAR-18: a planted dependency of the checks, of the support of the tests, of
// the demo or of base on zendo, of base on the core, of the core on zendo, the demo or the runtime,
// of the platform on the core or the runtime, of the runtime on zendo, or a normal dependency on the
// support of the tests, is found; the dev-dependencies of the plan, the demo, base, the core, the
// platform and the runtime as dependencies of zendo, base as a dependency of the core and of the
// platform, the platform, the core and base as dependencies of the runtime, and the dependencies on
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
                (CORE, None),
                (PLATFORM, None),
                (RUNTIME, None),
                ("tokio", None),
            ],
        ),
        (
            CORE,
            &[(SUPPORT, Some("dev")), (BASE, None), (BASE, Some("dev"))],
        ),
        (
            RUNTIME,
            &[
                (SUPPORT, Some("dev")),
                (PLATFORM, None),
                (PLATFORM, Some("dev")),
                (CORE, None),
                (BASE, None),
                ("tokio", None),
            ],
        ),
        (
            PLATFORM,
            &[(SUPPORT, Some("dev")), (BASE, None), ("tokio", None)],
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
        (BASE, &[("zendo", None), (CORE, None)]),
        (CORE, &[("zendo", None), (DEMO, None), (RUNTIME, None)]),
        (PLATFORM, &[(CORE, None), (RUNTIME, None)]),
        (RUNTIME, &[("zendo", None)]),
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
        (BASE, CORE),
        (CORE, "zendo"),
        (CORE, DEMO),
        (CORE, RUNTIME),
        (PLATFORM, CORE),
        (PLATFORM, RUNTIME),
        (RUNTIME, "zendo"),
    ];
    assert_eq!(found, want.map(|(a, b)| (a.to_owned(), b.to_owned())));
}

// CORE-8, ADR 0049: the core and its tests cannot name the runtime. Neither the core nor a crate
// that it or its tests take (base, the support of the tests) depends on the runtime or the root,
// with a dependency of any kind, so the compiler refuses each path to them (E0433).
#[test]
fn the_core_does_not_name_the_runtime() {
    let up: Vec<Dependency> = dependencies(&metadata())
        .into_iter()
        .filter(|d| [CORE, BASE, SUPPORT].contains(&d.from.as_str()))
        .filter(|d| [RUNTIME, "zendo"].contains(&d.to.as_str()))
        .collect();
    assert!(
        up.is_empty(),
        "the core or a crate of its tests depends on the runtime or the root (CORE-8):\n{up:#?}"
    );
}

// ADR 0049, steps C3 and C5: base and the core depend on no crate of IO; their tests may, as a
// dev-dependency, through the support of the tests.
#[test]
fn base_and_the_core_depend_on_no_crate_of_io() {
    let found = io_below_the_runtime(&metadata());
    assert!(
        found.is_empty(),
        "base or the core depends on a crate of IO (ADR 0049): move the code that needs it to the runtime:\n{found:#?}"
    );
}

// ADR 0049, steps C3 and C5: a planted normal or build dependency of base or of the core on a crate
// of IO is found; a dev-dependency of base, a crate of IO of another crate, and another dependency
// of base are not.
#[test]
fn a_crate_of_io_under_base_is_found() {
    let planted: &[Crate] = &[
        (
            BASE,
            &[
                ("tokio", None),
                ("libc", Some("build")),
                ("rustix", Some("dev")),
                ("ratatui", None),
                ("crossterm", None),
                ("ignore", None),
                ("grep-searcher", None),
            ],
        ),
        (CORE, &[("rustix", None), ("ratatui", None)]),
        ("zendo", &[("notify", None)]),
    ];
    let found: Vec<(String, String)> = io_below_the_runtime(&sample(planted))
        .into_iter()
        .map(|d| (d.from, d.to))
        .collect();
    let want = [
        (BASE, "tokio"),
        (BASE, "libc"),
        (BASE, "crossterm"),
        (BASE, "ignore"),
        (BASE, "grep-searcher"),
        (CORE, "rustix"),
    ];
    assert_eq!(found, want.map(|(a, b)| (a.to_owned(), b.to_owned())));
}

// ADR 0049, step K1: the trees of base and of the core hold no terminal and no system calls of the
// terminal, also through another crate and on each target: the keys and the mouse events are types
// of base, the core takes ratatui without crossterm, and the runtime converts the events of
// crossterm.
#[test]
fn the_trees_of_base_and_the_core_hold_no_crate_of_the_terminal_on_any_target() {
    for package in [BASE, CORE] {
        let found = io_in(&tree_of(package));
        assert!(
            found.is_empty(),
            "the tree of {package} holds a crate of the terminal (ADR 0049, step K1): find the dependency that brings it with `cargo tree -p {package} --target all -i <crate>`: {found:?}"
        );
    }
}

// ADR 0049, step K1: each crate of `NOT_UNDER_BASE` in a tree is found once, also deep and seen
// again; a crate with a name that only starts like one, and the other crates, are not, also
// `libc` under `sha2`, as on aarch64.
#[test]
fn a_terminal_deep_in_the_tree_of_base_is_found() {
    let tree = "zendo-base v0.0.0 (/zendo/crates/zendo-base)\n\
                ratatui v0.30.2\n\
                crossterm v0.29.0\n\
                signal-hook v0.3.18\n\
                signal-hook-registry v1.4.8\n\
                libc v0.2.191\n\
                mio v1.2.4\n\
                libc v0.2.191\n\
                crossterm v0.29.0 (*)\n\
                rustix v1.1.6\n\
                regex v1.13.1\n";
    assert_eq!(io_in(tree), ["crossterm", "mio", "rustix", "signal-hook"]);
    let aarch64 =
        "zendo-base v0.0.0\nlibcore v1.0.0\nsha2 v0.10.9\ncpufeatures v0.2.17\nlibc v0.2.191\n";
    assert_eq!(io_in(aarch64), Vec::<String>::new());
}

// CORE-1, ADR 0049 (The standard library): base and the core have only the lib target, with no
// doc tests, so that the forbid of their `lib.rs` covers all their code; their unit tests are in
// the lib.
#[test]
fn base_and_the_core_have_only_a_lib() {
    let found = beside_the_lib(&metadata(), &["zendo-base", "zendo-core"]);
    assert!(
        found.is_empty(),
        "base and the core shall have only the lib target, with `doctest = false`: the forbid of the lints of clippy in their lib.rs covers only the lib and its unit tests, and in an integration test, a bench, an example, a build.rs or a doc test, a crate of its own, an `allow` turns a ban off (CORE-1, ADR 0049): {found:?}"
    );
}

// ADR 0049: the doc tests of the lib of base are found; a lib with no doc tests is not.
#[test]
fn the_doc_tests_of_the_lib_of_base_are_found() {
    let lib = |name: &str, doctest: bool| serde_json::json!({ "kind": ["lib"], "name": name, "doctest": doctest });
    let metadata = serde_json::json!({ "packages": [
        { "name": "zendo-base", "targets": [lib("zendo_base", true)] },
        { "name": "zendo-core", "targets": [lib("zendo_core", false)] },
    ] })
    .to_string();
    assert_eq!(
        beside_the_lib(&metadata, &["zendo-base", "zendo-core"]),
        ["zendo-base: the doc tests of \"zendo_base\""]
    );
}

// ADR 0049: a target beside the lib of base is found, of any kind; the lib and another crate are
// not.
#[test]
fn a_target_beside_the_lib_of_base_is_found() {
    let target = |kind: &str, name: &str| serde_json::json!({ "kind": [kind], "name": name });
    let package =
        |name: &str, targets: Vec<Value>| serde_json::json!({ "name": name, "targets": targets });
    let metadata = serde_json::json!({ "packages": [
        package("zendo-base", vec![
            target("lib", "zendo_base"),
            target("test", "plant"),
            target("custom-build", "build-script-build"),
        ]),
        package("zendo-runtime", vec![target("test", "pty")]),
    ] })
    .to_string();
    assert_eq!(
        beside_the_lib(&metadata, &["zendo-base", "zendo-core"]),
        [
            "zendo-base: [\"test\"] \"plant\"",
            "zendo-base: [\"custom-build\"] \"build-script-build\"",
        ]
    );
}

/// The dependencies in the text `metadata` that turn on the feature `testing` of a crate with no
/// dev-dependency, as `<crate> -> <crate> (<kind>)`: the hooks of the tests of base, the core, the
/// platform and the runtime are for the tests only (ADR 0049).
fn testing_outside_the_tests(metadata: &str) -> Vec<String> {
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
            needs.into_iter().filter_map(move |need| {
                let features = need["features"].as_array().cloned().unwrap_or_default();
                let kind = need["kind"].as_str().unwrap_or("normal").to_owned();
                (features.iter().any(|f| f == "testing") && kind != "dev")
                    .then(|| format!("{from} -> {} ({kind})", need["name"].as_str().unwrap_or("")))
            })
        })
        .collect()
}

/// The features that the feature `testing` of `krate` turns on, in the text `metadata`.
fn testing_of(metadata: &str, krate: &str) -> Vec<String> {
    let metadata: Value = serde_json::from_str(metadata).expect("the metadata of cargo");
    let packages = metadata["packages"].as_array().cloned().unwrap_or_default();
    packages
        .iter()
        .filter(|package| package["name"] == krate)
        .flat_map(|package| {
            let on = package["features"]["testing"].as_array().cloned();
            on.unwrap_or_default()
        })
        .filter_map(|feature| feature.as_str().map(str::to_owned))
        .collect()
}

// ADR 0049, PILLAR-18: only a dev-dependency turns on the feature `testing` of a crate, so no build
// of the program compiles a hook of the tests; the feature `testing` of the runtime turns on the
// one of the platform, whose hooks the tests of the runtime use.
#[test]
fn the_hooks_of_the_tests_are_turned_on_only_by_the_tests() {
    let metadata = metadata();
    let found = testing_outside_the_tests(&metadata);
    assert!(
        found.is_empty(),
        "a dependency that is no dev-dependency turns on `testing` (ADR 0049): {found:?}"
    );
    assert_eq!(
        testing_of(&metadata, RUNTIME),
        ["zendo-platform/testing"],
        "the feature `testing` of the runtime turns on the one of the platform"
    );
}

// ADR 0049: a planted normal or build dependency that turns on `testing` is found; a
// dev-dependency with `testing` and a normal dependency with no feature are not.
#[test]
fn a_hook_of_the_tests_in_a_build_is_found() {
    let need = |name: &str, kind: Option<&str>, features: &[&str]| serde_json::json!({ "name": name, "kind": kind, "features": features });
    let metadata = serde_json::json!({ "packages": [
        { "name": RUNTIME, "dependencies": [
            need(PLATFORM, None, &["testing"]),
            need(PLATFORM, Some("dev"), &["testing"]),
            need(BASE, None, &[]),
        ] },
        { "name": "zendo", "dependencies": [need(RUNTIME, Some("build"), &["testing"])] },
    ] })
    .to_string();
    assert_eq!(
        testing_outside_the_tests(&metadata),
        [
            "zendo-runtime -> zendo-platform (normal)",
            "zendo -> zendo-runtime (build)"
        ]
    );
}
