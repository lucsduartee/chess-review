#![cfg(target_arch = "wasm32")]
//! The paired side list at its desktop width (13.5rem): a long move with its symbol stays in
//! its cell, and the list never scrolls sideways.

use std::collections::HashMap;

use chess_review::analysis::MoveClass;
use chess_review::review::GameReview;
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use wasm_bindgen_test::*;
use web_sys::HtmlElement;

wasm_bindgen_test_configure!(run_in_browser);

/// Ends with White's longest kind of move: a capture that promotes with check.
const PROMOTION: &str = "1. e4 d5 2. exd5 c6 3. dxc6 Qa5 4. cxb7 Kd8 5. bxc8=Q+";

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

#[wasm_bindgen_test]
async fn a_long_move_and_its_symbol_fit_the_desktop_list() {
    load_app_css().await;
    let tree = chess_review::pgn::import(PROMOTION).unwrap();
    // Every move a blunder: the widest symbol in every cell.
    let classes: HashMap<_, _> = tree
        .mainline()
        .into_iter()
        .map(|node| (node, MoveClass::Blunder))
        .collect();
    let container: HtmlElement = document()
        .create_element("div")
        .unwrap()
        .dyn_into()
        .unwrap();
    document().body().unwrap().append_child(&container).unwrap();
    leptos::mount::mount_to(container.clone(), move || {
        view! { <GameReview tree=tree classes=Signal::derive(move || classes.clone()) /> }
    })
    .forget();
    sleep(100).await;
    let last = container
        .query_selector_all("ol.move-list button.ply")
        .unwrap();
    let last = last.get(last.length() - 1).unwrap().text_content().unwrap();
    assert_eq!(last.trim(), "bxc8=Q+??", "the widest cell is on the page");
    let list: HtmlElement = container
        .query_selector("ol.move-list")
        .unwrap()
        .unwrap()
        .dyn_into()
        .unwrap();
    // The width the list gets as a desktop column.
    list.style().set_property("width", "13.5rem").unwrap();
    sleep(30).await;
    assert!(
        list.scroll_width() <= list.client_width(),
        "the list scrolls sideways: {} > {}",
        list.scroll_width(),
        list.client_width()
    );
    let cells = list.query_selector_all("button.ply").unwrap();
    for index in 0..cells.length() {
        let cell: HtmlElement = cells.get(index).unwrap().dyn_into().unwrap();
        assert!(
            cell.scroll_width() <= cell.client_width(),
            "{:?} does not fit its cell",
            cell.text_content()
        );
    }
}
