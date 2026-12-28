//! The steps of write mode on the document of the view, the leave of the view and the exit: what
//! the registry does with the owner of the document that the note pane shows (DOC-32, WRITE-7).
use super::Move;
use super::Step;
use super::editing::CONFLICT;
use super::registry::LargeDocs;
use super::{Large, News, Out, Saved, Writing};

impl LargeDocs {
    /// A step of write mode on the document of the view: the cursor moves with an edit, and the
    /// owner reads the lines of the view; a step that does not go says why.
    pub(super) fn write(&mut self, step: Step, height: usize) -> Vec<Out> {
        let Some(view) = self.view.as_mut() else {
            return Vec::new();
        };
        let Some(owner) = self.owners.get_mut(&view.doc()) else {
            return Vec::new();
        };
        let cmds = match step {
            Step::Done => return self.done(height),
            Step::Start => owner
                .start_write()
                .err()
                .map(|why| vec![Out::Flash(why.into())])
                .unwrap_or_default(),
            Step::Stop | Step::Warn => {
                owner.writing.iter_mut().for_each(|writing| {
                    if step == Step::Stop {
                        writing.turn_off()
                    } else {
                        writing.warn()
                    }
                });
                Vec::new()
            }
            Step::Save => return owner.save(),
            Step::Drop => {
                owner.drop_edits();
                Vec::new()
            }
            Step::Edit(edit) => match owner.edit(view.row(), edit) {
                Ok((row, col)) => {
                    view.moved(
                        Some(Move::Lines(row as isize - view.row() as isize)),
                        height,
                        owner.lines().unwrap_or(0),
                    );
                    owner
                        .writing
                        .iter_mut()
                        .for_each(|writing| writing.place(col));
                    Vec::new()
                }
                Err(why) => vec![Out::Flash(why.into())],
            },
        };
        let (doc, shown) = (view.doc(), view.lines());
        cmds.into_iter().chain(self.show(doc, shown)).collect()
    }

    /// The note pane shows another document: the owner of the view closes. Its edits that are not
    /// saved go to the save first, and the exit waits for its answer (WRITE-7); edits that cannot
    /// be saved over the file on the disk go, and the status line says so (A6W-102).
    pub(super) fn hide(&mut self) -> Vec<Out> {
        let Some(view) = self.view.take() else {
            return Vec::new();
        };
        let doc = view.doc();
        let mut outs = Vec::new();
        if let Some(owner) = self.owners.get_mut(&doc) {
            outs.extend(owner.save());
            // A save runs: the document stays until it and the scan after it end, and the edits
            // typed meanwhile are saved after them (A6W-131).
            if !settled(owner) {
                self.leaving.insert(doc);
                return outs;
            }
            // Edits that cannot be saved over the file, or that wait for a scan that failed, go.
            if owner.writing().is_some_and(Writing::lost_on_close) {
                outs.push(dropped(&mut self.drops, owner));
            }
        }
        outs.extend(self.close(doc));
        outs
    }

    /// Esc: the edits go to the save and write mode ends. Edits that cannot be saved over the file
    /// stay, and the words say so; a second esc drops them (A6W-102).
    fn done(&mut self, height: usize) -> Vec<Out> {
        let stuck = self
            .writing()
            .is_some_and(|writing| writing.conflict() && writing.draft().edits().edited());
        if stuck && !self.writing().is_some_and(Writing::warned) {
            let mut outs = self.write(Step::Warn, height);
            outs.push(Out::Flash(format!("{}: {}", self.shown_name(), CONFLICT)));
            return outs;
        }
        let mut outs = self.write(if stuck { Step::Drop } else { Step::Save }, height);
        outs.extend(self.write(Step::Stop, height));
        outs
    }

