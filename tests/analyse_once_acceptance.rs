#![cfg(target_arch = "wasm32")]
//! Acceptance for #40: "Analisar" stays disabled once the opened game is analysed.

use chess_review::game_picker::GamePicker;
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use wasm_bindgen_test::*;
use web_sys::{HtmlButtonElement, HtmlElement, HtmlInputElement};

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

/// Tests share one page, so each mounts its own picker in its own container.
fn mount_picker() -> HtmlElement {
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
    container
}

fn html(container: &HtmlElement, selector: &str) -> HtmlElement {
    container
        .query_selector(selector)
        .unwrap()
        .unwrap_or_else(|| panic!("{selector}"))
        .dyn_into()
        .unwrap()
}

/// Polls `ready` every 50 ms for up to a minute.
async fn wait_until(what: &str, ready: impl Fn() -> bool) {
    for _ in 0..1200 {
        if ready() {
            return;
        }
        sleep(50).await;
    }
    panic!("{what} never happened");
}

/// Searches `user` and opens their game number `index` (newest first); the search button
/// submits a form, so it takes a real click.
async fn open_game(picker: &HtmlElement, user: &str, index: u32) {
    if picker
        .query_selector("ul.games button.game")
        .unwrap()
        .is_none()
    {
        let input: HtmlInputElement = html(picker, "input.username").dyn_into().unwrap();
        input.set_value(user);
        input
            .dispatch_event(&web_sys::Event::new("input").unwrap())
            .unwrap();
        html(picker, "button.search").click();
        wait_until("the game list", || {
            picker
                .query_selector("ul.games button.game")
                .unwrap()
                .is_some()
        })
        .await;
    }
    let games = picker.query_selector_all("ul.games button.game").unwrap();
    games
        .get(index)
        .unwrap()
        .dyn_into::<HtmlElement>()
        .unwrap()
        .click();
    // Leptos redraws on the next tick: until then the previous game is still on screen.
    sleep(100).await;
    wait_until("the opened game", || {
        picker
            .query_selector(".opened-game button.analyse")
            .unwrap()
            .is_some()
    })
    .await;
}

fn analyse_button(picker: &HtmlElement) -> HtmlButtonElement {
    html(picker, ".opened-game button.analyse")
        .dyn_into()
        .unwrap()
}

#[wasm_bindgen_test]
async fn analisar_is_disabled_while_and_after_the_game_is_analysed() {
    // The test runner wraps `Worker` in a blob, which breaks Stockfish's own `.wasm` lookup.
    js_sys::eval("globalThis.Worker = Worker.prototype.constructor").unwrap();
    let picker = mount_picker();
    open_game(&picker, "lucasduarteee", 0).await;
    assert!(!analyse_button(&picker).disabled(), "enabled before");
    analyse_button(&picker).click();
    sleep(0).await;
    assert!(analyse_button(&picker).disabled(), "disabled while it runs");
    wait_until("the analysis", || {
        picker.query_selector("svg.eval-chart").unwrap().is_some()
    })
    .await;
    assert!(analyse_button(&picker).disabled(), "disabled once analysed");
}

#[wasm_bindgen_test]
async fn opening_another_game_enables_analisar_again() {
    js_sys::eval("globalThis.Worker = Worker.prototype.constructor").unwrap();
    let picker = mount_picker();
    open_game(&picker, "lucasduarteee", 0).await;
    analyse_button(&picker).click();
    wait_until("the analysis", || {
        picker.query_selector("svg.eval-chart").unwrap().is_some()
    })
    .await;
    open_game(&picker, "lucasduarteee", 1).await;
    assert!(
        !analyse_button(&picker).disabled(),
        "a new game can be analysed"
    );
}
