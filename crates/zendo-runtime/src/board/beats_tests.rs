use super::Beat;
use crate::core::shared::board::SessionInfo;

// BOARD-22: the heartbeat that an earlier version wrote reads back; a heartbeat with no field of
// the sessions reads with none (ADR 0021).
#[test]
fn a_heartbeat_keeps_its_format() {
    let text = r#"{"pid":7,"repo":"/r","at":3,"sessions":[{"id":0,"name":"n","state":"works"}]}"#;
    let beat: Beat = serde_json::from_str(text).expect("a heartbeat");
    let info = SessionInfo {
        id: 0,
        name: "n".into(),
        state: "works".into(),
    };
    assert_eq!(beat.sessions, vec![info]);
    assert_eq!(serde_json::to_string(&beat).unwrap(), text);
    let old: Beat =
        serde_json::from_str(r#"{"pid":7,"repo":"/r","at":3}"#).expect("an old heartbeat");
    assert!(old.sessions.is_empty());
}
