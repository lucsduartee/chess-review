#![cfg(target_arch = "wasm32")]
//! Moves are classified on Chess.com's expected-points scale, with the real engine.

use chess_review::analysis::{self, MoveClass};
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
async fn every_move_gets_a_class_and_the_mating_move_is_never_an_error() {
    let tree = pgn::import("1. e4 e5 2. Qh5 Nc6 3. Bc4 Nf6 4. Qxf7# 1-0").unwrap();
    let mut engine = engine().await;

    let reviews = analysis::analyse_game(&mut engine, &tree, DEPTH)
        .await
        .unwrap();

    assert_eq!(reviews[0].class, None, "the root is not a move");
    for review in &reviews[1..] {
        assert!(
            review.class.is_some(),
            "{:?} has no class",
            tree.san(review.node)
        );
    }
    assert_eq!(tree.san(reviews[6].node), Some("Nf6"));
    assert_eq!(reviews[6].class, Some(MoveClass::Blunder));
    assert_eq!(tree.san(reviews[7].node), Some("Qxf7#"));
    assert!(
        matches!(reviews[7].class, Some(MoveClass::Best | MoveClass::Great)),
        "Qxf7# is {:?}",
        reviews[7].class
    );
}

#[wasm_bindgen_test]
async fn giving_back_a_mate_after_the_opponents_blunder_is_a_miss() {
    let tree = pgn::import("1. e4 e5 2. Qh5 Ke7 3. Qd1").unwrap();
    let mut engine = engine().await;

    let reviews = analysis::analyse_game(&mut engine, &tree, DEPTH)
        .await
        .unwrap();

    assert_eq!(tree.san(reviews[4].node), Some("Ke7"));
    assert_eq!(reviews[4].class, Some(MoveClass::Blunder));
    assert_eq!(tree.san(reviews[5].node), Some("Qd1"));
    assert_eq!(reviews[5].class, Some(MoveClass::Miss));
}
