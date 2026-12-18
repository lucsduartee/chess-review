#![cfg(target_arch = "wasm32")]
//! Acceptance for #32: fork mode, a manual path below the board with return and restart.

use std::collections::HashMap;

use chess_review::move_tree::{MoveTree, NodeId};
use chess_review::review::GameReview;
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use wasm_bindgen_test::*;
use web_sys::{Element, HtmlElement};

wasm_bindgen_test_configure!(run_in_browser);

const GAME: &str = include_str!("fixtures/chesscom-game.pgn");

async fn sleep(ms: i32) {
    let promise = js_sys::Promise::new(&mut |resolve, _| {
        web_sys::window()
            .unwrap()
            .set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, ms)
            .unwrap();
    });
    JsFuture::from(promise).await.unwrap();
}

/// The app's real stylesheet: the runner serves the crate root, so `index.html` is fetchable.
async fn load_app_css() {
    if document()
        .query_selector("style[data-app]")
        .unwrap()
        .is_some()
    {
        return;
    }
    let response: web_sys::Response = JsFuture::from(window().fetch_with_str("index.html"))
        .await
        .unwrap()
        .dyn_into()
        .unwrap();
    let html = JsFuture::from(response.text().unwrap())
        .await
        .unwrap()
        .as_string()
        .unwrap();
    let css = html
        .split("<style>")
        .nth(1)
        .unwrap()
        .split("</style>")
        .next()
        .unwrap();
    let style = document().create_element("style").unwrap();
    style.set_attribute("data-app", "").unwrap();
    style.set_text_content(Some(css));
    document().head().unwrap().append_child(&style).unwrap();
}

