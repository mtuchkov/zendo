//! The messages of the children of the jobs that the parents of the jobs give, built here, so that
//! they name no message of a child of the jobs (COMP-5).
use super::{Msg, meta, recaps, reviews};
use crate::core::shared::RecapInput;

/// What the root tells the children of the jobs, built here, so that the parents of the jobs name
/// no message of a child of the jobs (COMP-5).
impl Msg {
    /// After write mode, the file `rel` lacks a title or front matter, or not (NOTE-22).
    pub fn meta_want(rel: String, lacks: bool) -> Msg {
        Msg::Meta(meta::Msg::Want { rel, lacks })
    }

    /// The answer for the file `rel` came, and the file has the text `now`, none when it is not
    /// open (NOTE-23).
    pub fn meta_now(rel: String, now: Option<String>) -> Msg {
        Msg::Meta(meta::Msg::Now { rel, now })
    }

    /// The review key: the second press within the chord asks.
    pub fn review_key() -> Msg {
        Msg::Reviews(reviews::Msg::Key)
    }

    /// The user asked for a review of `rel`.
    pub fn review_ask(rel: String) -> Msg {
        Msg::Reviews(reviews::Msg::Ask(rel))
    }

    /// The open file is `here`: the review of another file goes.
    pub fn review_here(here: Option<String>) -> Msg {
        Msg::Reviews(reviews::Msg::Here(here))
    }

    /// The review turn of `rel` ended with the text `buf`, or failed with `failed`.
    pub fn review_done(rel: String, buf: String, failed: Option<String>) -> Msg {
        Msg::Reviews(reviews::Msg::Done { rel, buf, failed })
    }

    /// The user asked for a recap of `rel`.
    pub fn recap_ask(rel: String, offline: bool) -> Msg {
        Msg::Recaps(recaps::Msg::Ask { rel, offline })
    }

    /// A key or a click came: the recaps wait for an idle user (WORK-12).
    pub fn recap_input() -> Msg {
        Msg::Recaps(recaps::Msg::Input)
    }

    /// The settings turn the automatic recaps off (WORK-18).
    pub fn recap_auto_off() -> Msg {
        Msg::Recaps(recaps::Msg::AutoOff)
    }

    /// Something changed that can give a file a new text.
    pub fn recap_stir() -> Msg {
        Msg::Recaps(recaps::Msg::Stir)
    }

    /// The files for an automatic recap, each with the hash of the text of its recap.
    pub fn recap_auto(candidates: Vec<(String, Option<String>)>) -> Msg {
        Msg::Recaps(recaps::Msg::Auto(candidates))
    }

    /// The runtime read the input of a recap; none: no file needs one, or its file is not there
    /// (WORK-12).
    pub fn recap_read(auto: bool, input: Option<RecapInput>) -> Msg {
        let input = input.map(Box::new);
        Msg::Read(recaps::News::Input { auto, input })
    }
}
