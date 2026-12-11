use super::*;

fn heard(folders: usize, limit: u64) -> Msg {
    Msg::Heard { folders, limit: Some(limit) }
}

// FILES-95, FILES-100: the question names the folders, the limit and the new limit: the least power
// of two that is at least the limit plus twice the folders.
#[test]
fn the_question_names_the_limit_and_the_folders() {
    let mut q = WatchLimit::default();
    q.update(heard(10_474, 8_192));
    let ask = q.asking().unwrap().clone();
    assert_eq!(ask, Ask { folders: 10_474, limit: 8_192, new: 32_768 });
    assert_eq!(ask.text(), "The file tree watches 10,474 folders, and the limit of the watches of the computer is 8,192. Raise it to 32,768?");
    assert_eq!(new_limit(65_536, 10), 131_072, "65,556 rounds up");
    assert_eq!(new_limit(0, 0), 1);
}

// FILES-96, FILES-97: an answer types its command in the F5 terminal, not run; the question
// closes.
#[test]
fn an_answer_types_the_command_in_f5() {
    let mut q = WatchLimit::default();
    q.update(heard(10, 100));
    assert_eq!(q.update(Msg::Answer(Answer::UntilRestart)), [Out::Type("sudo sysctl -w fs.inotify.max_user_watches=128".to_string())]);
    assert!(q.asking().is_none());
    let mut q = WatchLimit::default();
    q.update(heard(10, 100));
    let permanent = "echo fs.inotify.max_user_watches=128 | sudo tee /etc/sysctl.d/90-zendo-inotify.conf && sudo sysctl -p /etc/sysctl.d/90-zendo-inotify.conf";
    assert_eq!(q.update(Msg::Answer(Answer::Permanent)), [Out::Type(permanent.to_string())]);
}

// FILES-94, FILES-98: the question comes once in a run; not now asks no more, also when the limit
// stops the watch again.
#[test]
fn not_now_asks_no_more() {
    let mut q = WatchLimit::default();
    q.update(heard(10, 100));
    assert!(q.update(Msg::Answer(Answer::NotNow)).is_empty());
    assert!(q.asking().is_none());
    q.update(heard(10, 100));
    assert!(q.asking().is_none(), "no second question");
    let mut q = WatchLimit::default();
    q.update(heard(10, 100));
    q.update(heard(20, 100));
    assert_eq!(q.asking().map(|a| a.folders), Some(10), "the open question stays");
}

// FILES-94: where the system tells no limit, there is no question.
#[test]
fn no_limit_no_question() {
    let mut q = WatchLimit::default();
    q.update(Msg::Heard { folders: 10, limit: None });
    assert!(q.asking().is_none());
}
