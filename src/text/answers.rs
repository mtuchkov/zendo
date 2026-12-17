//! The marks of the questions that the answers of the user are about, and the fingerprint of the
//! state that a question was about (CMD-32, CMD-33). `setup::answers` keeps the file of the answers.

/// The question of the trust of the hooks of zendo in Codex (CODEXCLI-6, CODEXCLI-10).
pub const CODEX_TRUST: &str = "codex_trust";
/// The question whether the agents of doctor start without the variables of a profile (PROFILE-21).
pub const PROFILE_ENV: &str = "profile_env";
/// The question whether an agent may find the font recipe of the terminal (FONT-22).
pub const FONT_RECIPE: &str = "font_recipe";

/// The mark of the question of the font recipe of `terminal`: it is asked again only in that
/// terminal (CMD-33).
pub fn recipe_mark(terminal: &str) -> String {
    format!("{FONT_RECIPE}:{terminal}")
}

/// The fingerprint of a state of its `parts`.
pub fn fingerprint(parts: &[&str]) -> String {
    use sha2::Digest;
    // A part as JSON, so that the parts `a`, `b` and the part `ab` differ.
    let digest = sha2::Sha256::digest(serde_json::json!(parts).to_string().as_bytes());
    digest.iter().map(|b| format!("{b:02x}")).collect()
}
