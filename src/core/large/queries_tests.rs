use super::super::registry::{LargeDocs, Msg};
use super::super::{Cmd, Edit, News, Out, Row, Scan, Step};
use crate::core::shared::large_draw::Draw;
use crate::text::windows::{LineIndex, Shape};
use std::path::Path;

const SHAPE: Shape = Shape {
    budget: 1024,
    margin: 4,
};

/// The scan that `outs` asks for.
fn scan_in(outs: &[Out]) -> Cmd {
    outs.iter()
        .find_map(|out| match out {
            Out::Do(ask @ Cmd::Index { .. }) => Some(ask.clone()),
            _ => None,
        })
        .expect("a scan")
}

/// The good answer to the scan `ask` of a file of `lines` lines.
fn indexed(ask: &Cmd, lines: usize) -> Msg {
    let Cmd::Index { doc, ticket, .. } = ask.clone() else {
        panic!("not a scan: {ask:?}")
    };
    let mut index = LineIndex::new(64);
    index.push("line\n".repeat(lines).as_bytes());
    let scan = Scan {
        index,
        ..Scan::default()
    };
    Msg::News(News::Indexed {
        doc,
        ticket,
        answer: Ok(Box::new(scan)),
        grown: false,
        more: false,
    })
}

/// Answers each read among `outs` with the bytes of `file`, as the runtime does.
fn read_all(docs: &mut LargeDocs, outs: Vec<Out>, file: &str) {
    for out in outs {
        if let Out::Do(Cmd::Read {
            doc,
            part,
            ticket,
            read,
            ..
        }) = out
        {
            let end = (read.bytes.end as usize).min(file.len());
            let answer = Ok(file.as_bytes()[read.bytes.start as usize..end].to_vec());
            let news = News::Read {
                doc,
                part,
                ticket,
                read,
                answer,
                grown: false,
            };
            docs.update(Msg::News(news));
        }
    }
}

/// A step of write mode on the document of the view.
fn write(docs: &mut LargeDocs, step: Step) -> Vec<Out> {
    docs.update(Msg::Write { step, height: 10 })
}

/// A view of `/docs/a.md`, 10 lines high, and the scan that its open asks for.
fn viewed() -> (LargeDocs, Cmd) {
    let mut docs = LargeDocs::default();
    let outs = docs.update(Msg::View {
        path: "/docs/a.md".into(),
        shape: SHAPE,
        height: 10,
    });
    let scan = scan_in(&outs);
    (docs, scan)
}

// COMP-2, COMP-4, A6W-120: the parent asks the large documents whether a read view is open and of
// which file, and for the lines of its document, as plain facts; the lines show once a scan that
// started after the last open counted them.
#[test]
fn the_view_and_its_lines_are_told_as_facts() {
    let docs = LargeDocs::default();
    let a = Path::new("/docs/a.md");
    assert_eq!(
        (docs.viewing(), docs.shows(a), docs.counted()),
        (false, false, None)
    );
    let (mut docs, scan) = viewed();
    assert!(docs.viewing() && docs.shows(a) && !docs.shows(Path::new("/docs/b.md")));
    assert_eq!(docs.counted(), None, "no scan counted the lines yet");
    docs.update(indexed(&scan, 7));
    assert_eq!(docs.counted(), Some(7));
    let again = docs.update(Msg::Reopen("/docs/a.md".into()));
    assert_eq!(docs.counted(), None, "the scan of the new open runs");
    docs.update(indexed(&scan_in(&again), 9));
    assert_eq!(docs.counted(), Some(9));
    docs.update(Msg::Hide);
    assert_eq!(
        (docs.viewing(), docs.shows(a), docs.counted()),
        (false, false, None)
    );
}

// COMP-1, VIEW-1, DOC-34: the view of the large documents gives what the screen draws as plain
// data: no rows while no view shows, and a loading row for each line that no window holds yet.
#[test]
fn the_draw_is_plain_data_of_the_view() {
    assert_eq!(LargeDocs::default().draw(3), Draw::default());
    let (mut docs, scan) = viewed();
    docs.update(indexed(&scan, 7));
    let draw = docs.draw(3);
    assert_eq!(draw.rows, vec![Row::Loading; 3]);
    assert_eq!(
        (draw.cursor, draw.failed.as_str(), draw.caret),
        (Some(0), "", None)
    );
}

// COMP-4, WRITE-9: edits of the document of the view wait for their autosave until a save asks
// for them; an edit typed while the save runs waits for that save, not for the autosave.
#[test]
fn the_autosave_waits_for_edits_that_no_save_asked_for() {
    let (mut docs, scan) = viewed();
    let reads = docs.update(indexed(&scan, 7));
    read_all(&mut docs, reads, &"line\n".repeat(7));
    assert!(!docs.autosave_waits(), "no write mode");
    write(&mut docs, Step::Start);
    write(&mut docs, Step::Edit(Edit::Type('z')));
    assert!(docs.autosave_waits(), "an edit waits");
    write(&mut docs, Step::Save);
    assert!(!docs.autosave_waits(), "the save asked for it");
    write(&mut docs, Step::Edit(Edit::Type('y')));
    assert!(!docs.autosave_waits(), "the save runs");
}
