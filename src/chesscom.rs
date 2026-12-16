//! Chess.com PubAPI: usernames, paths and the JSON of archives and monthly games.

#[derive(Debug, PartialEq, Eq)]
pub enum ChessComError {
    /// Not 3–25 characters of `a-z`, `0-9`, `_` or `-`; it would go into a URL path.
    InvalidUsername,
}

/// Normalizes what the user typed into a username safe to put in an API path.
pub fn username(input: &str) -> Result<String, ChessComError> {
    let name = input.trim().to_lowercase();
    let allowed = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-';
    if (3..=25).contains(&name.len()) && name.chars().all(allowed) {
        Ok(name)
    } else {
        Err(ChessComError::InvalidUsername)
    }
}