/// Tests share one page, so each mounts its own review in its own container.
async fn mount() -> (HtmlElement, MoveTree) {
    load_app_css().await;
    let tree = chess_review::pgn::import(GAME).unwrap();
    let container: HtmlElement = document()
        .create_element("div")
        .unwrap()
        .dyn_into()
        .unwrap();
    document().body().unwrap().append_child(&container).unwrap();
    let mounted = tree.clone();
    leptos::mount::mount_to(container.clone(), move || {
        view! { <GameReview tree=mounted classes=Signal::derive(HashMap::new) /> }
    })
    .forget();
    sleep(100).await;
    (container, tree)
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

fn square(container: &HtmlElement, name: &str) -> Element {
    container
        .query_selector(&format!("rect[data-square=\"{name}\"]"))
        .unwrap()
        .unwrap()
}

async fn click_square(container: &HtmlElement, name: &str) {
    click(&square(container, name));
    sleep(30).await;
}

fn fen(container: &HtmlElement) -> String {
    container
        .query_selector("svg.board")
        .unwrap()
        .unwrap()
        .get_attribute("data-fen")
        .unwrap()
}

fn selected(container: &HtmlElement) -> Option<String> {
    container
        .query_selector("rect.selected")
        .unwrap()
        .and_then(|rect| rect.get_attribute("data-square"))
}

async fn forward(plies: usize) {
    for _ in 0..plies {
        press("ArrowRight");
        sleep(20).await;
    }
}

/// A legal move from `node` other than `not`, as UCI: no castling, no promotion.
fn other_move(tree: &MoveTree, node: NodeId, not: &str) -> String {
    use shakmaty::{CastlingMode, Position};
    tree.position(node)
        .legal_moves()
        .iter()
        .filter(|mv| !mv.is_castle() && mv.promotion().is_none())
        .map(|mv| mv.to_uci(CastlingMode::Standard).to_string())
        .find(|uci| uci != not)
        .unwrap()
}

/// Plays `uci` by clicking its two squares.
async fn click_move(container: &HtmlElement, uci: &str) {
    click_square(container, &uci[0..2]).await;
    click_square(container, &uci[2..4]).await;
}

/// The fork's chips: label and whether it is the shown one.
fn chips(container: &HtmlElement) -> Vec<(String, bool)> {
    let found = container
        .query_selector_all("section.fork button.fork-move")
        .unwrap();
    (0..found.length())
        .filter_map(|index| found.get(index))
        .filter_map(|node| node.dyn_into::<Element>().ok())
        .map(|chip| {
            (
                chip.text_content().unwrap_or_default().trim().to_string(),
                chip.get_attribute("aria-current").as_deref() == Some("true"),
            )
        })
        .collect()
}

fn current_chip(container: &HtmlElement) -> Option<usize> {
    chips(container).iter().position(|(_, current)| *current)
}

fn button(container: &HtmlElement, selector: &str) -> Element {
    container
        .query_selector(selector)
        .unwrap()
        .unwrap_or_else(|| panic!("{selector}"))
}

async fn step(key: &str) {
    press(key);
    sleep(30).await;
}

/// Opens a fork at ply 4 with one manual move, and returns the tree with that move played.
async fn open_fork(container: &HtmlElement, tree: &MoveTree) -> (MoveTree, NodeId) {
    forward(4).await;
    let main = tree.mainline();
    let manual = other_move(tree, main[3], &tree.uci(main[4]).unwrap());
    click_move(container, &manual).await;
    let mut played = tree.clone();
    let node = played.play(main[3], &manual).unwrap();
    (played, node)
}

#[wasm_bindgen_test]
async fn a_manual_move_opens_a_fork_that_the_arrows_follow() {
    let (container, tree) = mount().await;
    assert!(container.query_selector("section.fork").unwrap().is_none());
    let main = tree.mainline();
    let (mut played, first) = open_fork(&container, &tree).await;
    let chips_now = chips(&container);
    assert_eq!(chips_now.len(), 1);
    assert!(chips_now[0].1, "the manual move is current");
    assert!(
        chips_now[0].0.starts_with("3."),
        "numbered SAN: {:?}",
        chips_now[0].0
    );

    let reply = other_move(&played, first, "");
    click_move(&container, &reply).await;
    let second = played.play(first, &reply).unwrap();
    assert_eq!(current_chip(&container), Some(1));
    assert_eq!(fen(&container), played.fen(second));

    step("ArrowLeft").await;
    assert_eq!(current_chip(&container), Some(0));
    step("ArrowLeft").await;
    assert_eq!(
        fen(&container),
        tree.fen(main[3]),
        "back at the branch point"
    );
    step("ArrowRight").await;
    step("ArrowRight").await;
    assert_eq!(
        fen(&container),
        played.fen(second),
        "→ follows the fork, not the game"
    );
}

#[wasm_bindgen_test]
async fn returning_to_the_game_drops_the_fork() {
    let (container, tree) = mount().await;
    let main = tree.mainline();
    open_fork(&container, &tree).await;

    click(&button(&container, "section.fork button.fork-exit"));
    sleep(30).await;
    assert_eq!(fen(&container), tree.fen(main[3]));
    let marked = container
        .query_selector("ol.move-list button.ply[aria-current=\"true\"]")
        .unwrap()
        .unwrap();
    assert_eq!(
        marked.text_content().unwrap().trim(),
        tree.san(main[3]).unwrap()
    );
    assert_eq!(chips(&container).len(), 0, "the fork is gone");
    step("ArrowRight").await;
    assert_eq!(
        fen(&container),
        tree.fen(main[4]),
        "→ follows the game again"
    );
}

#[wasm_bindgen_test]
async fn a_new_manual_move_replaces_the_rest_of_the_fork_or_the_whole_fork() {
    let (container, tree) = mount().await;
    let main = tree.mainline();
    let (mut played, first) = open_fork(&container, &tree).await;
    let reply = other_move(&played, first, "");
    click_move(&container, &reply).await;
    let second = played.play(first, &reply).unwrap();
    let third_move = other_move(&played, second, "");
    click_move(&container, &third_move).await;
    assert_eq!(chips(&container).len(), 3);

    // Back to the first manual move and a different reply: the rest of the fork goes.
    step("ArrowLeft").await;
    step("ArrowLeft").await;
    let other_reply = other_move(&played, first, &reply);
    click_move(&container, &other_reply).await;
    let replaced = played.play(first, &other_reply).unwrap();
    assert_eq!(chips(&container).len(), 2);
    assert_eq!(current_chip(&container), Some(1));
    assert_eq!(fen(&container), played.fen(replaced));

    // A manual move from another point of the game starts a new fork.
    click(&button(&container, "section.fork button.fork-exit"));
    sleep(30).await;
    step("ArrowLeft").await;
    step("ArrowLeft").await;
    let elsewhere = other_move(&tree, main[1], &tree.uci(main[2]).unwrap());
    click_move(&container, &elsewhere).await;
    assert_eq!(chips(&container).len(), 1);
    assert_eq!(current_chip(&container), Some(0));
}

#[wasm_bindgen_test]
async fn playing_the_game_move_after_leaving_opens_no_fork() {
    let (container, tree) = mount().await;
    let main = tree.mainline();
    open_fork(&container, &tree).await;
    click(&button(&container, "section.fork button.fork-exit"));
    sleep(30).await;
    click_move(&container, &tree.uci(main[4]).unwrap()).await;
    assert_eq!(fen(&container), tree.fen(main[4]));
    assert_eq!(chips(&container).len(), 0, "the game's move opens no fork");
    assert_eq!(current_chip(&container), None);
}

#[wasm_bindgen_test]
async fn restart_goes_back_to_the_start_and_drops_the_fork() {
    let (container, tree) = mount().await;
    let main = tree.mainline();
    open_fork(&container, &tree).await;
    click_square(&container, "a2").await;
    click(&button(&container, ".nav button.restart"));
    sleep(30).await;
    assert_eq!(fen(&container), tree.fen(tree.root()));
    assert!(container.query_selector("section.fork").unwrap().is_none());
    assert_eq!(selected(&container), None);
    step("ArrowRight").await;
    assert_eq!(fen(&container), tree.fen(main[0]));
}

#[wasm_bindgen_test]
async fn a_fork_position_is_evaluated() {
    // The test runner wraps `Worker` in a blob, which breaks Stockfish's own `.wasm` lookup.
    js_sys::eval("globalThis.Worker = Worker.prototype.constructor").unwrap();
    let (container, tree) = mount().await;
    let (played, first) = open_fork(&container, &tree).await;
    let wanted = played.fen(first);
    for _ in 0..400 {
        let shown = button(&container, ".eval").get_attribute("data-fen");
        if shown.as_deref() == Some(wanted.as_str()) {
            return;
        }
        sleep(50).await;
    }
    panic!("the fork position was never evaluated");
}

#[wasm_bindgen_test]
async fn a_manual_move_elsewhere_replaces_a_live_fork() {
    let (container, tree) = mount().await;
    let main = tree.mainline();
    open_fork(&container, &tree).await;
    // ← keeps the fork, so this move meets a live one.
    step("ArrowLeft").await;
    step("ArrowLeft").await;
    step("ArrowLeft").await;
    assert_eq!(fen(&container), tree.fen(main[1]));
    let elsewhere = other_move(&tree, main[1], &tree.uci(main[2]).unwrap());
    click_move(&container, &elsewhere).await;
    assert_eq!(chips(&container).len(), 1);
    assert_eq!(current_chip(&container), Some(0));
}

#[wasm_bindgen_test]
async fn playing_the_game_move_from_the_branch_keeps_the_fork() {
    let (container, tree) = mount().await;
    let main = tree.mainline();
    open_fork(&container, &tree).await;
    step("ArrowLeft").await;
    click_move(&container, &tree.uci(main[4]).unwrap()).await;
    assert_eq!(fen(&container), tree.fen(main[4]));
    assert_eq!(
        chips(&container).len(),
        1,
        "the game's own move leaves the fork alone"
    );
    assert_eq!(current_chip(&container), None);
}
