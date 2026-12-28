//! Chips in the chat input: `⟦label⟧` tokens for a text (a selection, a paste) or a file. The
//! arrows and the delete keys take a chip as one unit.
use super::Composer;
use crate::core::shared::Chip;
use crate::core::shared::agent::Attachment;
use crate::core::shared::chip_text::clean_label;
pub use crate::core::shared::chip_text::{
    CLOSE, OPEN, body_of, chip_ranges, escape, inline, label_of, text_label, unescape, unknown,
};
#[cfg(test)]
use crate::core::shared::chip_text::{PASTE_CHIP_CHARS, file_label, paste_is_chip};
use crate::core::shared::history::SavedChip;
use crate::keys;
use std::path::{Path, PathBuf};

/// The text without the char ranges, in the order of `chip_ranges`.
fn cut(q: &str, ranges: Vec<(usize, usize)>) -> String {
    ranges.into_iter().rev().fold(q.to_string(), |t, (a, b)| {
        t.chars().take(a).chain(t.chars().skip(b)).collect()
    })
}

impl Composer {
    /// Put a chip into the chat input: at the cursor, or at the end. The label is unique.
    pub(in crate::core::agent::conversation::chat_input::composer) fn add_chip(
        &mut self,
        base: String,
        context: Option<String>,
        attach: Option<Attachment>,
        at_end: bool,
    ) -> String {
        let label = self.free_label(&base);
        if at_end {
            self.input.move_to_end();
        }
        // A selection, such as the default question, goes before the space is decided (CLAUDE-86).
        self.input.delete_selection();
        let before = self.input.lines[self.input.row]
            .chars()
            .nth(self.input.col.wrapping_sub(1));
        if self.input.col > 0 && before.is_some_and(|c| !c.is_whitespace()) {
            self.input.type_str(" ");
        }
        self.input.type_str(&format!("{label} "));
        // The marks in a text of a chip are escaped (CLAUDE-61).
        self.chips.push(Chip {
            label: label.clone(),
            context: context.map(|c| escape(c.trim_end_matches('\n'))),
            attach,
        });
        label
    }

    /// `text` and a chip `label` with `context`, before what the input holds: the context goes only
    /// with that text (SPEC-10).
    pub(in crate::core::agent::conversation::chat_input::composer) fn put_first(
        &mut self,
        text: &str,
        label: &str,
        context: &str,
    ) {
        let chip = Chip {
            label: format!("{OPEN}{}{CLOSE}", clean_label(label)),
            context: Some(escape(context)),
            attach: None,
        };
        self.put_back(&format!("{text} {}", super::shown_chip(&chip)));
    }

    /// Questions that go back into the input, before what it holds: each chip in them is a chip
    /// again (CLAUDE-34, CLAUDE-62).
    pub(in crate::core::agent::conversation::chat_input::composer) fn put_back(
        &mut self,
        shown: &str,
    ) {
        let rest = self.input.take();
        let chars: Vec<char> = shown.chars().collect();
        let at = chip_ranges(shown).into_iter().fold(0, |at, (a, b)| {
            self.input
                .type_str(&chars[at..a].iter().collect::<String>());
            let content: String = chars[a + 1..b - 1].iter().collect();
            let body = unescape(body_of(&content));
            let file = body
                .strip_prefix('@')
                .filter(|p| !p.contains('\n'))
                .map(|p| Attachment::of(PathBuf::from(p)));
            let context = file.is_none().then_some(body);
            self.add_chip(label_of(&content), context, file, false);
            b
        });
        self.input.type_str(&chars[at..].iter().collect::<String>());
        if !rest.is_empty() {
            self.input.type_str(&format!("\n{rest}"));
        }
    }

    /// A pasted text as a chip at the cursor that starts with the text; the text goes as context
    /// (CLAUDE-42). Its source line names no label: a label has marks (CLAUDE-61).
    pub(in crate::core::agent::conversation::chat_input::composer) fn paste_chip(
        &mut self,
        text: &str,
    ) -> String {
        let quoted: Vec<String> = text
            .trim_matches('\n')
            .lines()
            .map(|l| format!("> {l}"))
            .collect();
        self.add_chip(
            text_label(text),
            Some(format!("Text that the user pasted:\n{}", quoted.join("\n"))),
            None,
            false,
        )
    }

