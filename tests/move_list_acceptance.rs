#![cfg(target_arch = "wasm32")]
//! Acceptance for #30: the game's moves in a scrollable column beside the board.

use std::collections::HashMap;

use chess_review::analysis::MoveClass;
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
async fn mount(
    classes: HashMap<chess_review::move_tree::NodeId, MoveClass>,
) -> (HtmlElement, MoveTree) {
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
        view! { <GameReview tree=mounted classes=Signal::derive(move || classes.clone()) /> }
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

fn rows(container: &HtmlElement) -> Vec<HtmlElement> {
    let found = container
        .query_selector_all("ol.move-list button.ply")
        .unwrap();
    (0..found.length())
        .filter_map(|index| found.get(index))
        .filter_map(|node| node.dyn_into::<HtmlElement>().ok())
        .collect()
}

fn current_rows(container: &HtmlElement) -> Vec<usize> {
    rows(container)
        .iter()
        .enumerate()
        .filter(|(_, row)| row.get_attribute("aria-current").as_deref() == Some("true"))
        .map(|(index, _)| index)
        .collect()
}

fn list(container: &HtmlElement) -> HtmlElement {
    container
        .query_selector("ol.move-list")
        .unwrap()
        .expect("ol.move-list")
        .dyn_into()
        .unwrap()
}

/// The row lies inside the list's visible box.
fn visible_in_list(container: &HtmlElement, row: &HtmlElement) -> bool {
    let (outer, inner) = (
        list(container).get_bounding_client_rect(),
        row.get_bounding_client_rect(),
    );
    inner.top() >= outer.top() - 1.0 && inner.bottom() <= outer.bottom() + 1.0
}

#[wasm_bindgen_test]
async fn the_list_has_one_numbered_row_per_move() {
    let (container, tree) = mount(HashMap::new()).await;
    let texts: Vec<String> = rows(&container)
        .iter()
        .map(|row| row.text_content().unwrap_or_default().trim().to_string())
        .collect();
    assert_eq!(texts.len(), tree.mainline().len());
    assert_eq!(texts[0], "1. d4");
    assert_eq!(texts[1], "1... Nf6");
}

#[wasm_bindgen_test]
async fn the_current_row_follows_the_keys_and_the_buttons() {
    let (container, _) = mount(HashMap::new()).await;
    for _ in 0..3 {
        press("ArrowRight");
        sleep(20).await;
    }
    assert_eq!(current_rows(&container), [2]);
    click(&container.query_selector(".nav .next").unwrap().unwrap());
    sleep(20).await;
    assert_eq!(current_rows(&container), [3]);
}

#[wasm_bindgen_test]
async fn clicking_a_row_jumps_there_without_sliding() {
    let (container, tree) = mount(HashMap::new()).await;
    press("ArrowRight");
    sleep(20).await;
    click(&rows(&container)[9]);
    sleep(20).await;
    let fen = container
        .query_selector("svg.board")
        .unwrap()
        .unwrap()
        .get_attribute("data-fen")
        .unwrap();
    assert_eq!(fen, tree.fen(tree.mainline()[9]));
    assert_eq!(current_rows(&container), [9]);
    assert!(
        container
            .query_selector("svg.board text.piece.moving, svg.board text.piece.captured")
            .unwrap()
            .is_none(),
        "a jump does not animate"
    );
}

#[wasm_bindgen_test]
async fn an_analysed_row_shows_its_class() {
    let tree = chess_review::pgn::import(GAME).unwrap();
    let blunder = tree.mainline()[4];
    let (container, _) = mount(HashMap::from([(blunder, MoveClass::Blunder)])).await;
    let row = &rows(&container)[4];
    let symbol = row
        .query_selector(".symbol.blunder")
        .unwrap()
        .expect("blunder symbol");
    assert_eq!(symbol.text_content().unwrap(), "??");
    assert_eq!(row.get_attribute("title").as_deref(), Some("Erro grave"));
}

#[wasm_bindgen_test]
async fn the_list_scrolls_itself_but_not_the_page() {
    let (container, tree) = mount(HashMap::new()).await;
    let moves = list(&container);
    assert!(
        moves.scroll_height() > moves.client_height(),
        "the list has its own scroll"
    );
    // Start from the top of the page: the list must move, the page must not.
    window().scroll_to_with_x_and_y(0.0, 0.0);
    let page = window().scroll_y().unwrap();
    for _ in 0..tree.mainline().len() {
        press("ArrowRight");
        sleep(10).await;
    }
    sleep(50).await;
    let last = rows(&container).pop().unwrap();
    assert!(visible_in_list(&container, &last), "last move visible");
    assert!(moves.scroll_top() > 0);
    assert_eq!(window().scroll_y().unwrap(), page, "the page stays put");

    for _ in 0..tree.mainline().len() - 1 {
        press("ArrowLeft");
        sleep(10).await;
    }
    sleep(50).await;
    assert!(
        visible_in_list(&container, &rows(&container)[0]),
        "first move visible"
    );
}
