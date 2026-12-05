//! Input validation — pure rules shared by use cases before persisting.

/// Setting key: dotted lowercase identifier (`git.auto_stage`).
pub fn setting_key(raw: &str) -> Result<String, String> {
    let t = raw.trim();
    if t.is_empty()
        || t.len() > 64
        || !t
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '.' || c == '_')
    {
        return Err("invalid setting key".into());
    }
    Ok(t.to_string())
}
