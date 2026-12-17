#![cfg(target_arch = "wasm32")]
//! Acceptance for #33: each fork move shows its class symbol in its chip and as the board badge.

use std::collections::HashMap;

use chess_review::review::GameReview;
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use wasm_bindgen_test::*;
use web_sys::{Element, HtmlElement};

wasm_bindgen_test_configure!(run_in_browser);

/// Opens with 1. d4, so 1. f3 starts a fork at the root.
const GAME: &str = include_str!("fixtures/chesscom-game.pgn");
const CLASSES: [&str; 8] = [
    "great",
    "best",
    "excellent",
    "good",
    "inaccuracy",
    "mistake",
    "blunder",
    "miss",
];

async fn sleep(ms: i32) {
    let promise = js_sys::Promise::new(&mut |resolve, _| {
        web_sys::window()
            .unwrap()
            .set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, ms)
            .unwrap();
    });
    JsFuture::from(promise).await.unwrap();
}

/// Tests share one page, so each mounts its own review in its own container.
async fn mount() -> HtmlElement {
    // The test runner wraps `Worker` in a blob, which breaks Stockfish's own `.wasm` lookup.
    js_sys::eval("globalThis.Worker = Worker.prototype.constructor").unwrap();
    let tree = chess_review::pgn::import(GAME).unwrap();
    let container: HtmlElement = document()
        .create_element("div")
        .unwrap()
        .dyn_into()
        .unwrap();
    document().body().unwrap().append_child(&container).unwrap();
    leptos::mount::mount_to(container.clone(), move || {
        view! { <GameReview tree=tree classes=Signal::derive(HashMap::new) /> }
    })
    .forget();
    sleep(100).await;
    container
}

fn press(key: &str) {
    let init = web_sys::KeyboardEventInit::new();
    init.set_key(key);
    init.set_cancelable(true);
    let event =
        web_sys::KeyboardEvent::new_with_keyboard_event_init_dict("keydown", &init).unwrap();
    window().dispatch_event(&event).unwrap();
}

/// Leptos delegates `click`, so the event must bubble.
fn click(element: &Element) {
    let init = web_sys::EventInit::new();
    init.set_bubbles(true);
    let event = web_sys::Event::new_with_event_init_dict("click", &init).unwrap();
    element.dispatch_event(&event).unwrap();
}

fn find(container: &HtmlElement, selector: &str) -> Option<Element> {
    container.query_selector(selector).unwrap()
}

/// Plays `uci` by clicking its two squares, waiting only for the render, not the engine.
async fn click_move(container: &HtmlElement, uci: &str) {
    for square in [&uci[0..2], &uci[2..4]] {
        click(&find(container, &format!("rect[data-square=\"{square}\"]")).unwrap());
        sleep(30).await;
    }
}

fn fen(container: &HtmlElement) -> String {
    find(container, "svg.board")
        .unwrap()
        .get_attribute("data-fen")
        .unwrap()
}

fn chip(container: &HtmlElement, index: u32) -> Element {
    container
        .query_selector_all("section.fork button.fork-move")
        .unwrap()
        .get(index)
        .and_then(|node| node.dyn_into().ok())
        .unwrap_or_else(|| panic!("chip {index}"))
}

/// The class named by an element's `.symbol` or by the element itself (a badge).
fn class_of(element: &Element) -> Option<String> {
    let list = element.class_list();
    CLASSES
        .into_iter()
        .find(|class| list.contains(class))
        .map(str::to_string)
}

fn chip_class(container: &HtmlElement, index: u32) -> Option<String> {
    chip(container, index)
        .query_selector(".symbol")
        .unwrap()
        .and_then(|symbol| class_of(&symbol))
}

/// Waits for the engine to classify chip `index`.
async fn wait_chip_class(container: &HtmlElement, index: u32) -> String {
    for _ in 0..1200 {
        if let Some(class) = chip_class(container, index) {
            return class;
        }
        sleep(50).await;
    }
    panic!("chip {index} was never classified");
}

/// The badge on the board: its class and square.
fn badge(container: &HtmlElement) -> Option<(String, String)> {
    let badge = find(container, "g.badge")?;
    Some((class_of(&badge)?, badge.get_attribute("data-square")?))
}

#[wasm_bindgen_test]
async fn a_fork_blunder_is_marked_in_its_chip_and_on_the_board() {
    let container = mount().await;
    for uci in ["f2f3", "e7e5", "g2g4"] {
        click_move(&container, uci).await;
    }
    // 2. g4 lets 2...Qh4# through.
    assert_eq!(wait_chip_class(&container, 2).await, "blunder");
    assert_eq!(
        badge(&container),
        Some(("blunder".to_string(), "g4".to_string()))
    );
}

#[wasm_bindgen_test]
async fn a_pending_fork_move_has_no_symbol_and_the_board_still_answers() {
    let container = mount().await;
    click_move(&container, "f2f3").await;
    let after = fen(&container);
    assert!(
        chip(&container, 0)
            .query_selector(".symbol")
            .unwrap()
            .is_none(),
        "no symbol before the engine answers"
    );
    assert!(
        badge(&container).is_none(),
        "no badge before the engine answers"
    );
    press("ArrowLeft");
    sleep(30).await;
    assert_ne!(fen(&container), after, "← works while the engine runs");
}

#[wasm_bindgen_test]
async fn a_chip_and_its_badge_show_the_same_class() {
    let container = mount().await;
    for uci in ["f2f3", "e7e5"] {
        click_move(&container, uci).await;
    }
    let class = wait_chip_class(&container, 0).await;
    click(&chip(&container, 0));
    sleep(30).await;
    assert_eq!(badge(&container), Some((class, "f3".to_string())));
}

#[wasm_bindgen_test]
async fn the_engines_own_move_is_best_or_great() {
    let container = mount().await;
    click_move(&container, "f2f3").await;
    let mut best = None;
    for _ in 0..1200 {
        best = find(&container, ".arrow.best").and_then(|arrow| arrow.get_attribute("data-uci"));
        if best.is_some() {
            break;
        }
        sleep(50).await;
    }
    let best = best.expect("the engine's best move after 1. f3");
    click_move(&container, &best).await;
    let class = wait_chip_class(&container, 1).await;
    assert!(
        class == "best" || class == "great",
        "{best} is the engine's move, got {class}"
    );
}
