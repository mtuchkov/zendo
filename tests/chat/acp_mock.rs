//! The ACP client against the mock agent: prompt, stream, permission, resume.

use crate::common;

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use std::{env, fs};
use tokio::sync::mpsc::UnboundedReceiver;
use tokio::time;
use zendo::agent;
use zendo::core::shared::agent::{Attachment, Cmd, Event};
use zendo_test_support::test_folder;

fn tmpdir(name: &str) -> PathBuf {
    let d =
        test_folder::own(env::temp_dir().join(format!("zendo-test-{name}-{}", test_folder::tag())));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

async fn next(rx: &mut UnboundedReceiver<Event>) -> Event {
    time::timeout(common::waits::WITHIN, rx.recv())
        .await
        .expect("not within WITHIN: the next event of the agent")
        .expect("closed")
}

fn mock() -> String {
    env!("CARGO_BIN_EXE_zendo-mock-agent").to_string()
}

#[tokio::test]
async fn edit_is_proposed_and_applied_only_after_allow() {
    let dir = tmpdir("edit");
    let note = dir.join("2026-11-11-x.md");
    fs::write(&note, "# X\n\n- a\n").unwrap();
    let (h, mut rx) = agent::spawn(mock(), Default::default(), dir.clone(), None);
    assert!(matches!(
        next(&mut rx).await,
        Event::Ready { can_load: true, .. }
    ));

    let text = format!("Note file: {}\nQuestion: what is missing?", note.display());
    h.send(Cmd::Prompt {
        key: "x".into(),
        known: None,
        text,
        attach: vec![],
        reads: vec![],
    });

    let mut streamed = String::new();
    let mut session = None;
    let mut commands = Vec::new();
    loop {
        match next(&mut rx).await {
            Event::Session { id, resumed, .. } => {
                assert!(!resumed);
                session = Some(id);
            }
            Event::Text { text, .. } => streamed.push_str(&text),
            Event::Tool { .. } => {}
            Event::Permission {
                request,
                diffs,
                choices,
                key,
                ..
            } => {
                assert_eq!(key, "x");
                assert_eq!(diffs.len(), 1);
                assert!(diffs[0].new.contains("- WHEN the mock agent"));
                // Nothing is written before the answer.
                assert_eq!(fs::read_to_string(&note).unwrap(), "# X\n\n- a\n");
                let allow = choices.iter().find(|c| c.allow).unwrap().id.clone();
                h.send(Cmd::Answer {
                    request,
                    option: Some(allow),
                });
            }
            Event::TurnEnd { stop, .. } => {
                assert_eq!(stop, "endturn");
                break;
            }
            // The options of the session can list zendo's commands before the agent lists its own.
            Event::Commands { list } => commands = list,
            // What the agent announced about the messages during a turn (CLAUDE-78).
            Event::Steering { .. } => {}
            e => panic!("unexpected {e:?}"),
        }
    }
    assert!(session.is_some());
    assert!(
        commands.iter().any(|c| c.name == "review"),
        "the slash commands of the agent: {commands:?}"
    );
    assert!(
        streamed.contains("You asked: \"what is missing?\""),
        "{streamed}"
    );
    assert!(
        fs::read_to_string(&note)
            .unwrap()
            .contains("- WHEN the mock agent")
    );
}

#[tokio::test]
async fn shell_is_blocked_and_resume_replays() {
    let dir = tmpdir("shell");
    let (h, mut rx) = agent::spawn(mock(), Default::default(), dir.clone(), None);
    assert!(matches!(next(&mut rx).await, Event::Ready { .. }));

    h.send(Cmd::Prompt {
        key: "n".into(),
        known: Some("mock-old".into()),
        text: "Question: run a shell command".into(),
        attach: vec![],
        reads: vec![],
    });
    let mut blocked = false;
    let mut replayed = false;
    loop {
        match next(&mut rx).await {
            Event::Replay {
                key, user: true, ..
            } => {
                assert_eq!(key, "n");
                replayed = true;
            }
            Event::Session { resumed, id, .. } => {
                assert!(resumed);
                assert_eq!(id, "mock-old");
            }
            Event::Blocked { title, .. } => {
                assert!(title.contains("git log"));
                blocked = true;
            }
            Event::TurnEnd { .. } => break,
            Event::Permission { .. } => panic!("shell must not reach the user"),
            _ => {}
        }
    }
    assert!(blocked && replayed);
}

#[tokio::test]
async fn images_and_files_go_with_the_prompt() {
    let dir = tmpdir("attach");
    let (png, md) = (dir.join("shot.png"), dir.join("spec.md"));
    fs::write(&png, [0x89, b'P', b'N', b'G']).unwrap();
    fs::write(&md, "# Spec\n").unwrap();
    let (h, mut rx) = agent::spawn(mock(), Default::default(), dir.clone(), None);
    assert!(
        matches!(
            next(&mut rx).await,
            Event::Ready {
                can_image: true,
                ..
            }
        ),
        "the mock agent takes images"
    );
    let attach = vec![Attachment::of(png.clone()), Attachment::of(md.clone())];
    assert!(matches!(attach[0], Attachment::Image(_)) && matches!(attach[1], Attachment::File(_)));
    h.send(Cmd::Prompt {
        key: "a".into(),
        known: None,
        text: "Question: [image shot.png] [file spec.md] what is this?".into(),
        attach,
        reads: vec![],
    });
    let mut streamed = String::new();
    loop {
        match next(&mut rx).await {
            Event::Text { text, .. } => streamed.push_str(&text),
            Event::Permission { request, .. } => h.send(Cmd::Answer {
                request,
                option: None,
            }),
            Event::TurnEnd { .. } => break,
            _ => {}
        }
    }
    assert!(streamed.contains("an image (image/png"), "{streamed}");
    assert!(
        streamed.contains(&format!("a file link (file://{})", md.display())),
        "{streamed}"
    );
}

// Each line of the agent log starts with its local time, so a stuck turn can be dated.
#[tokio::test]
async fn each_line_of_the_agent_log_has_its_time() {
    let dir = tmpdir("log-time");
    let log = dir.join("agent.log");
    let (_h, mut rx) = agent::spawn(mock(), Default::default(), dir.clone(), Some(log.clone()));
    assert!(matches!(next(&mut rx).await, Event::Ready { .. }));
    let text = fs::read_to_string(&log).unwrap();
    assert!(!text.is_empty());
    for line in text.lines() {
        let (time, rest) = line.split_once(' ').unwrap_or_default();
        assert!(
            chrono::NaiveDateTime::parse_from_str(time, "%Y-%m-%dT%H:%M:%S%.3f").is_ok(),
            "{line}"
        );
        assert!(
            rest.starts_with("Stdin ")
                || rest.starts_with("Stdout ")
                || rest.starts_with("Stderr "),
            "{line}"
        );
    }
    let _ = fs::remove_dir_all(&dir);
}

/// The ids of the sessions that zendo closed, from the agent log.
fn closed(log: &Path) -> Vec<String> {
    let text = fs::read_to_string(log).unwrap_or_default();
    let sent = text
        .lines()
        .filter_map(|l| l.split_once(" Stdin "))
        .filter_map(|(_, json)| serde_json::from_str::<serde_json::Value>(json).ok());
    sent.filter(|m| m["method"] == "session/close")
        .filter_map(|m| m["params"]["sessionId"].as_str().map(str::to_string))
        .collect()
}

// NAMES-12, ADR 0009: a session that zendo replaces with a new one for the same key, or forgets,
// is closed, so that the agent frees it (its process and its MCP servers).
#[tokio::test]
async fn replaced_and_forgotten_sessions_are_closed() {
    let dir = tmpdir("close");
    let log = dir.join("agent.log");
    let (h, mut rx) = agent::spawn(mock(), Default::default(), dir.clone(), Some(log.clone()));
    assert!(matches!(next(&mut rx).await, Event::Ready { .. }));
    let mut ids = Vec::new();
    for _ in 0..2 {
        h.send(Cmd::Model {
            key: "(recap) name 1".into(),
            model: "mock-light".into(),
        });
        loop {
            if let Event::Session { id, .. } = next(&mut rx).await {
                ids.push(id);
                break;
            }
        }
    }
    h.send(Cmd::Forget {
        key: "(recap) name 1".into(),
    });
    let end = Instant::now() + common::waits::WITHIN;
    while closed(&log).len() < 2 {
        assert!(
            Instant::now() < end,
            "not within {:?}: both sessions closed: {:?}",
            common::waits::WITHIN,
            closed(&log)
        );
        time::sleep(Duration::from_millis(50)).await;
    }
    assert_eq!(
        closed(&log),
        ids,
        "the replaced session, then the forgotten one"
    );
    let _ = fs::remove_dir_all(&dir);
}
