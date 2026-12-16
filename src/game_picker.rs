//! Search a Chess.com user's most recent games and open one.

use leptos::prelude::*;

use crate::chesscom::{self, ChessComError, GameSummary};
use crate::http::{self, HttpError};

#[derive(Debug, PartialEq, Eq)]
pub enum SearchError {
    Data(ChessComError),
    Http(HttpError),
    /// No month of the archives has a standard-chess game.
    NoGames,
}

/// Finds the standard games of `input`'s most recent month on the API at `api_base`.
pub async fn search(api_base: &str, input: &str) -> Result<Vec<GameSummary>, SearchError> {
    let user = chesscom::username(input).map_err(SearchError::Data)?;
    let archives = http::get_text(&format!("{api_base}{}", chesscom::archives_path(&user)))
        .await
        .map_err(SearchError::Http)?;
    let months = chesscom::months(&archives).map_err(SearchError::Data)?;
    // The newest month may hold only variants: walk back to the first with standard games.
    for month in months {
        let json = http::get_text(&format!("{api_base}{}", chesscom::month_path(&user, month)))
            .await
            .map_err(SearchError::Http)?;
        let games = chesscom::games(&json).map_err(SearchError::Data)?;
        if !games.is_empty() {
            return Ok(games);
        }
    }
    Err(SearchError::NoGames)
}

#[component]
pub fn GamePicker(#[prop(into)] api_base: String) -> impl IntoView {
    let _ = api_base;
}
