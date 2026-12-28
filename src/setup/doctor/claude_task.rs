//! A task for the agent of `zendo doctor --fix --agent` and of `zendo notes`: one prompt, and its
//! answer. Claude may read files and edit only the paths that the task allows; zendo refuses every
//! other edit and every command.

use super::{
    Cmd, Duration, Event, Instant, Out, Path, Paths, UserConfig, agent, agent_vars, config,
};
use std::collections::BTreeSet;
use tokio::sync::mpsc::UnboundedReceiver;
use tokio::time;

/// Run one prompt with Claude and wait for the answer. Claude may read files. It may edit only the
/// paths that `allowed` accepts; zendo refuses every other edit and every command.
pub(super) async fn claude_task(
    paths: &Paths,
    agent_flag: Option<String>,
    key: &str,
    prompt: String,
    allowed: &dyn Fn(&Path) -> bool,
    (rule, doing): (&str, &str),
    o: &mut Out,
) -> Option<String> {
    if !may_give(paths, o) {
        return None;
    }
    let cfg = UserConfig::load();
    let (cmd, _) = config::resolve_agent(agent_flag, &cfg);
    let root = &paths.root;
    let log = Some(config::data_dir().join("doctor.log"));
    let (h, mut rx) = agent::spawn(cmd, agent_vars(&cfg, paths), root.to_path_buf(), log);
    if !started(&mut rx, doing, o).await {
        return None;
    }
    h.send(Cmd::Prompt {
        key: key.into(),
        known: None,
        text: prompt,
        attach: vec![],
        reads: vec![],
        instructions: None,
    });
    answer_of(&mut rx, &|c| h.send(c), allowed, rule, o).await
}

/// Whether zendo may give a task to an agent in the run of `paths`; else it says why.
fn may_give(paths: &Paths, o: &mut Out) -> bool {
    // TRUST-1: no agent gets a task in a repository that is not trusted.
    if paths.env.untrusted.is_some() {
        o.fail(
            "trust",
            "the folder is not trusted, so zendo gives no task in it to an agent",
        );
        return false;
    }
    // PROFILE-14: no agent gets a task while `env` or `agent` has an error.
    if let Some(why) = &paths.agents_off {
        o.fail("agent", format!("{why}: zendo gives the task to no agent"));
        return false;
    }
    true
}

/// Wait up to 60 s for the agent to be ready, and say what it does now; false when it did not start.
async fn started(rx: &mut UnboundedReceiver<Event>, doing: &str, o: &mut Out) -> bool {
    match time::timeout(Duration::from_secs(60), rx.recv()).await {
        Ok(Some(Event::Ready { agent, .. })) => o.ok("claude", format!("{agent} {doing}")),
        _ => {
            o.fail("claude", "the agent did not start");
            o.hint("Run `zendo doctor` to see why.");
            return false;
        }
    }
    true
}

/// The answer of the agent to the prompt, within 10 minutes: each edit that `allowed` accepts and
/// each read are allowed through `send`, every other edit is refused with `rule`.
async fn answer_of(
    rx: &mut UnboundedReceiver<Event>,
    send: &dyn Fn(Cmd),
    allowed: &dyn Fn(&Path) -> bool,
    rule: &str,
    o: &mut Out,
) -> Option<String> {
    let mut answer = String::new();
    let mut seen = BTreeSet::new();
    let end = Instant::now() + Duration::from_secs(600);
    loop {
        let left = end.saturating_duration_since(Instant::now());
        match time::timeout(left, rx.recv()).await {
            Ok(Some(Event::Text { text, .. })) => answer.push_str(&text),
            Ok(Some(Event::Tool { id, title, .. })) => {
                if !title.is_empty() && seen.insert(id) {
                    o.more(format!("· {title}"));
                }
            }
            Ok(Some(event @ Event::Permission { .. })) => {
                answer_permission(event, allowed, rule, send, o)
            }
            Ok(Some(Event::Blocked { title, .. })) => {
                o.more(format!("✗ refused a command: {title}"))
            }
            Ok(Some(Event::Error { text, .. })) => answer.push_str(&format!("\n(error: {text})")),
            Ok(Some(Event::TurnEnd { .. })) => break,
            Ok(Some(Event::Exited { text })) => {
                o.fail("claude", text);
                return None;
            }
            Ok(Some(_)) => {}
            Ok(None) | Err(_) => {
                o.fail("claude", "no answer in 10 minutes");
                return None;
            }
        }
    }
    Some(answer)
}

/// Answer the request `event` of the agent for a permission through `send`: a read, and an edit of
/// paths that `allowed` all accepts, are allowed; every other request is refused with `rule`.
fn answer_permission(
    event: Event,
    allowed: &dyn Fn(&Path) -> bool,
    rule: &str,
    send: &dyn Fn(Cmd),
    o: &Out,
) {
    let Event::Permission {
        request,
        title,
        kind,
        diffs,
        choices,
        ..
    } = event
    else {
        return;
    };
    let read = diffs.is_empty() && matches!(kind.as_str(), "read" | "search");
    let ok = read || (!diffs.is_empty() && diffs.iter().all(|d| allowed(&d.path)));
    let pick = choices
        .iter()
        .find(|c| c.allow == ok && !c.always)
        .or_else(|| choices.iter().find(|c| c.allow == ok));
    if !read {
        o.more(if ok {
            format!("✓ allowed: {title}")
        } else {
            format!("✗ refused ({rule}): {title}")
        });
    }
    send(Cmd::Answer {
        request,
        option: pick.map(|c| c.id.clone()),
    });
}
