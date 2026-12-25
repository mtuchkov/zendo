use super::{Command, matches, with_own};

fn cmd(name: &str) -> Command {
    Command {
        name: name.into(),
        description: format!("about {name}"),
        hint: None,
    }
}

// CLAUDE-28: the commands that match what follows `/`.
#[test]
fn a_name_that_starts_with_the_query_comes_first() {
    let all = [cmd("review"), cmd("init"), cmd("pr-review"), cmd("compact")];
    let names: Vec<String> = matches(&all, "rev").into_iter().map(|c| c.name).collect();
    assert_eq!(names, vec!["review", "pr-review"]);
    assert_eq!(matches(&all, "").len(), 4, "`/` alone shows every command");
    assert!(matches(&all, "zz").is_empty());
}

// CLAUDE-28, ADR 0027: the commands of zendo show with the commands of the agent, and win over a
// command of the agent with the same name.
#[test]
fn the_commands_of_zendo_come_with_the_ones_of_the_agent() {
    let list = with_own(vec![cmd("review"), cmd("new")]);
    let names: Vec<&str> = list.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(names, vec!["new", "side", "btw", "fork", "review"]);
    assert_ne!(
        list[0].description, "about new",
        "the `/new` of zendo, not the one of the agent"
    );
    assert!(
        with_own(Vec::new()).iter().any(|c| c.name == "new"),
        "`/new` shows before the agent sends its list"
    );
}

// CLAUDE-28, ASIDE-7, FORK-6 (issue #103): `/side`, `/btw` and `/fork` are commands of zendo, so
// they show with `/new`.
#[test]
fn side_btw_and_fork_show_with_the_commands_of_zendo() {
    let names: Vec<String> = with_own(Vec::new()).into_iter().map(|c| c.name).collect();
    assert_eq!(names, vec!["new", "side", "btw", "fork"]);
    let first = matches(&with_own(vec![cmd("review")]), "si");
    assert_eq!(first.first().map(|c| c.name.as_str()), Some("side"));
}
