//! MODEL-2, COMMAND-6: the model keeps no command. A command waits in the context of one step,
//! `Commands`, which `update` makes and returns; a field that holds one, or a function that takes
//! them out of the model, keeps it longer than the step.

use super::{CORE, code};
use std::path::PathBuf;
use syn::visit;
use syn::visit::Visit;

/// The fields that hold commands and the functions that take them out, in one file: a command
/// that waits in the model for the end of the step.
struct Waiting {
    path: PathBuf,
    found: Vec<String>,
}

impl Waiting {
    fn found(&mut self, kind: &str, name: String) {
        self.found.push(format!("{kind} {name}"));
    }
}

impl<'ast> Visit<'ast> for Waiting {
    // `Commands` of `commands.rs` is the context of one step, which `update` makes and returns,
    // and a command of a component (`Cmd`) carries what it asks: not the model.
    fn visit_item_struct(&mut self, item: &'ast syn::ItemStruct) {
        let step = item.ident == "Commands" && self.path.ends_with("src/core/app/commands.rs");
        if !step && item.ident != "Cmd" {
            visit::visit_item_struct(self, item);
        }
    }

    // A message, an out or a command carries commands by design: it keeps none. Any other enum
    // is a part of the model.
    fn visit_item_enum(&mut self, item: &'ast syn::ItemEnum) {
        let name = item.ident.to_string();
        if !["Msg", "Out", "Cmd"].iter().any(|end| name.ends_with(end)) {
            visit::visit_item_enum(self, item);
        }
    }

    fn visit_field(&mut self, field: &'ast syn::Field) {
        // A command in any type of the field: a list, a queue, an option, a tuple.
        let mut names = CommandTypes {
            in_music: self.path.starts_with("src/runtime/media/music"),
            found: false,
        };
        names.visit_type(&field.ty);
        if names.found {
            self.found(
                "field",
                field.ident.as_ref().map_or("_".into(), ToString::to_string),
            );
        }
        visit::visit_field(self, field);
    }

    fn visit_signature(&mut self, sig: &'ast syn::Signature) {
        if ["take_out", "take_asks", "take_clip", "take_command"]
            .contains(&sig.ident.to_string().as_str())
        {
            self.found("fn", sig.ident.to_string());
        }
    }
}

/// A type that names a command of the runtime, or an ask of the board or the music (`Ask` alone
/// in `src/runtime/media/music`, else `music::Ask`; the `Ask` of the agent is a question, no
/// command).
struct CommandTypes {
    in_music: bool,
    found: bool,
}

impl<'ast> Visit<'ast> for CommandTypes {
    fn visit_path(&mut self, path: &'ast syn::Path) {
        let names: Vec<String> = path.segments.iter().map(|s| s.ident.to_string()).collect();
        let last = names.last().map_or("", String::as_str);
        let music = self.in_music || names.iter().any(|n| n == "music");
        self.found |=
            ["Cmd", "TermCmd", "FindCmd", "BoardAsk"].contains(&last) || (last == "Ask" && music);
        visit::visit_path(self, path);
    }
}

// MODEL-2, COMMAND-6: the commands of a step live in the context of `update`, not in the model:
// no field holds a list of commands, and no function takes them out of the model. Strict: the
// table "long_queues", the queues that wait longer than a step, stays empty (ADR 0050).
#[test]
fn the_model_holds_no_command() {
    let found: Vec<String> = code(&[CORE[0], CORE[1], "src/runtime/media/music"])
        .iter()
        .flat_map(|(path, text)| {
            let mut waiting = Waiting {
                path: path.clone(),
                found: vec![],
            };
            waiting.visit_file(&syn::parse_file(text).expect("a source file of the core parses"));
            waiting
                .found
                .into_iter()
                .map(move |what| format!("{}: {what}", path.display()))
        })
        .collect();
    assert!(
        found.is_empty(),
        "the model keeps commands (`long_queues` is empty):\n{}",
        found.join("\n")
    );
}
