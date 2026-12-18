#![cfg(target_arch = "wasm32")]
//! The nav (‹ position › and "Reiniciar partida") on a phone: it stays inside the board's column
//! and keeps its height whatever the position label says.

use std::collections::HashMap;

use chess_review::review::GameReview;
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use wasm_bindgen_test::*;
use web_sys::{Element, HtmlElement};

wasm_bindgen_test_configure!(run_in_browser);

const LONG_GAME: &str = "1. e4 e5 2. Nf3 Nc6 3. Bb5 a6 4. Ba4 Nf6 5. O-O Be7 6. Re1 b5 7. Bb3 d6 8. c3 O-O 9. h3 Nb8 10. d4 Nbd7 11. c4 c6 12. cxb5 axb5";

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

fn rect(element: &Element) -> web_sys::DomRect {
    element.get_bounding_client_rect()
}

#[wasm_bindgen_test]
async fn the_nav_fits_a_phone_column_at_any_position() {
    load_app_css().await;
    let tree = chess_review::pgn::import(LONG_GAME).unwrap();
    let container: HtmlElement = document()
        .create_element("div")
        .unwrap()
        .dyn_into()
        .unwrap();
    // A 390px-wide phone: 390 − 2rem padding (the eval bar sits above the board).
    container.set_attribute("style", "--board: 358px").unwrap();
    document().body().unwrap().append_child(&container).unwrap();
    leptos::mount::mount_to(container.clone(), move || {
        view! { <GameReview tree=tree classes=Signal::derive(HashMap::new) /> }
    })
    .forget();
    sleep(100).await;
    let column = container.query_selector(".board-column").unwrap().unwrap();
    let nav = container.query_selector(".nav").unwrap().unwrap();
    let start_height = rect(&nav).height();
    // The last row, whose label is the longest: "12... axb5".
    let rows = container
        .query_selector_all("ol.move-list button.ply")
        .unwrap();
    let last: HtmlElement = rows.get(rows.length() - 1).unwrap().dyn_into().unwrap();
    last.click();
    sleep(50).await;
    let right = rect(&column).right();
    let children = nav.children();
    for index in 0..children.length() {
        let child = children.item(index).unwrap();
        assert!(
            rect(&child).right() <= right + 0.5,
            "{} ends at {} past the column's {right}",
            child.class_name(),
            rect(&child).right()
        );
    }
    assert_eq!(
        rect(&nav).height(),
        start_height,
        "the nav keeps its height"
    );
    let position = nav.query_selector(".position").unwrap().unwrap();
    let next = nav.query_selector("button.next").unwrap().unwrap();
    assert!(
        rect(&position).height() <= rect(&next).height(),
        "the label {:?} wraps: {} tall",
        position.text_content(),
        rect(&position).height()
    );
}