    /// `⟦base⟧`, or `⟦base 2⟧`, `⟦base 3⟧`… when a chip in the input has it.
    fn free_label(&self, base: &str) -> String {
        // A label has no marks of its own and no `\` at its end: they would end the chip or
        // escape its end (CLAUDE-61).
        let base = clean_label(base);
        let taken = |l: &str| self.chips.iter().any(|c| c.label == l);
        (1..)
            .map(|n| {
                if n == 1 {
                    format!("{OPEN}{base}{CLOSE}")
                } else {
                    format!("{OPEN}{base} {n}{CLOSE}")
                }
            })
            .find(|l| !taken(l))
            .expect("a free label")
    }

    /// The chip of the image at `path` gets a free label made from its name `name`, while the chip
    /// is there (CLAUDE-38, CLAUDE-47).
    pub(in crate::core::agent::conversation::chat_input::composer) fn label_image(
        &mut self,
        path: &Path,
        name: &str,
    ) {
        let image = |c: &&Chip| matches!(&c.attach, Some(Attachment::Image(p)) if p == path);
        if let Some(old) = self.chips.iter().find(image).map(|c| c.label.clone()) {
            self.rename_chip(&old, &format!("Image: {name}"));
        }
    }

    /// Label the chip `old` with a free label from `base`, in the input and in the chips; the
    /// cursor stays at its place in the text.
    fn rename_chip(&mut self, old: &str, base: &str) {
        let new = self.free_label(base);
        let Some(row) = self.input.lines.iter().position(|l| l.contains(old)) else {
            return;
        };
        let line = &self.input.lines[row];
        let start = line[..line.find(old).unwrap_or(0)].chars().count();
        if row == self.input.row && self.input.col > start {
            self.input.col = (self.input.col + new.chars().count())
                .saturating_sub(old.chars().count())
                .max(start);
        }
        self.input.lines[row] = line.replacen(old, &new, 1);
        self.chips
            .iter_mut()
            .filter(|c| c.label == old)
            .for_each(|c| c.label = new.clone());
    }

    /// The chip that ends at the cursor, or starts at it.
    fn chip_at(&self, before: bool) -> Option<(usize, usize)> {
        let col = self.input.col;
        chip_ranges(&self.input.lines[self.input.row])
            .into_iter()
            .find(|(a, b)| if before { *b == col } else { *a == col })
    }

    /// Left, right, backspace and delete in the chat input: a chip is one unit. True when it was a chip.
    pub(in crate::core::agent::conversation::chat_input::composer) fn chip_key(
        &mut self,
        act: keys::ChatAct,
    ) -> bool {
        use crate::keys::ChatAct;
        let range = match act {
            ChatAct::Left | ChatAct::Backspace => self.chip_at(true),
            ChatAct::Right | ChatAct::Delete => self.chip_at(false),
            _ => None,
        };
        let Some((a, b)) = range else { return false };
        match act {
            ChatAct::Left => self.input.col = a,
            ChatAct::Right => self.input.col = b,
            _ => {
                let line = &mut self.input.lines[self.input.row];
                let label: String = line.chars().skip(a).take(b - a).collect();
                *line = line.chars().take(a).chain(line.chars().skip(b)).collect();
                self.input.col = a;
                self.input.dirty = true;
                self.chips.retain(|c| c.label != label);
            }
        }
        true
    }

    /// What the history keeps of the message in the input: the text with the labels of its text
    /// chips, and those chips; the labels of file and image chips leave the text (HISTORY-7).
    pub fn history_entry(&self) -> (String, Vec<SavedChip>) {
        let text = self.input.text();
        let is_text =
            |c: &Chip| c.attach.is_none() && c.context.is_some() && text.contains(c.label.as_str());
        let kept: Vec<SavedChip> = self
            .chips
            .iter()
            .filter(|c| is_text(c))
            .map(|c| SavedChip {
                label: c.label.clone(),
                text: c.context.clone().unwrap_or_default(),
            })
            .collect();
        let label = |&(a, b): &(usize, usize)| text.chars().skip(a).take(b - a).collect::<String>();
        let drop = chip_ranges(&text)
            .into_iter()
            .filter(|r| !kept.iter().any(|c| c.label == label(r)))
            .collect();
        (cut(&text, drop), kept)
    }

    /// The chip at the cursor: the one the arrows stand on.
    pub fn chip_in_focus(&self) -> Option<(usize, usize, usize)> {
        let (a, b) = self.chip_at(false).or_else(|| self.chip_at(true))?;
        Some((self.input.row, a, b))
    }
}

#[cfg(test)]
#[path = "chips_tests.rs"]
mod tests;
