//! The lists of the find panel from values (COMP-4, CORE-4): the answers of the worker, the titles
//! and the library come as messages, and the test checks the message `Listed` that the panel makes
//! of them, with no other component, no file, no thread and no wait.
use super::{DateTime, Find, Library, Local, Msg, PathBuf, listed};
use crate::core::find::msg::News;
use crate::docs::find_rules::FindRules;
use crate::docs::grep::{Hit, Out, Snippet};

/// A find panel open over the repository `/r`, as the root opens it with this root, with the
/// number of its open and of its last query, and the library that the root gives its lists: the
/// recent files, the documents, the open document.
struct Panel {
    find: Find,
    open: u64,
    seq: u64,
    notes: PathBuf,
    recent: Vec<(PathBuf, DateTime<Local>, bool)>,
    /// How many of the recent files count by their place (FIND-61).
    places: usize,
}

impl Panel {
    /// The panel over `/r`, with the notes in `notes`; a notes folder outside `/r` is a notes repo,
    /// which the walk takes as a root too.
    fn new(notes: &str) -> Self {
        let outside = (!notes.starts_with("/r/")).then(|| PathBuf::from(notes));
        let roots = std::iter::once(PathBuf::from("/r"))
            .chain(outside.clone())
            .collect();
        let dirs = std::iter::once(PathBuf::from(notes))
            .chain(outside)
            .collect();
        let mut find = Find::default();
        // The start gives the rules of `[find]` of the settings (FIND-57).
        find.update(Msg::Rules(Box::new(FindRules::of(&Default::default()))));
        let opened = find.update(Msg::Open {
            seed: String::new(),
            patterns: Vec::new(),
            roots: (roots, dirs),
            plugins: "/r/syntaxes".into(),
            settings: ("/r/zendo-config.toml".into(), Default::default()),
            code: None,
        });
        let open = opened
            .iter()
            .find_map(|o| {
                if let crate::core::find::Out::Do(crate::core::find::Cmd::Worker(
                    crate::core::find::WorkerCmd::Walk { open, .. },
                )) = o
                {
                    Some(*open)
                } else {
                    None
                }
            })
            .expect("the walk");
        Self {
            find,
            open,
            seq: 0,
            notes: notes.into(),
            recent: Vec::new(),
            places: 50,
        }
    }

    /// A message of the find panel, as its parent gives it: the number of the search that it
    /// starts, if any, is the query now, and a file that it tells is the most recent goes first in
    /// the recent files, as the root keeps them (FIND-4).
    fn find(&mut self, msg: Msg) {
        for out in self.find.update(msg) {
            match out {
                crate::core::find::Out::Do(crate::core::find::Cmd::Worker(
                    crate::core::find::WorkerCmd::Search { seq, .. },
                )) => self.seq = seq,
                crate::core::find::Out::Recent(path) => self
                    .recent
                    .insert(0, (path, crate::testing::now().local, true)),
                _ => {}
            }
        }
    }

    /// What the worker sent.
    fn found(&mut self, out: Out) {
        self.find(Msg::News(News::Found(out)));
    }

    /// The walk read the rules `toml` of `[find]`.
    fn rules(&mut self, toml: &str) {
        let rules = Box::new(FindRules::of(&toml::from_str(toml).expect("the rules")));
        self.found(Out::Rules {
            open: self.open,
            rules,
        });
    }

    /// The walk found the files `paths`.
    fn files(&mut self, paths: &[&str]) {
        let files: Vec<PathBuf> = paths.iter().map(PathBuf::from).collect();
        let roots = [PathBuf::from("/r"), self.notes.clone()];
        let lower = files
            .iter()
            .map(|p| crate::docs::grep::shown_of(&roots, p).to_lowercase())
            .collect();
        self.found(Out::Files {
            open: self.open,
            files: files.into(),
            lower,
        });
    }

    /// The user types the query `q`.
    fn query(&mut self, q: &str) {
        self.find(Msg::Paste(q.into()));
        self.find(Msg::Run);
    }

    /// The titles of `paths` came, each a text file.
    fn titles(&mut self, paths: &[&str]) {
        self.find(Msg::News(News::Titles(
            paths
                .iter()
                .map(|p| (PathBuf::from(p), format!("Title of {p}"), true))
                .collect(),
        )));
    }

    /// The message `Listed` of the panel now, made of the library of the panel: no document and no
    /// open one.
    fn listed(&self) -> Listed {
        let library = Library {
            recent: self.recent.clone(),
            notes: Vec::new(),
            open: None,
            places: self.places,
        };
        let Msg::Listed {
            counts,
            cut,
            items,
            wanted,
            last,
        } = listed(&self.find, &library)
        else {
            panic!("the list")
        };
        let paths = items.iter().map(|i| i.path.display().to_string()).collect();
        let marks = items
            .iter()
            .map(|i| {
                (
                    i.path_hits.clone(),
                    i.snippets.iter().map(|s| s.text.clone()).collect(),
                )
            })
            .collect();
        let wanted = wanted.iter().map(|p| p.display().to_string()).collect();
        Listed {
            counts,
            cut,
            paths,
            marks,
            wanted,
            last: last.map(|p| p.display().to_string()),
        }
    }
}

