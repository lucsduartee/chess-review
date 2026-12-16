#![cfg(target_arch = "wasm32")]

use chess_review::App;
use leptos::prelude::*;
use wasm_bindgen_test::*;

wasm_bindgen_test_configure!(run_in_browser);

#[wasm_bindgen_test]
fn app_shows_the_title() {
    leptos::mount::mount_to_body(App);

    let heading = document()
        .query_selector("h1")
        .unwrap()
        .expect("App rendered no <h1>");
    assert_eq!(heading.text_content().as_deref(), Some("chess-review"));
}
