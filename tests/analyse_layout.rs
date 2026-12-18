#![cfg(target_arch = "wasm32")]
//! "Analisar" on a phone: as wide as the opened game, edge to edge.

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

async fn wait_for(container: &HtmlElement, selector: &str) -> HtmlElement {
    for _ in 0..200 {
        if let Some(found) = container.query_selector(selector).unwrap() {
            return found.dyn_into().unwrap();
        }
        sleep(20).await;
    }
    panic!("nothing matched {selector}");
}

#[wasm_bindgen_test]
async fn analyse_spans_the_opened_game_on_a_phone() {
    let width = window().inner_width().unwrap().as_f64().unwrap();
    assert!(
        width < 900.0,
        "the one-column layout needs a viewport under 900px, got {width}"
    );
    load_app_css().await;
    let container: HtmlElement = document()
        .create_element("div")
        .unwrap()
        .dyn_into()
        .unwrap();
    document().body().unwrap().append_child(&container).unwrap();
    leptos::mount::mount_to(container.clone(), || {
        view! { <GamePicker api_base="tests/fixtures/chesscom" /> }
    })
    .forget();
    let input: HtmlInputElement = wait_for(&container, "input.username")
        .await
        .dyn_into()
        .unwrap();
    input.set_value("scholarsmate");
    input
        .dispatch_event(&web_sys::Event::new("input").unwrap())
        .unwrap();
    wait_for(&container, "button.search").await.click();
    wait_for(&container, "ul.games button.game").await.click();
    let analyse = wait_for(&container, ".opened-game button.analyse").await;
    let game = wait_for(&container, ".opened-game").await;
    assert_eq!(
        analyse.get_bounding_client_rect().width(),
        game.get_bounding_client_rect().width()
    );
}
