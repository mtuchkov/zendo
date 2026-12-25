//! The commands that read or write the settings of the run, and the questions to the light model:
//! a setting of a button, the keys of an action, the tips, the syntaxes, the link, and the lost
//! changes of a backup. Each function answers with the message of its owner only (COMP-6, ADR
//! 0043); `perform` wraps it.
use crate::agent::api;
use crate::core::app::Setting;
use crate::core::machine::syntax_ask;
use crate::core::screen::rekey::KeysNow;
use crate::core::screen::{rekey as core_rekey, tips as core_tips};
use crate::core::shared::agent::api::Api;
use crate::core::shared::agent::api::{Asked, Find, Light};
use crate::core::shared::backup_io;
use crate::runtime::platform::perform::Context;
use crate::runtime::platform::syntax_load;
use crate::setup::config::{self, UserConfig};
use std::path::{Path, PathBuf};
use zendo_core::core::agent::LightModel;

/// A setting that a button changed, into the file of the config over the `layers` of the run.
/// The answer is the failure of the message of the root (`ConfigSet`).
pub(in crate::runtime) fn set_config(
    context: &Context,
    config: &Path,
    layers: &config::layers::Sources,
    setting: &Setting,
) -> Option<String> {
    let file = config::layers::file_for_in(&context.locks, config, layers, setting.key());
    let written = match setting {
        Setting::Declined(exts) => Setting::Declined(config::layers::declined_over_run(
            &context.locks,
            config,
            layers,
            exts,
        )),
        other => other.clone(),
    };
    UserConfig::update(&context.locks, &file, |user| {
        config::apply_setting(&written, user)
    })
    .err()
}

/// A question of the agent group to the light model; it answers in the news of the group (COMP-6):
/// the light models on the machine with the variables of the agents (NAMES-15, REKEY-6, ENV-1),
/// the check of the `claude` login (NAMES-21), and the answer to one question.
pub(in crate::runtime) fn light(ask: &Light) -> LightModel {
    match ask {
        Light::Find(Find {
            kind,
            names,
            hints,
            env,
        }) => {
            let find = |model: &Option<String>| {
                api::find(*kind, model.clone(), &api::on_path).map(|api| Api {
                    env: env.clone(),
                    ..api
                })
            };
            LightModel::found(find(names), find(hints))
        }
        Light::Check(api) => LightModel::checked(Some(api.clone()).filter(api::usable)),
        Light::Ask {
            api,
            question,
            prompt,
            image,
        } => {
            let asked = match question {
                Asked::Name { n, id } => api::LightAsk::Name {
                    n: *n,
                    id: id.clone(),
                },
                Asked::Image(path) => api::LightAsk::Image(path.clone()),
                Asked::Title { opened, old } => api::LightAsk::Title {
                    opened: *opened,
                    old: old.clone(),
                },
            };
            let result = api::ask(api, &asked, prompt, image.as_deref());
            LightModel::answer(question.clone(), result)
        }
    }
}

/// The keymap as the settings of the run give it after a write of keys (PROFILE-11, REPO-1).
/// The files are read under the locks of the runtime in `locks` (WRITE-17, A3R-72).
pub(in crate::runtime) fn keys_now(
    locks: &Path,
    config: &Path,
    layers: &config::layers::Sources,
    path: PathBuf,
) -> KeysNow {
    let user = config::layers::load_in(locks, config, layers).cfg;
    let (keys, problems) = user.keymap_in(locks);
    KeysNow {
        path,
        keys,
        problems,
        file: user.keymap.clone(),
    }
}

/// A command of the tips: whether the config file over its `layers` wants the tips (TIPS-7), in
/// the message of the tips (COMP-6).
pub(in crate::runtime) fn tips(
    ask: core_tips::Cmd,
    layers: &config::layers::Sources,
    context: &Context,
) -> core_tips::Msg {
    let core_tips::Cmd::Load(config) = ask;
    let wanted = config::layers::load_in(&context.locks, &config, layers)
        .cfg
        .tips
        != Some(false);
    core_tips::Msg::Loaded(wanted)
}

/// A command of the question about the syntaxes: the search for the extensions of the repository
/// that no syntax covers, with the file of the settings over the `layers` of the run that a decline
/// goes to (SYNTAX-1, REPO-3), or the load of the syntaxes of the plugin folder, built again
/// (SYNTAX-5). The answer is the message of the question (COMP-6).
pub(in crate::runtime) fn syntax(
    ask: syntax_ask::Cmd,
    layers: &config::layers::Sources,
    context: &Context,
) -> syntax_ask::Msg {
    use crate::core::machine::syntax_ask::{Cmd as Ask, Msg as Told};
    match ask {
        Ask::FindUncovered {
            root,
            declined,
            key,
            config,
        } => Told::Found {
            exts: super::uncovered::uncovered(&root, &declined),
            file: config::layers::file_for_in(&context.locks, &config, layers, key),
        },
        Ask::Load { dir } => {
            syntax_load::load(&dir);
            Told::Loaded
        }
    }
}

/// A command of the change of a key: write the keys of one action over the `layers` of the run and read the keymap again (REKEY-2,
/// REKEY-16), a failed write changing no key (REKEY-27); or ask the light model for free keys, whose error gives none (REKEY-13).
/// The answer is the message of the change of a key, whatever panel it names (COMP-6).
pub(in crate::runtime) fn rekey<A>(
    ask: core_rekey::Cmd,
    layered: bool,
    layers: &config::layers::Sources,
    context: &Context,
) -> core_rekey::Msg<A> {
    let (config, target, keys, word) = match ask {
        core_rekey::Cmd::Write {
            config,
            target,
            keys,
            word,
        } => (config, target, keys, word),
        core_rekey::Cmd::Ask {
            api,
            generation,
            prompt,
        } => {
            return core_rekey::Msg::Answer {
                generation,
                text: api::ask(&api, &api::LightAsk::Keys(generation), &prompt, None).ok(),
            };
        }
    };
    // A write without the layers of the run (`layered`) would go into the wrong file (REPO-1): it fails, and changes no key.
    if !layered {
        return core_rekey::Msg::Written {
            word,
            result: Err("no layers of the run".into()),
        };
    }
    let (over, file) = (
        config::layers::keys_override(
            &context.locks,
            &config,
            layers,
            (target.pane.name(), target.action),
        ),
        layers
            .profile
            .as_deref()
            .map(|n| config::layers::profile_file(&config, n)),
    );
    let result = config::write_keys(
        &context.locks,
        &config,
        (over.as_deref(), file.as_deref()),
        target.pane,
        target.action,
        &keys,
    )
    .map(|path| Box::new(keys_now(&context.locks, &config, layers, path)));
    core_rekey::Msg::Written { word, result }
}

/// The answer of the light model `api` to the question of a backup with `ticket` about its lost
/// changes, or its error: the news of the backups (WRITE-20, COMP-6).
pub(in crate::runtime) fn explained(api: &Api, ticket: u64, prompt: &str) -> backup_io::News {
    let answer = api::ask(api, &api::LightAsk::Lost(ticket), prompt, None);
    backup_io::News::Explained { ticket, answer }
}
