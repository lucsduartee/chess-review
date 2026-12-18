#![cfg(target_arch = "wasm32")]
//! The board on a phone: the whole column (up to 34rem) once the eval bar sits above it, centered in the opened game.

use chess_review::game_picker::GamePicker;
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use wasm_bindgen_test::*;
use web_sys::{Element, HtmlElement, HtmlInputElement};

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

async fn wait_for(container: &HtmlElement, selector: &str) -> Element {
    for _ in 0..200 {
        if let Some(found) = container.query_selector(selector).unwrap() {
            return found;
        }
        sleep(20).await;
    }
    panic!("nothing matched {selector}");
}

#[wasm_bindgen_test]
async fn the_board_takes_the_column_and_is_centered_on_a_phone() {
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
    wait_for(&container, "button.search")
        .await
        .dyn_into::<HtmlElement>()
        .unwrap()
        .click();
    wait_for(&container, "ul.games button.game")
        .await
        .dyn_into::<HtmlElement>()
        .unwrap()
        .click();
    let board = wait_for(&container, ".opened-game svg.board")
        .await
        .get_bounding_client_rect();
    let game = wait_for(&container, ".opened-game")
        .await
        .get_bounding_client_rect();
    // body has 1rem padding on each side; 34rem caps the board.
    let expected = (window()
        .document()
        .unwrap()
        .document_element()
        .unwrap()
        .client_width() as f64
        - 32.0)
        .min(544.0);
    assert!(
        (board.width() - expected).abs() <= 1.0,
        "board {} wide, expected {expected}",
        board.width()
    );
    let (left, right) = (board.left() - game.left(), game.right() - board.right());
    assert!(
        (left - right).abs() <= 1.0,
        "board off center: {left} left, {right} right"
    );
}
