#![cfg(target_arch = "wasm32")]
//! Acceptance for #46: the side list has one row per move number, `1 │ e4 │ e5`, the number
//! written once and each move its own cell.

use std::collections::HashMap;

use chess_review::review::GameReview;
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use wasm_bindgen_test::*;
use web_sys::{Element, HtmlElement};

wasm_bindgen_test_configure!(run_in_browser);

/// Seven plies: the last row holds White's 4. Qxf7# alone.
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

async fn mount() -> HtmlElement {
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
    container
}

fn all(element: &Element, selector: &str) -> Vec<Element> {
    let found = element.query_selector_all(selector).unwrap();
    (0..found.length())
        .map(|index| found.get(index).unwrap().dyn_into().unwrap())
        .collect()
}

fn text(element: &Element) -> String {
    element
        .text_content()
        .unwrap_or_default()
        .trim()
        .to_string()
}

/// Each row as its number and the text of its cells.
fn rows(container: &HtmlElement) -> Vec<(String, Vec<String>)> {
    all(container, "ol.move-list > li")
        .iter()
        .map(|row| {
            let number = row
                .query_selector(".move-number")
                .unwrap()
                .map(|number| text(&number))
                .unwrap_or_default();
            let cells = all(row, "button.ply").iter().map(text).collect();
            (number, cells)
        })
        .collect()
}

#[wasm_bindgen_test]
async fn each_move_number_is_one_row_with_its_two_moves() {
    let container = mount().await;
    let pair = |number: &str, cells: &[&str]| {
        (
            number.to_string(),
            cells
                .iter()
                .map(|cell| cell.to_string())
                .collect::<Vec<_>>(),
        )
    };
    assert_eq!(
        rows(&container),
        [
            pair("1", &["e4", "e5"]),
            pair("2", &["Qh5", "Nc6"]),
            pair("3", &["Bc4", "Nf6"]),
            pair("4", &["Qxf7#"]),
        ]
    );
}

#[wasm_bindgen_test]
async fn only_the_shown_moves_cell_is_marked() {
    let container = mount().await;
    // 2... Nc6: the fourth ply.
    let cells = all(&container, "ol.move-list button.ply");
    cells[3].dyn_ref::<HtmlElement>().unwrap().click();
    sleep(30).await;
    let marked: Vec<String> = all(&container, "ol.move-list [aria-current=\"true\"]")
        .iter()
        .map(text)
        .collect();
    assert_eq!(marked, ["Nc6"]);
}
