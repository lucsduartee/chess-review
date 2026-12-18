#![cfg(target_arch = "wasm32")]
//! Acceptance for #47: on a phone (one column, under 900px) the eval bar lies across the top of
//! the board, as wide as it, and the board takes the whole column.

use std::collections::HashMap;

use chess_review::review::GameReview;
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use wasm_bindgen_test::*;
use web_sys::{DomRect, HtmlElement};

wasm_bindgen_test_configure!(run_in_browser);

const SCHOLARS_MATE: &str = "1. e4 e5 2. Qh5 Nc6 3. Bc4 Nf6 4. Qxf7#";

async fn sleep(ms: i32) {
    let promise = js_sys::Promise::new(&mut |resolve, _| {
        web_sys::window()
            .unwrap()
            .set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, ms)
            .unwrap();
    });
    JsFuture::from(promise).await.unwrap();
}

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

fn rect(container: &HtmlElement, selector: &str) -> DomRect {
    container
        .query_selector(selector)
        .unwrap()
        .unwrap_or_else(|| panic!("{selector}"))
        .get_bounding_client_rect()
}

#[wasm_bindgen_test]
async fn the_eval_bar_lies_above_the_board_on_a_phone() {
    let width = window().inner_width().unwrap().as_f64().unwrap();
    assert!(
        width < 900.0,
        "the one-column layout needs a viewport under 900px, got {width}"
    );
    load_app_css().await;
    let tree = chess_review::pgn::import(SCHOLARS_MATE).unwrap();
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
    let (review, bar, board) = (
        rect(&container, ".review"),
        rect(&container, ".eval-bar"),
        rect(&container, "svg.board"),
    );
    assert!(bar.bottom() <= board.top(), "the bar sits above the board");
    assert_eq!(
        bar.width(),
        board.width(),
        "the bar is as wide as the board"
    );
    assert!(bar.width() > bar.height(), "the bar lies flat");
    assert_eq!(
        board.width(),
        review.width(),
        "the board takes the whole column"
    );
    // Level before any eval: White holds the left half.
    let white = rect(&container, ".eval-white");
    assert_eq!(white.left(), bar.left(), "White fills from the left");
    assert!(
        (white.width() - bar.width() / 2.0).abs() <= 1.0,
        "White's part is half the bar: {} of {}",
        white.width(),
        bar.width()
    );
}