    /// The exit: the edits of the document of the view go to the save, and the exit waits for it
    /// (WRITE-7). Edits in no file keep zendo open once, and the words name the file and why; the
    /// second exit leaves without them (WRITE-34, A6W-180, A6W-191).
    pub(super) fn quit(&mut self) -> Vec<Out> {
        let Some(warned) = self.writing().map(Writing::warned) else {
            return Vec::new();
        };
        let Some(why) = self.shown_owner().and_then(Large::in_no_file) else {
            return self.write(Step::Save, 0);
        };
        if warned {
            return Vec::new();
        }
        // A save that failed gets one more try, which the exit waits for (WRITE-7, A6W-202).
        if self.shown_owner().is_some_and(Large::retries) {
            return self.write(Step::Save, 0);
        }
        let mut outs = self.write(Step::Warn, 0);
        outs.push(Out::Flash(in_no_file_words(&self.shown_name(), why)));
        outs.push(Out::Stays);
        outs
    }

    /// The writes of the exit ended, or its time limit did: each document whose edits in no file
    /// still wait for their save, which runs or waits for the scan after a save that wrote, keeps
    /// zendo open once, and the words name its file and why. The save goes on;
    /// the edits typed after the words are named again by the next quit, and a quit that the
    /// words named leaves without the edits (DOC-36, WRITE-34).
    pub(super) fn settle(&mut self) -> Vec<Out> {
        let words: Vec<String> = self
            .owners
            .values_mut()
            .filter(|owner| !settled(owner) && owner.writing().is_some_and(outlasted))
            .filter_map(|owner| {
                owner.writing.iter_mut().for_each(Writing::outlast);
                let name = owner.path.file_name().unwrap_or_default();
                let why = owner.in_no_file()?;
                Some(in_no_file_words(&name.to_string_lossy(), why))
            })
            .collect();
        if words.is_empty() {
            return Vec::new();
        }
        vec![Out::Flash(words.join("; ")), Out::Stays]
    }

    /// The name of the file of the document of the view.
    pub(super) fn shown_name(&self) -> String {
        self.view
            .as_ref()
            .and_then(|view| view.path().file_name())
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned()
    }
}

/// The words of the edits of the file `name` in no file, for the reason `why`, after the first
/// quit: the second quit leaves without them (WRITE-34, FAIL-4).
pub(super) fn in_no_file_words(name: &str, why: &str) -> String {
    format!("{name}: the edits are in no file: {why}; quit again to leave without them")
}

/// Whether `owner` waits for nothing before it closes: no save of it runs, or its draft waits for
/// the scan after a save while no scan runs, as that scan failed, also after its tries, and a
/// document that does not show is not scanned again (A6W-150, A6W-170).
pub(super) fn settled(owner: &Large) -> bool {
    let stuck = owner.writing().is_some_and(Writing::waits_for_scan) && !owner.scanning();
    !owner.writing().is_some_and(Writing::saving) || stuck
}

/// Whether the time limit of the exit outlasts the save of `writing` now: edits are in no file,
/// and no earlier time limit named them (DOC-36).
fn outlasted(writing: &Writing) -> bool {
    writing.lost_on_close() && !writing.late()
}

/// The words of edits of `owner` that are dropped: they could not be saved over the file.
pub(super) fn dropped(drops: &mut u64, owner: &Large) -> Out {
    *drops += 1;
    let name = owner
        .path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    Out::Flash(format!(
        "{name}: the edits that were not saved are dropped: they could not be saved over the file on the disk"
    ))
}

/// The words of a save that did not write; a backup that waits shows its question.
pub(super) fn saved_words(news: &News) -> Option<String> {
    let News::Saved { path, answer, .. } = news else {
        return None;
    };
    let name = path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    Some(match answer {
        Ok(Saved::Written(_)) => return None,
        Ok(Saved::Waits(_)) => {
            format!("{name}: not saved: {name}~~ waits for the choice of the version that stays")
        }
        Ok(Saved::Changed) => format!("{name}: {CONFLICT}"),
        Err(error) => format!("{name}: not saved: {error}"),
    })
}

#[cfg(test)]
#[path = "steps_tests.rs"]
mod tests;
