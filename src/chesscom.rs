//! Chess.com PubAPI: usernames, paths and the JSON of archives and monthly games.

use serde::Deserialize;
use shakmaty::Color;

use crate::move_tree::MoveTree;
use crate::pgn::{self, PgnError};

#[derive(Debug, PartialEq, Eq)]
pub enum ChessComError {
    /// Not 3–25 characters of `a-z`, `0-9`, `_` or `-`; it would go into a URL path.
    InvalidUsername,
    /// An archive URL that does not end in `/YYYY/MM`.
    BadArchive,
    /// The response is not the JSON the API documents.
    Json(String),
}

/// A month of games; ordering is chronological.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Month {
    pub year: u16,
    pub month: u8,
}

#[derive(Deserialize)]
struct Archives {
    archives: Vec<String>,
}

/// The months listed in an archives response, newest first.
pub fn months(archives_json: &str) -> Result<Vec<Month>, ChessComError> {
    let archives: Archives =
        serde_json::from_str(archives_json).map_err(|err| ChessComError::Json(err.to_string()))?;
    let mut months = archives
        .archives
        .iter()
        .map(|url| month_of(url))
        .collect::<Result<Vec<_>, _>>()?;
    months.sort_unstable_by(|a, b| b.cmp(a));
    Ok(months)
}

fn month_of(archive_url: &str) -> Result<Month, ChessComError> {
    let mut segments = archive_url.rsplit('/');
    let (Some(month), Some(year)) = (segments.next(), segments.next()) else {
        return Err(ChessComError::BadArchive);
    };
    let digits = |s: &str, len: usize| s.len() == len && s.bytes().all(|b| b.is_ascii_digit());
    if !digits(year, 4) || !digits(month, 2) {
        return Err(ChessComError::BadArchive);
    }
    let month = Month {
        year: year.parse().map_err(|_| ChessComError::BadArchive)?,
        month: month.parse().map_err(|_| ChessComError::BadArchive)?,
    };
    if (1..=12).contains(&month.month) {
        Ok(month)
    } else {
        Err(ChessComError::BadArchive)
    }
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

/// Path of the archives list, relative to the API base. `user` must come from [`username`].
pub fn archives_path(user: &str) -> String {
    format!("/pub/player/{user}/games/archives")
}

/// Path of one month of games, relative to the API base. `user` must come from [`username`].
pub fn month_path(user: &str, month: Month) -> String {
    format!("/pub/player/{user}/games/{}/{:02}", month.year, month.month)
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Player {
    pub username: String,
    #[serde(default)]
    pub rating: u32,
    /// The API's result code for this side: `win`, `resigned`, `agreed`, `stalemate`…
    #[serde(default)]
    pub result: String,
}

/// One finished game from a monthly archive.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct GameSummary {
    pub white: Player,
    pub black: Player,
    /// Unix seconds.
    pub end_time: i64,
    #[serde(default)]
    pub time_class: String,
    #[serde(default)]
    pub pgn: String,
    /// Missing means unknown, which is filtered out like any variant.
    #[serde(default)]
    rules: String,
}

impl GameSummary {
    /// The score in PGN notation; anything but a win for either side is a draw.
    pub fn result(&self) -> &'static str {
        if self.white.result == "win" {
            "1-0"
        } else if self.black.result == "win" {
            "0-1"
        } else {
            "½-½"
        }
    }

    /// The side `user` played; Chess.com usernames ignore case.
    pub fn side_of(&self, user: &str) -> Option<Color> {
        if self.white.username.eq_ignore_ascii_case(user) {
            Some(Color::White)
        } else if self.black.username.eq_ignore_ascii_case(user) {
            Some(Color::Black)
        } else {
            None
        }
    }

    /// How the game ended for `side`.
    pub fn outcome(&self, side: Color) -> Outcome {
        let (own, other) = match side {
            Color::White => (&self.white, &self.black),
            Color::Black => (&self.black, &self.white),
        };
        if own.result == "win" {
            Outcome::Win
        } else if other.result == "win" {
            Outcome::Loss
        } else {
            Outcome::Draw
        }
    }
}

/// A game's result for one player.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Win,
    Loss,
    Draw,
}

#[derive(Deserialize)]
struct MonthGames {
    games: Vec<GameSummary>,
}

/// The standard-chess games of a monthly archive, newest first.
pub fn games(month_json: &str) -> Result<Vec<GameSummary>, ChessComError> {
    let month: MonthGames =
        serde_json::from_str(month_json).map_err(|err| ChessComError::Json(err.to_string()))?;
    let mut games: Vec<_> = month
        .games
        .into_iter()
        .filter(|game| game.rules == "chess")
        .collect();
    games.sort_by_key(|game| std::cmp::Reverse(game.end_time));
    Ok(games)
}

/// Imports the moves of `game` into a move tree.
pub fn open(game: &GameSummary) -> Result<MoveTree, PgnError> {
    pgn::import(&game.pgn)
}
