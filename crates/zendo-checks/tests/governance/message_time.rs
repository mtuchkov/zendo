//! MSG-3, COMP-4 (#316): the check reads the `Msg` enums only, not the `Out` or `Cmd` enums. The
//! time of a message of a component under the jobs of the agent comes
//! as a parameter of its `update`, as the jobs get it from the group; no variant of the `Msg` of
//! the jobs, the recaps, the reviews or the metadata holds a time.

use std::fs;
use syn::visit::{self, Visit};

/// The files of the jobs and of their children.
const FILES: [&str; 4] = [
    "src/core/agent/background_work/jobs.rs",
    "src/core/agent/background_work/recaps.rs",
    "src/core/agent/background_work/reviews.rs",
    "src/core/agent/background_work/meta.rs",
];

/// The types that hold a time.
const TIMES: [&str; 4] = ["Instant", "DateTime", "At", "SystemTime"];

#[derive(Default)]
struct Times(Vec<String>);

impl<'ast> Visit<'ast> for Times {
    fn visit_path_segment(&mut self, segment: &'ast syn::PathSegment) {
        let name = segment.ident.to_string();
        if TIMES.contains(&name.as_str()) {
            self.0.push(name);
        }
        visit::visit_path_segment(self, segment);
    }
}

/// The variants of the `Msg` enum of `file` that hold a time, as `file: Variant`.
fn timed(file: &str) -> Vec<String> {
    let source = fs::read_to_string(zendo_checks::at(file)).unwrap();
    let tree = syn::parse_file(&source).unwrap();
    let messages = tree.items.iter().filter_map(|item| match item {
        syn::Item::Enum(e) if e.ident == "Msg" => Some(e),
        _ => None,
    });
    messages
        .flat_map(|e| e.variants.iter())
        .filter(|variant| {
            let mut times = Times::default();
            times.visit_variant(variant);
            !times.0.is_empty()
        })
        .map(|variant| format!("{file}: {}", variant.ident))
        .collect()
}

// MSG-3, COMP-4 (#316): no message of the jobs or of their children holds a time.
#[test]
fn no_message_of_the_jobs_holds_a_time() {
    let held: Vec<String> = FILES.iter().flat_map(|file| timed(file)).collect();
    assert!(
        held.is_empty(),
        "these variants of `Msg` hold a time; `update` takes it as a parameter (MSG-3):\n{held:#?}"
    );
}

/// The files of the chat input, a child of the agent group.
const CHAT_INPUT: [&str; 3] = [
    "src/core/agent/conversation/chat_input/pane.rs",
    "src/core/agent/conversation/chat_input/window.rs",
    "src/core/agent/conversation/chat_input/composer_msg.rs",
];

// MSG-3, COMP-4 (#310): no message of the chat pane, of its inputs or of the chip window holds a
// time; the double-click takes the time of the update.
#[test]
fn no_message_of_the_chat_input_holds_a_time() {
    let held: Vec<String> = CHAT_INPUT.iter().flat_map(|file| timed(file)).collect();
    assert!(
        held.is_empty(),
        "these variants of `Msg` hold a time; `update` takes it as a parameter (MSG-3):\n{held:#?}"
    );
}
