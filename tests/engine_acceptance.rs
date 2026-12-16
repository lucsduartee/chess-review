#![cfg(target_arch = "wasm32")]

use chess_review::engine::Engine;
use chess_review::uci::Score;
use wasm_bindgen_test::*;

wasm_bindgen_test_configure!(run_in_browser);

// The test runner serves the crate root, so the vendored engine is reachable by a relative URL.
const ENGINE_URL: &str = "engine/stockfish-19-lite-single.js";
const TIMEOUT_MS: u32 = 30_000;

// White mates in one with Ra8#: the black king is boxed in by its own pawns.
const MATE_IN_ONE: &str = "6k1/5ppp/8/8/8/8/8/R5K1 w - - 0 1";

#[wasm_bindgen_test]
async fn engine_finds_the_mate_in_one_with_three_lines() {
    // wasm-bindgen-test-runner 0.2.130 wraps `Worker` in a blob (server.rs:98-147), so inside the
    // worker `location` is the blob and Stockfish cannot locate its .wasm. The app has no wrapper;
    // restore the native constructor, which the wrapper keeps as `Worker.prototype.constructor`.
    js_sys::eval("globalThis.Worker = Worker.prototype.constructor").unwrap();
    let mut engine = Engine::spawn(ENGINE_URL, TIMEOUT_MS)
        .await
        .expect("engine should start");

    let analysis = engine
        .analyse(MATE_IN_ONE, 10, 3)
        .await
        .expect("analysis should finish");

    assert_eq!(analysis.best_move.as_deref(), Some("a1a8"));
    assert_eq!(analysis.lines.len(), 3);
    assert_eq!(analysis.lines[0].score, Score::Mate(1));
    assert_eq!(
        analysis.lines[0].pv.first().map(String::as_str),
        Some("a1a8")
    );
}
