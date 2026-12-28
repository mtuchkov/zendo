//! Drags of the mouse over the rows of the paragraph of `Alpha` to `Delta` at the width 50, each
//! with the exact text that it selects, both end chars in it, for the keys of read mode that act on
//! the selection right after a drag (NOTE-5, NOTE-6, NOTE-18, NOTE-26). A row that the wrap broke
//! joins the row before it with the space of the break, as the source holds it (PANES-70).
use super::draw;
use zendo::keys::{KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use zendo::runtime::Driver as App;

/// The words of the paragraph: it wraps at the width 50 into the rows `Alpha …`, `Bravo two is
/// here and it goes on for a while.`, `Charlie three is here and it goes on for a`, `while. Delta …`.
pub const WORDS: &str = "Alpha one is here and it goes on for a while. Bravo two is here and \
    it goes on for a while. Charlie three is here and it goes on for a while. Delta four is here \
    and it goes on for a while.";

/// One end of a drag: the row after the row of `Bravo two` (0 or 1), a word of that row, and the
/// char of the word under the pointer.
pub type End = (usize, &'static str, usize);

/// A drag: its name, the char of the press, the char of the release, and the text between them.
pub struct Drag {
    pub name: &'static str,
    pub from: End,
    pub to: End,
    pub text: &'static str,
}

/// Drags that start inside a row or right of its text, which starts on the next row, and end
/// inside a row or right of its text, which ends at the end of that row.
pub const DRAGS: [Drag; 6] = [
    Drag {
        name: "from the middle of a row to the middle of the next",
        from: (0, "two", 0),
        to: (1, "Charlie", 6),
        text: "two is here and it goes on for a while. Charlie",
    },
    Drag {
        name: "within one row",
        from: (0, "two", 0),
        to: (0, "here", 3),
        text: "two is here",
    },
    Drag {
        name: "backwards",
        from: (1, "Charlie", 6),
        to: (0, "two", 0),
        text: "two is here and it goes on for a while. Charlie",
    },
    Drag {
        name: "from the start of a row into a word of the next",
        from: (0, "Bravo", 0),
        to: (1, "three", 2),
        text: "Bravo two is here and it goes on for a while. Charlie thr",
    },
    Drag {
        name: "from right of the text of a row into a word of the next",
        from: (0, "while.", 6),
        to: (1, "three", 2),
        text: "Charlie thr",
    },
    Drag {
        name: "from the middle of a row to right of the text of the next",
        from: (0, "two", 0),
        to: (1, "for a", 6),
        text: "two is here and it goes on for a while. Charlie three is here and it goes on for a",
    },
];

/// The drag `d` over the note on a screen of 50 by 30: the press, the move and the release.
pub fn drag(a: &mut App, d: &Drag) {
    let screen = draw(a, 50, 30);
    let y = screen.iter().position(|r| r.contains("Bravo two")).unwrap();
    assert!(screen[y + 1].contains("Charlie three"), "{screen:#?}");
    let place = |(row, word, at): End| {
        let line = &screen[y + row];
        let x = line[..line.find(word).unwrap()].chars().count() + at;
        (x as u16, (y + row) as u16)
    };
    let (from, to) = (place(d.from), place(d.to));
    let mut mouse = |kind, (column, row): (u16, u16)| {
        a.on_mouse(MouseEvent {
            kind,
            column,
            row,
            modifiers: KeyModifiers::NONE,
        });
    };
    mouse(MouseEventKind::Down(MouseButton::Left), from);
    mouse(MouseEventKind::Drag(MouseButton::Left), to);
    mouse(MouseEventKind::Up(MouseButton::Left), to);
    draw(a, 50, 30);
}

/// The quoted lines after the line that starts with `head`, without their `> `, one per line.
pub fn quoted(text: &str, head: &str) -> String {
    text.lines()
        .skip_while(|l| !l.starts_with(head))
        .skip(1)
        .map_while(|l| l.strip_prefix("> "))
        .collect::<Vec<_>>()
        .join("\n")
}
