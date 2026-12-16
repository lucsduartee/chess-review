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
