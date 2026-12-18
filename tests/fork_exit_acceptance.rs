#![cfg(target_arch = "wasm32")]
//! Acceptance for #50: going back to the game drops the fork, by "Voltar à partida", by a move
//! of the side list or by a point of the eval chart; ← and the fork's own chips keep it.

use std::collections::HashMap;

use chess_review::analysis::Score;
use chess_review::review::GameReview;
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use wasm_bindgen_test::*;
use web_sys::{Element, HtmlElement};

wasm_bindgen_test_configure!(run_in_browser);

/// Opens with 1. d4, so 1. e4 starts a fork at the start.
const GAME: &str = include_str!("fixtures/chesscom-game.pgn");
const START: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

async fn sleep(ms: i32) {
    let promise = js_sys::Promise::new(&mut |resolve, _| {
        web_sys::window()
            .unwrap()
            .set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, ms)
            .unwrap();
    });
    JsFuture::from(promise).await.unwrap();
}

/// A review with the chart drawn (a level score for every game position).
async fn mount() -> HtmlElement {
    let tree = chess_review::pgn::import(GAME).unwrap();
    let scores: HashMap<_, _> = std::iter::once(tree.root())
        .chain(tree.mainline())
        .map(|node| (node, Score::Cp(0)))
        .collect();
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
                scores=Signal::derive(move || scores.clone())
            />
        }
    })
    .forget();
    sleep(100).await;
    container
}

fn find(container: &HtmlElement, selector: &str) -> Element {
    container
        .query_selector(selector)
        .unwrap()
        .unwrap_or_else(|| panic!("{selector}"))
}

/// Leptos delegates `click`, so the event must bubble.
async fn click(element: &Element) {
    let init = web_sys::EventInit::new();
    init.set_bubbles(true);
    let event = web_sys::Event::new_with_event_init_dict("click", &init).unwrap();
    element.dispatch_event(&event).unwrap();
    sleep(30).await;
}

/// 1. e4 instead of the game's 1. d4.
async fn open_fork(container: &HtmlElement) {
    click(&find(container, "rect[data-square=\"e2\"]")).await;
    click(&find(container, "rect[data-square=\"e4\"]")).await;
    assert!(has_fork(container), "the fork opened");
}

fn has_fork(container: &HtmlElement) -> bool {
    container.query_selector("section.fork").unwrap().is_some()
}

fn fen(container: &HtmlElement) -> String {
    find(container, "svg.board")
        .get_attribute("data-fen")
        .unwrap()
}

#[wasm_bindgen_test]
async fn back_to_the_game_drops_the_fork() {
    let container = mount().await;
    open_fork(&container).await;
    click(&find(&container, "section.fork button.fork-exit")).await;
    assert_eq!(fen(&container), START);
    assert!(!has_fork(&container), "the fork is gone");
}

#[wasm_bindgen_test]
async fn a_move_of_the_side_list_drops_the_fork() {
    let container = mount().await;
    open_fork(&container).await;
    click(&find(&container, "ol.move-list button.ply")).await;
    assert!(!has_fork(&container), "the fork is gone");
}

#[wasm_bindgen_test]
async fn a_point_of_the_chart_drops_the_fork() {
    let container = mount().await;
    open_fork(&container).await;
    click(&find(
        &container,
        "svg.eval-chart circle.ply[data-ply=\"2\"]",
    ))
    .await;
    assert!(!has_fork(&container), "the fork is gone");
}

#[wasm_bindgen_test]
async fn going_back_inside_the_fork_keeps_it() {
    let container = mount().await;
    open_fork(&container).await;
    let window = web_sys::window().unwrap();
    let init = web_sys::KeyboardEventInit::new();
    init.set_key("ArrowLeft");
    init.set_cancelable(true);
    let event =
        web_sys::KeyboardEvent::new_with_keyboard_event_init_dict("keydown", &init).unwrap();
    window.dispatch_event(&event).unwrap();
    sleep(30).await;
    assert_eq!(fen(&container), START);
    assert!(has_fork(&container), "← keeps the fork");
    click(&find(&container, "section.fork button.fork-move")).await;
    assert!(has_fork(&container), "its chip keeps it");
    assert_ne!(fen(&container), START);
}