/// The marks of a row: the match in its path, and the lines of its text.
type Marks = (Vec<(usize, usize)>, Vec<String>);

/// The message `Listed`, with the paths of its rows and the marks of each row.
#[derive(Debug, PartialEq)]
struct Listed {
    counts: [usize; 4],
    cut: [bool; 4],
    paths: Vec<String>,
    marks: Vec<Marks>,
    wanted: Vec<String>,
    last: Option<String>,
}

/// A match in the text of `path` with `count` hits and the line `line`.
fn hit(path: &str, count: usize, line: &str) -> Hit {
    Hit {
        path: path.into(),
        count,
        exact: false,
        snippets: vec![Snippet {
            line: 2,
            text: line.into(),
            hits: vec![],
        }],
    }
}

// FIND-61, FIND-63: in rank each mode shows at most `rank_by_path` matches by path, first, and
// `rank_by_text` matches in the text of the other files, the most hits first; a limit that leaves out
// matches cuts the mode and All; the rows wait for their titles.
#[test]
fn the_limits_of_rank_cut_the_modes() {
    let mut p = Panel::new("/r/docs/notes");
    p.rules("rank_by_path = 1\nrank_by_text = 1");
    p.files(&[
        "/r/docs/c.md",
        "/r/docs/d.md",
        "/r/docs/zebra-a.md",
        "/r/docs/zebra-b.md",
    ]);
    p.query("zebra");
    p.found(Out::Hits {
        seq: p.seq,
        hits: vec![
            hit("/r/docs/d.md", 1, "a zebra"),
            hit("/r/docs/c.md", 3, "zebra zebra zebra"),
            hit("/r/docs/zebra-b.md", 1, "zebra"),
        ],
    });
    let before = p.listed();
    assert_eq!(
        (before.counts, before.cut),
        ([0, 2, 0, 2], [false, true, false, true])
    );
    assert!(
        before.paths.is_empty() && before.wanted == ["/r/docs/c.md", "/r/docs/zebra-a.md"],
        "{before:?}"
    );
    p.titles(&["/r/docs/c.md", "/r/docs/zebra-a.md"]);
    let listed = p.listed();
    assert_eq!(
        listed.paths,
        ["/r/docs/zebra-a.md", "/r/docs/c.md"],
        "the match by path first, then the most hits"
    );
    assert_eq!(
        (listed.counts, listed.cut, listed.last.as_deref()),
        (
            [0, 2, 0, 2],
            [false, true, false, true],
            Some("/r/docs/c.md")
        )
    );
    assert_eq!(listed.marks[1].1, ["zebra zebra zebra"]);
}

// FIND-51, FIND-52, FIND-53: the rules of `[find]` give the modes: an include takes a file into a
// mode, an exclude of a mode keeps it out, `[find] exclude` keeps it out of every mode, and a file
// shows in each mode whose rules take it.
#[test]
fn the_rules_of_find_give_the_modes() {
    let mut p = Panel::new("/r/docs/notes");
    p.rules("exclude = { ext = [\"log\"] }\n[docs]\ninclude = { glob = [\"src/**\"] }\n[code]\nexclude = { glob = [\"src/gen/**\"] }");
    p.files(&[
        "/r/docs/notes/z.md",
        "/r/docs/z.md",
        "/r/src/gen/z.rs",
        "/r/src/z.txt",
        "/r/z.log",
    ]);
    p.query("z");
    p.titles(&["/r/docs/z.md", "/r/src/gen/z.rs", "/r/src/z.txt"]);
    let listed = p.listed();
    assert_eq!(
        listed.counts,
        [1, 3, 1, 4],
        "Notes, Docs with the include, Code without its exclude, All without z.log"
    );
    assert_eq!(
        listed.paths,
        ["/r/docs/z.md", "/r/src/gen/z.rs", "/r/src/z.txt"],
        "Docs"
    );
}

