#![cfg(target_arch = "wasm32")]
//! Acceptance for #41: once "Analisar" judged the game move a fork leaves from, the fork's
//! Miss rule uses that judgment instead of its own live one.

use std::collections::HashMap;

use chess_review::analysis::Judgment;
use chess_review::move_tree::{MoveTree, NodeId};
use chess_review::review::GameReview;
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use wasm_bindgen_test::*;
use web_sys::{Element, HtmlElement};

wasm_bindgen_test_configure!(run_in_browser);

/// 3...Nf6?? lets 4. Qxf7# through; 4. a3 gives that win back.
const SCHOLARS_MATE: &str = "1. e4 e5 2. Qh5 Nc6 3. Bc4 Nf6 4. Qxf7#";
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

/// Mounts the review; `judgments` stands for what "Analisar" said about each game move.
async fn mount(judgments: impl Fn(&MoveTree) -> HashMap<NodeId, Option<Judgment>>) -> HtmlElement {
    // The test runner wraps `Worker` in a blob, which breaks Stockfish's own `.wasm` lookup.
    js_sys::eval("globalThis.Worker = Worker.prototype.constructor").unwrap();
    let tree = chess_review::pgn::import(SCHOLARS_MATE).unwrap();
    let judgments = judgments(&tree);
    let container: HtmlElement = document()
        .create_element("div")
        .unwrap()
        .dyn_into()
        .unwrap();
    document().body().unwrap().append_child(&container).unwrap();
    leptos::mount::mount_to(container.clone(), move || {
        view! {
            <GameReview
                tree=tree
                classes=Signal::derive(HashMap::new)
                judgments=Signal::derive(move || judgments.clone())
            />
        }
    })
    .forget();
    sleep(100).await;
    container
}

/// 3...Nf6 on the board, then 4. a3 off the game.
async fn fork_after_nf6(container: &HtmlElement) -> String {
    for _ in 0..6 {
        press("ArrowRight");
        sleep(30).await;
    }
    click_move(container, "a2a3").await;
    wait_chip_class(container, 0).await
}

#[wasm_bindgen_test]
async fn a_win_given_back_after_a_move_analysed_as_fine_is_not_a_miss() {
    let container = mount(|tree| {
        tree.mainline()
            .into_iter()
            .map(|node| (node, None))
            .collect()
    })
    .await;
    assert_eq!(fork_after_nf6(&container).await, "blunder");
}

#[wasm_bindgen_test]
async fn without_the_analysis_the_fork_judges_the_game_move_itself() {
    let container = mount(|_| HashMap::new()).await;
    assert_eq!(fork_after_nf6(&container).await, "miss");
}
