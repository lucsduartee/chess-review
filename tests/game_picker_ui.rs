#![cfg(target_arch = "wasm32")]

use chess_review::game_picker::GamePicker;
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use wasm_bindgen_test::*;
use web_sys::{HtmlElement, HtmlInputElement};

wasm_bindgen_test_configure!(run_in_browser);

async fn sleep(ms: i32) {
    let promise = js_sys::Promise::new(&mut |resolve, _| {
        web_sys::window()
            .unwrap()
            .set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, ms)
            .unwrap();
    });
    JsFuture::from(promise).await.unwrap();
}

#[wasm_bindgen_test]
async fn an_unknown_user_shows_a_message() {
    leptos::mount::mount_to_body(|| view! { <GamePicker api_base="tests/fixtures/chesscom" /> });
    let input: HtmlInputElement = document()
        .query_selector("input.username")
        .unwrap()
        .unwrap()
        .dyn_into()
        .unwrap();
    input.set_value("nosuchuser");
    input
        .dispatch_event(&web_sys::Event::new("input").unwrap())
        .unwrap();
    let search: HtmlElement = document()
        .query_selector("button.search")
        .unwrap()
        .unwrap()
        .dyn_into()
        .unwrap();

    search.click();

    let status = document().query_selector("p.status").unwrap().unwrap();
    for _ in 0..100 {
        if status.text_content().unwrap() == "Usuário não encontrado no Chess.com" {
            return;
        }
        sleep(50).await;
    }
    panic!("status stayed {:?}", status.text_content());
}
