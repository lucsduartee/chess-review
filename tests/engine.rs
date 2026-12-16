#![cfg(target_arch = "wasm32")]

use chess_review::engine::{Engine, EngineError};
use chess_review::uci::Score;
use futures::future::{Either, select};
use futures::pin_mut;
use wasm_bindgen_futures::JsFuture;
use wasm_bindgen_test::*;

wasm_bindgen_test_configure!(run_in_browser);

const ENGINE_URL: &str = "engine/stockfish-19-lite-single.js";
const TIMEOUT_MS: u32 = 30_000;
const START: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
const MATE_IN_ONE: &str = "6k1/5ppp/8/8/8/8/8/R5K1 w - - 0 1";

// The test runner wraps `Worker` in a blob; see tests/engine_acceptance.rs and CLAUDE.md.
async fn spawn_engine() -> Engine {
    js_sys::eval("globalThis.Worker = Worker.prototype.constructor").unwrap();
    Engine::spawn(ENGINE_URL, TIMEOUT_MS)
        .await
        .expect("engine should start")
}

async fn sleep(ms: i32) {
    let promise = js_sys::Promise::new(&mut |resolve, _| {
        web_sys::window()
            .unwrap()
            .set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, ms)
            .unwrap();
    });
    JsFuture::from(promise).await.unwrap();
}

#[wasm_bindgen_test]
async fn a_cancelled_analysis_does_not_leak_into_the_next() {
    let mut engine = spawn_engine().await;
    {
        let slow = engine.analyse(START, 18, 5);
        let cancel = sleep(300);
        pin_mut!(slow, cancel);
        select(slow, cancel).await;
    }

    let analysis = engine.analyse(MATE_IN_ONE, 10, 1).await.unwrap();

    assert_eq!(analysis.best_move.as_deref(), Some("a1a8"));
    assert_eq!(analysis.lines.len(), 1);
}

#[wasm_bindgen_test]
async fn a_script_that_fails_to_load_is_a_worker_error() {
    js_sys::eval("globalThis.Worker = Worker.prototype.constructor").unwrap();

    let result = Engine::spawn("engine/missing.js", 5_000).await;

    assert!(
        matches!(result, Err(EngineError::Worker(_))),
        "expected a worker error, got {:?}",
        result.err()
    );
}

#[wasm_bindgen_test]
async fn a_checkmated_position_is_evaluated_as_mate_in_zero() {
    let mut engine = spawn_engine().await;
    let fools_mate = "rnb1kbnr/pppp1ppp/8/4p3/6Pq/5P2/PPPPP2P/RNBQKBNR w KQkq - 1 3";

    let analysis = engine.analyse(fools_mate, 10, 1).await.unwrap();

    assert_eq!(analysis.best_move, None);
    assert_eq!(analysis.lines.len(), 1);
    assert_eq!(analysis.lines[0].score, Score::Mate(0));
}

#[wasm_bindgen_test]
async fn an_empty_search_is_rejected() {
    let mut engine = spawn_engine().await;

    for (depth, lines) in [(10, 0), (0, 1)] {
        let analysis = engine.analyse(MATE_IN_ONE, depth, lines);
        let give_up = sleep(5_000);
        pin_mut!(analysis, give_up);
        match select(analysis, give_up).await {
            Either::Left((result, _)) => assert!(
                matches!(result, Err(EngineError::InvalidSearch)),
                "depth {depth}, lines {lines}: expected InvalidSearch, got {result:?}"
            ),
            Either::Right(_) => panic!("depth {depth}, lines {lines}: search never returned"),
        }
    }
}
