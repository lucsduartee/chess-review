#![cfg(target_arch = "wasm32")]

use chess_review::game_picker::{self, SearchError};
use chess_review::http::HttpError;
use wasm_bindgen_test::*;

wasm_bindgen_test_configure!(run_in_browser);

const API_BASE: &str = "tests/fixtures/chesscom";

#[wasm_bindgen_test]
async fn search_lists_the_games_of_the_most_recent_month() {
    let games = game_picker::search(API_BASE, " LucasDuarteee ")
        .await
        .unwrap();

    assert_eq!(games.len(), 15);
}

#[wasm_bindgen_test]
async fn a_month_of_only_variants_falls_back_to_the_previous_month() {
    let games = game_picker::search(API_BASE, "variantsonly").await.unwrap();

    assert_eq!(games.len(), 1);
    assert_eq!(games[0].pgn, "1. e4 *");
}

#[wasm_bindgen_test]
async fn a_user_without_months_has_no_games() {
    assert_eq!(
        game_picker::search(API_BASE, "nomonths").await,
        Err(SearchError::NoGames)
    );
}

#[wasm_bindgen_test]
async fn an_unknown_user_is_not_found() {
    assert_eq!(
        game_picker::search(API_BASE, "nosuchuser").await,
        Err(SearchError::Http(HttpError::NotFound))
    );
}

#[wasm_bindgen_test]
async fn a_listed_month_that_is_gone_is_skipped() {
    let games = game_picker::search(API_BASE, "missingmonth").await.unwrap();

    assert_eq!(games.len(), 1);
}
