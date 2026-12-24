//! The questions of the agent and the picks of the user (docs/zendo/activity.md: ACT-4).

/// One question of the agent: its form field, its text, its choices as value and title, one or
/// many, and the field of an own answer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Question {
    pub field: String,
    pub text: String,
    pub choices: Vec<(String, String)>,
    pub many: bool,
    pub other: Option<String>,
}

/// The answer to one question: the values of its choices, and the own text of the user.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Pick {
    pub values: Vec<String>,
    pub own: String,
}