// FIND-62, FIND-68, FIND-74, FIND-65: in dir the rows are the files of the pages that came, one row
// for each file in the order of the paths component by component, with the match in the path marked
// and the lines of the text; a file after the stop shows in no list; `+` waits for the end.
#[test]
fn dir_lists_the_pages_in_the_order_of_the_paths() {
    let mut p = Panel::new("/r/docs/notes");
    p.rules("sort = \"dir\"\npage = 2");
    p.files(&[
        "/r/docs/a-c.md",
        "/r/docs/a/b.md",
        "/r/docs/b-zebra.md",
        "/r/docs/zz-zebra.md",
    ]);
    p.query("zebra");
    let hits = vec![
        hit("/r/docs/a-c.md", 1, "c zebra"),
        hit("/r/docs/a/b.md", 2, "b zebra"),
    ];
    p.found(Out::Page {
        seq: p.seq,
        fill: None,
        from: 0,
        to: 3,
        paths: vec!["/r/docs/b-zebra.md".into()],
        hits,
        end: false,
    });
    p.titles(&["/r/docs/a-c.md", "/r/docs/a/b.md", "/r/docs/b-zebra.md"]);
    let listed = p.listed();
    assert_eq!(
        listed.paths,
        ["/r/docs/a/b.md", "/r/docs/a-c.md", "/r/docs/b-zebra.md"],
        "not zz-zebra.md after the stop"
    );
    assert_eq!(
        listed.marks,
        [
            (vec![], vec!["b zebra".to_string()]),
            (vec![], vec!["c zebra".to_string()]),
            (vec![(7, 12)], vec![])
        ]
    );
    assert_eq!(
        (listed.counts, listed.last.as_deref()),
        ([0, 3, 0, 3], Some("/r/docs/b-zebra.md"))
    );
    assert_eq!(p.find.cut(), [true; 4], "+ until the end");
}

// FIND-62, FIND-18: in dir a note of the notes repo outside the repository sorts as `notes/…`,
// beside a file of the repository with the same path, and both show in All.
#[test]
fn dir_keeps_a_note_beside_a_file_of_the_same_path() {
    let mut p = Panel::new("/n");
    p.rules("sort = \"dir\"");
    p.files(&["/n/x-zebra.md", "/r/a-zebra.md", "/r/notes/x-zebra.md"]);
    p.query("zebra");
    let paths = vec![
        "/r/a-zebra.md".into(),
        "/r/notes/x-zebra.md".into(),
        "/n/x-zebra.md".into(),
    ];
    p.found(Out::Page {
        seq: p.seq,
        fill: None,
        from: 0,
        to: 3,
        paths,
        hits: vec![],
        end: true,
    });
    p.find(Msg::Mode { back: false });
    p.find(Msg::Mode { back: false });
    p.titles(&["/n/x-zebra.md", "/r/a-zebra.md", "/r/notes/x-zebra.md"]);
    let listed = p.listed();
    assert_eq!(
        listed.paths,
        ["/r/a-zebra.md", "/n/x-zebra.md", "/r/notes/x-zebra.md"]
    );
    assert_eq!(listed.counts, [1, 2, 0, 3]);
}

// FIND-69, FIND-2: an empty query lists the recent files, also in dir.
#[test]
fn an_empty_query_lists_the_recent_files_in_dir() {
    let mut p = Panel::new("/r/docs/notes");
    p.find(Msg::Seen("/r/docs/r.md".into()));
    p.rules("sort = \"dir\"");
    p.files(&["/r/docs/r.md", "/r/docs/s.md"]);
    p.titles(&["/r/docs/r.md"]);
    let listed = p.listed();
    assert_eq!(
        (listed.counts, listed.paths),
        ([0, 1, 0, 1], vec!["/r/docs/r.md".to_string()])
    );
}

// FIND-61: in rank the recent files that match by path come first, by their place, as many as
// zendo keeps; a recent file past them sorts after the files that are not recent, by its place,
// and a file that the state names twice has its last place, as when the state on disk keeps more
// than zendo keeps.
#[test]
fn only_the_places_that_count_sort_first() {
    let names = ["a", "b", "c", "d", "e"].map(|n| format!("/r/docs/{n}-zebra.md"));
    let paths: Vec<&str> = names.iter().map(String::as_str).collect();
    let mut p = Panel::new("/r/docs/notes");
    p.rules("rank_by_path = 9");
    p.files(&paths);
    p.query("zebra");
    p.titles(&paths);
    let at = crate::testing::now().local;
    let recent = |p: &mut Panel, of: &[&str]| {
        p.recent = of
            .iter()
            .map(|n| (PathBuf::from(format!("/r/docs/{n}-zebra.md")), at, true))
            .collect()
    };
    let order = |p: &Panel| {
        p.listed()
            .paths
            .iter()
            .map(|path| path["/r/docs/".len()..][..1].to_string())
            .collect::<Vec<_>>()
    };
    recent(&mut p, &["c", "e", "d", "b"]);
    assert_eq!(order(&p), ["c", "e", "d", "b", "a"], "each place counts");
    p.places = 1;
    assert_eq!(
        order(&p),
        ["c", "a", "e", "d", "b"],
        "a place past the limit after the others, by its place"
    );
    recent(&mut p, &["c", "b", "c"]);
    p.places = 2;
    assert_eq!(
        order(&p),
        ["b", "a", "c", "d", "e"],
        "the last place of a file named twice"
    );
}
