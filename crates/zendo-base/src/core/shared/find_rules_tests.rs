use super::{FindConfig, FindRules, Order, Verdict, problems};

fn rules(toml: &str) -> FindRules {
    FindRules::of(&toml::from_str::<FindConfig>(toml).unwrap())
}

// FIND-55: the first rule that matches wins: `[find] exclude`, the exclude of the mode, the
// include of the mode, the default.
#[test]
fn the_first_rule_that_matches_wins() {
    let r = rules(
        "exclude = { ext = [\"lock\"] }\n[code]\ninclude = { ext = [\"lock\", \"avsc\", \"dat\"] }\nexclude = { ext = [\"avsc\"] }\n",
    );
    assert_eq!(r.verdicts("a.lock")[2], Verdict::Out);
    assert_eq!(r.verdicts("b.avsc")[2], Verdict::Out);
    assert_eq!(r.verdicts("d.dat")[2], Verdict::In);
    assert_eq!(
        r.verdicts("d.dat")[1],
        Verdict::Default,
        "the include of Code is not of Docs"
    );
    assert!(r.included("d.dat") && !r.included("a.lock"));
}

// FIND-56: an ext matches the longest end of the name and the whole name, in any letter case; a
// glob matches the whole path, `*` within one folder, `**` across folders; a glob that does not
// compile costs only itself.
#[test]
fn a_rule_matches_by_ext_and_by_glob() {
    let r = rules(
        "[code]\nexclude = { ext = [\".pb.txt\", \"Makefile\"], glob = [\"*.rs\", \"gen/**\", \"[bad\"] }\n",
    );
    let out = |p: &str| r.verdicts(p)[2] == Verdict::Out;
    assert!(out("x/a.pb.txt") && out("x/A.PB.TXT") && out("x/makefile"));
    assert!(!out("b.txt"));
    assert!(
        out("top.rs") && !out("src/deep.rs"),
        "`*` within one folder"
    );
    assert!(out("gen/a/b.go"), "`**` across folders");
    assert!(!out("notes/gen.rs") && out("gen/x"));
}

// CMD-17, FIND-51: a part of `[find]` with an error costs only itself: the other rules stay.
#[test]
fn a_bad_rule_costs_only_itself() {
    let r = rules(
        "exclude = { ext = \"lock\" }\n[code]\ninclude = { ext = [\"avsc\"], glob = 3 }\nexclude = { glob = [\"gen/**\"] }\n[docs]\ninclude = 5\n",
    );
    assert_eq!(
        r.verdicts("a.lock")[2],
        Verdict::Default,
        "the bad exclude reads as empty"
    );
    assert_eq!(
        r.verdicts("s.avsc")[2],
        Verdict::In,
        "the good ext of a rule with a bad glob stays"
    );
    assert_eq!(r.verdicts("gen/g.rs")[2], Verdict::Out);
}

// CMD-17, PROFILE-15: each part of `[find]` with an error is named; the good parts give no problem.
#[test]
fn the_errors_of_find_are_named() {
    let v: toml::Value = toml::from_str("exclude = { ext = \"lock\" }\nsorted = 1\n[code]\ninclude = { ext = [\"avsc\"], glob = [\"[bad\"], exts = [] }\nincludes = 1\n[docs]\ninclude = 5\n").unwrap();
    let p = problems(&v);
    assert_eq!(p.len(), 6, "{p:#?}");
    assert!(
        p.iter().any(|e| e.starts_with("find.code.include.exts"))
            && p.iter().any(|e| e.starts_with("find.code.includes"))
    );
    assert!(
        p.iter().any(|e| e.starts_with("find.exclude.ext"))
            && p.iter().any(|e| e.starts_with("find.sorted"))
    );
    assert!(
        p.iter()
            .any(|e| e.starts_with("find.code.include.glob: [bad"))
            && p.iter().any(|e| e.starts_with("find.docs.include"))
    );
    let good: toml::Value = toml::from_str(
        "sort = \"dir\"\nexclude = { glob = [\"a/**\"] }\n[code]\ninclude = { ext = [\"avsc\"] }\n",
    )
    .unwrap();
    assert!(problems(&good).is_empty());
}

// FIND-73, CMD-17: a bad `sort`, `rank_by_path`, `rank_by_text` or `page`, a number below 1 too,
// costs only its own setting: it takes its default, the other settings and rules stay, and the
// problems name it.
#[test]
fn a_bad_order_setting_falls_back() {
    let r = rules(
        "sort = \"up\"\nrank_by_path = 0\nrank_by_text = \"many\"\npage = -3\nexclude = { glob = [\"gen/**\"] }\n",
    );
    assert_eq!(
        (r.order(), r.rank_by_path(), r.rank_by_text(), r.page()),
        (Order::Rank, 50, 200, 100),
        "the defaults"
    );
    assert_eq!(r.verdicts("gen/g.rs")[2], Verdict::Out, "the rules stay");
    let r = rules("sort = \"dir\"\nrank_by_path = 2\nrank_by_text = 1\npage = 7\n");
    assert_eq!(
        (r.order(), r.rank_by_path(), r.rank_by_text(), r.page()),
        (Order::Dir, 2, 1, 7),
        "good values"
    );
    let r = rules("sort = 3\nrank_by_path = 2.5\n");
    assert_eq!(
        (r.order(), r.rank_by_path()),
        (Order::Rank, 50),
        "a value of another type"
    );
    let v: toml::Value =
        toml::from_str("sort = \"up\"\nrank_by_path = 0\nrank_by_text = \"many\"\npage = -3\n")
            .unwrap();
    let p = problems(&v);
    assert_eq!(p.len(), 4, "{p:#?}");
    for key in [
        "find.sort",
        "find.rank_by_path",
        "find.rank_by_text",
        "find.page",
    ] {
        assert!(p.iter().any(|e| e.starts_with(key)), "{key}: {p:#?}");
    }
    let good: toml::Value =
        toml::from_str("sort = \"rank\"\nrank_by_path = 1\nrank_by_text = 300\npage = 20\n")
            .unwrap();
    assert!(problems(&good).is_empty(), "{:#?}", problems(&good));
}
