#![cfg(target_arch = "wasm32")]
//! Acceptance for #31: click play accepts only legal moves, marks targets and slides.

use std::collections::HashMap;

use chess_review::move_tree::MoveTree;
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

fn targets(container: &HtmlElement) -> Vec<String> {
    let found = container.query_selector_all("circle.target").unwrap();
    let mut names: Vec<String> = (0..found.length())
        .filter_map(|index| found.get(index))
        .filter_map(|node| node.dyn_into::<Element>().ok())
        .filter_map(|target| target.get_attribute("data-square"))
        .collect();
    names.sort();
    names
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

fn slides(container: &HtmlElement) -> Vec<String> {
    let moving = container
        .query_selector_all("svg.board text.piece.moving")
        .unwrap();
    let mut styles: Vec<String> = (0..moving.length())
        .filter_map(|index| moving.item(index))
        .filter_map(|node| node.dyn_into::<Element>().ok())
        .map(|piece| piece.get_attribute("style").unwrap_or_default())
        .collect();
    styles.sort();
    styles
}

async fn forward(plies: usize) {
    for _ in 0..plies {
        press("ArrowRight");
        sleep(20).await;
    }
}

#[wasm_bindgen_test]
async fn selecting_a_piece_marks_only_its_legal_targets() {
    let (container, _) = mount().await;
    click_square(&container, "d2").await;
    assert_eq!(targets(&container), ["d3", "d4"]);
    // Another own piece takes over the selection and its targets.
    click_square(&container, "g1").await;
    assert_eq!(selected(&container).as_deref(), Some("g1"));
    assert_eq!(targets(&container), ["f3", "h3"]);
}

#[wasm_bindgen_test]
async fn an_illegal_square_plays_nothing() {
    let (container, _) = mount().await;
    let before = fen(&container);
    click_square(&container, "d2").await;
    click_square(&container, "d5").await;
    assert_eq!(fen(&container), before);
    assert_eq!(selected(&container), None);
    assert!(targets(&container).is_empty());
}

#[wasm_bindgen_test]
async fn a_click_move_slides_like_the_arrow_key() {
    let (container, _) = mount().await;
    let before = fen(&container);
    click_square(&container, "g1").await;
    click_square(&container, "f3").await;
    assert_ne!(fen(&container), before);
    assert_eq!(slides(&container), ["--dx: 1px; --dy: 2px"]);
}

#[wasm_bindgen_test]
async fn castling_by_click_targets_the_king_square_and_slides_both_pieces() {
    let (container, _) = mount().await;
    // 6... O-O is ply 12: from ply 11 Black castles short.
    forward(11).await;
    click_square(&container, "e8").await;
    let marked = targets(&container);
    assert!(
        marked.contains(&"g8".to_string()),
        "g8 is a target: {marked:?}"
    );
    assert!(!marked.contains(&"h8".to_string()), "h8 is not: {marked:?}");
    click_square(&container, "g8").await;
    assert_eq!(
        slides(&container),
        ["--dx: -2px; --dy: 0px", "--dx: 2px; --dy: 0px"]
    );
}

#[wasm_bindgen_test]
async fn a_capture_by_click_fades_the_taken_piece() {
    let (container, tree) = mount().await;
    // 8... Nxg4 is ply 16.
    forward(15).await;
    let uci = tree.uci(tree.mainline()[15]).unwrap();
    click_square(&container, &uci[0..2]).await;
    click_square(&container, &uci[2..4]).await;
    let ghost = container
        .query_selector("svg.board text.piece.captured")
        .unwrap()
        .expect("ghost");
    assert_eq!(ghost.get_attribute("x").as_deref(), Some("6.5"));
}
