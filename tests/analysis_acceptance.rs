#![cfg(target_arch = "wasm32")]

use chess_review::analysis::{self, Judgment};
use chess_review::engine::Engine;
use chess_review::pgn;
use wasm_bindgen_test::*;

wasm_bindgen_test_configure!(run_in_browser);

const DEPTH: u32 = 12;

async fn engine() -> Engine {
    // The test runner wraps `Worker` in a blob, which breaks Stockfish's own `.wasm` lookup.
    js_sys::eval("globalThis.Worker = Worker.prototype.constructor").unwrap();
    Engine::spawn("engine/stockfish-19-lite-single.js", 30_000)
        .await
        .unwrap()
}

#[wasm_bindgen_test]
async fn a_black_blunder_that_allows_mate_is_marked_as_blunder() {
    let tree = pgn::import("1. e4 e5 2. Qh5 Nc6 3. Bc4 Nf6 4. Qxf7# 1-0").unwrap();
    let mut engine = engine().await;

    let reviews = analysis::analyse_game(&mut engine, &tree, DEPTH)
        .await
        .unwrap();

    assert_eq!(reviews.len(), tree.mainline().len() + 1);
    assert_eq!(reviews[0].node, tree.root());
    assert_eq!(reviews[0].judgment, None);
    assert_eq!(reviews[1].judgment, None, "1. e4");
    assert_eq!(tree.san(reviews[6].node), Some("Nf6"));
    assert_eq!(reviews[6].judgment, Some(Judgment::Blunder));
}

#[wasm_bindgen_test]
async fn a_white_blunder_that_allows_mate_is_marked_as_blunder() {
    let tree = pgn::import("1. f3 e5 2. g4 Qh4# 0-1").unwrap();
    let mut engine = engine().await;

    let reviews = analysis::analyse_game(&mut engine, &tree, DEPTH)
        .await
        .unwrap();

    assert_eq!(reviews.len(), tree.mainline().len() + 1);
    assert_eq!(tree.san(reviews[3].node), Some("g4"));
    assert_eq!(reviews[3].judgment, Some(Judgment::Blunder));
}
