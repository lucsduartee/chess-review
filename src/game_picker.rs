//! Search a Chess.com user's most recent games and open one.

use leptos::prelude::*;

use crate::chesscom::{self, ChessComError, GameSummary};
use crate::http::{self, HttpError};

#[derive(Debug, PartialEq, Eq)]
pub enum SearchError {
    Data(ChessComError),
    Http(HttpError),
}

/// Finds the standard games of `input`'s most recent month on the API at `api_base`.
pub async fn search(api_base: &str, input: &str) -> Result<Vec<GameSummary>, SearchError> {
    let user = chesscom::username(input).map_err(SearchError::Data)?;
    let archives = http::get_text(&format!("{api_base}{}", chesscom::archives_path(&user)))
        .await
        .map_err(SearchError::Http)?;
    let months = chesscom::months(&archives).map_err(SearchError::Data)?;
    let month = http::get_text(&format!(
        "{api_base}{}",
        chesscom::month_path(&user, months[0])
    ))
    .await
    .map_err(SearchError::Http)?;
    chesscom::games(&month).map_err(SearchError::Data)
}

#[component]
pub fn GamePicker(#[prop(into)] api_base: String) -> impl IntoView {
    let _ = api_base;
}
