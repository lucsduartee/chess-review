//! Search a Chess.com user's most recent games and open one.

use leptos::prelude::*;

use crate::chesscom::{self, ChessComError, GameSummary};
use crate::http::{self, HttpError};
use crate::move_tree::MoveTree;

#[derive(Debug, PartialEq, Eq)]
pub enum SearchError {
    Data(ChessComError),
    Http(HttpError),
    /// No month of the archives has a standard-chess game.
    NoGames,
}

impl std::fmt::Display for SearchError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SearchError::Data(ChessComError::InvalidUsername) => {
                f.write_str("Usuário inválido: use de 3 a 25 letras, números, _ ou -")
            }
            SearchError::Data(_) => f.write_str("Resposta inesperada do Chess.com"),
            SearchError::Http(HttpError::NotFound) => {
                f.write_str("Usuário não encontrado no Chess.com")
            }
            SearchError::Http(HttpError::Status(429)) => {
                f.write_str("Muitas requisições ao Chess.com, tente de novo em instantes")
            }
            SearchError::Http(HttpError::Status(status)) => {
                write!(f, "O Chess.com respondeu com erro {status}")
            }
            SearchError::Http(HttpError::Network(_)) => f.write_str("Sem conexão com o Chess.com"),
            SearchError::NoGames => f.write_str("Nenhuma partida de xadrez padrão encontrada"),
        }
    }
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

/// The main line in SAN, numbered by move pair: `1. e4 c5 2. Nf3`.
pub fn move_text(tree: &MoveTree) -> String {
    let mut text = Vec::new();
    for (ply, node) in tree.mainline().into_iter().enumerate() {
        if ply % 2 == 0 {
            text.push(format!("{}.", ply / 2 + 1));
        }
        text.push(tree.san(node).unwrap_or_default().to_string());
    }
    text.join(" ")
}

#[component]
pub fn GamePicker(#[prop(into)] api_base: String) -> impl IntoView {
    let _ = api_base;
}
