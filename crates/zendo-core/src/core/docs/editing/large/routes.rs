//! The answers of the runtime in the registry of the large documents (A6W-26): each goes to the
//! owner of its document, a backup that a save met goes up to the parent, and a document that the
//! note pane left closes once its saves end (A6W-131).
use super::steps::{dropped, saved_words, settled};
use super::view::View;
use super::{Large, LargeDocs, News, Out, Saved, Writing};

impl LargeDocs {
    /// An answer of the runtime goes to the owner of its document; an answer for a document that
    /// closed is dropped. The answer of a save gets the lines of the view (`Large::saved`). A
    /// document that the note pane left closes once no save of it runs; edits that its saves
    /// could not write go, and the status line says so (A6W-131).
    pub(super) fn answer(&mut self, msg: News) -> Vec<Out> {
        let said = saved_words(&msg);
        let refused = match (&msg, &said) {
            (News::Saved { path, .. }, Some(why)) => Some(Out::Refused {
                path: path.clone(),
                why: why.clone(),
            }),
            _ => None,
        };
        let (was, drops) = (
            self.shown_owner().and_then(Large::in_no_file).is_some(),
            self.dropped.len(),
        );
        let mut outs = self.answered(msg);
        // An answer that leaves the edits in no file says so: a scan that makes them a conflict, a
        // scan after a save that fails (A6W-102, A6W-132, A6W-190).
        let lost = (!was)
            .then(|| self.shown_owner().and_then(Large::in_no_file))
            .flatten()
            .map(|why| format!("{}: the edits are in no file: {why}", self.shown_name()));
        let words = said.or(lost);
        let stays = words.is_some() || self.dropped.len() > drops;
        // A save that did not write is a refusal that a quit that waits shows (WRITE-43).
        outs.extend(refused);
        outs.extend(words.map(Out::Flash));
        outs.extend(stays.then_some(Out::Stays));
        outs
    }

    /// The outs of the answer `msg`, with the backup that a save met.
    fn answered(&mut self, msg: News) -> Vec<Out> {
        // A backup that a save met waits for the choice also when the document closed while the
        // save ran: the answer of a cancelled save may still come (COMP-3, WRITE-26).
        let backup = match &msg {
            News::Saved {
                answer: Ok(Saved::Waits(waiting)),
                ..
            } => Some(Out::Backup(waiting.clone())),
            _ => None,
        };
        backup.into_iter().chain(self.answer_of(msg)).collect()
    }

    /// The outs of the owner that takes the answer `msg`, none when its document closed.
    fn answer_of(&mut self, msg: News) -> Vec<Out> {
        let doc = msg.doc();
        let shown = self
            .view
            .as_ref()
            .filter(|view| view.doc() == doc)
            .map_or(0..0, View::lines);
        let Some(owner) = self.owners.get_mut(&doc) else {
            return Vec::new();
        };
        let mut outs = match msg {
            News::Saved { ticket, answer, .. } => owner.saved(ticket, &answer, shown),
            msg => owner.update(msg),
        };
        if !self.leaving.contains(&doc) || !settled(owner) {
            return outs;
        }
        if owner.writing().is_some_and(Writing::lost_on_close) {
            outs.extend(dropped(&mut self.dropped, owner));
        }
        self.leaving.remove(&doc);
        outs.extend(self.close(doc));
        outs
    }
}
