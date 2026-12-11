use super::*;

// TICKET-1, SYNTAX-2: the component takes the list of the search only while the start waits for
// it: a late or second list asks nothing.
#[test]
fn only_the_list_that_the_start_asked_for_counts() {
    let (mut ask, now) = (SyntaxAsk::default(), Instant::now());
    ask.update(SyntaxMsg::Found { exts: vec!["proto".into()], file: Default::default() });
    ask.update(SyntaxMsg::Settle { now, free: true });
    assert!(ask.asking().is_none(), "no start asked");
    ask.update(SyntaxMsg::Asked);
    ask.update(SyntaxMsg::Found { exts: vec!["proto".into()], file: Default::default() });
    ask.update(SyntaxMsg::Settle { now, free: true });
    assert_eq!(ask.asking(), Some(&["proto".to_string()][..]));
    assert_eq!(ask.update(SyntaxMsg::Answer(Some(false))), Some(SyntaxOut::Decline(vec!["proto".into()])));
    ask.update(SyntaxMsg::Found { exts: vec!["tf".into()], file: Default::default() });
    ask.update(SyntaxMsg::Settle { now, free: true });
    assert!(ask.asking().is_none(), "a second list asks nothing");
}

// SYNTAX-13: behind another popup the list waits and asks for no wake; it shows at the first step
// with no other popup after the pause.
#[test]
fn behind_another_popup_the_list_waits_with_no_wake() {
    let (mut ask, now) = (SyntaxAsk::default(), Instant::now());
    ask.update(SyntaxMsg::Asked);
    ask.update(SyntaxMsg::Heard(now));
    ask.update(SyntaxMsg::Found { exts: vec!["proto".into()], file: Default::default() });
    assert_eq!(ask.due(now, true), Some(now + QUIET));
    assert_eq!(ask.due(now, false), None, "another popup shows: no wake");
    let later = now + QUIET + Duration::from_millis(5);
    assert_eq!(ask.due(later, true), None, "a time that is past asks for no wake");
    ask.update(SyntaxMsg::Settle { now: later, free: false });
    assert!(ask.asking().is_none());
    ask.update(SyntaxMsg::Settle { now: later, free: true });
    assert!(ask.asking().is_some(), "the step that frees the screen shows it");
    assert_eq!(ask.due(later, true), None);
}

// SYNTAX-3, SYNTAX-15: yes asks the agent; esc closes the popup with no answer.
#[test]
fn yes_asks_the_agent_and_esc_gives_no_answer() {
    let (mut ask, now) = (SyntaxAsk::default(), Instant::now());
    for (yes, out) in [(Some(true), Some(SyntaxOut::AskAgent(vec!["proto".into()]))), (None, None)] {
        ask.update(SyntaxMsg::Asked);
        ask.update(SyntaxMsg::Found { exts: vec!["proto".into()], file: Default::default() });
        ask.update(SyntaxMsg::Settle { now, free: true });
        assert_eq!(ask.update(SyntaxMsg::Answer(yes)), out);
        assert!(ask.asking().is_none());
    }
}
