#![cfg(target_arch = "wasm32")]

use chess_review::http::{self, HttpError};
use wasm_bindgen_test::*;

wasm_bindgen_test_configure!(run_in_browser);

const ARCHIVES: &str = "tests/fixtures/chesscom/pub/player/lucasduarteee/games/archives";

#[wasm_bindgen_test]
async fn a_served_file_comes_back_as_text() {
    let text = http::get_text(ARCHIVES).await.unwrap();

    assert!(text.starts_with("{\"archives\":["));
}

#[wasm_bindgen_test]
async fn a_missing_file_is_not_found() {
    assert_eq!(
        http::get_text("tests/fixtures/chesscom/missing").await,
        Err(HttpError::NotFound)
    );
}

#[wasm_bindgen_test]
async fn an_unreachable_host_is_a_network_error() {
    assert!(matches!(
        http::get_text("http://127.0.0.1:1/").await,
        Err(HttpError::Network(_))
    ));
}
