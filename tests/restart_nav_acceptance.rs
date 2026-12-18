#![cfg(target_arch = "wasm32")]
//! Acceptance for #42: "Reiniciar partida" always sits next to ‹ ›, and the opened game lists
//! its moves only once (the side list), without the old `.moves` paragraph.

use std::collections::HashMap;

use chess_review::game_picker::GamePicker;
use chess_review::review::GameReview;
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use wasm_bindgen_test::*;
use web_sys::{Element, HtmlElement, HtmlInputElement};

wasm_bindgen_test_configure!(run_in_browser);

const SCHOLARS_MATE: &str = "1. e4 e5 2. Qh5 Nc6 3. Bc4 Nf6 4. Qxf7#";
const START: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

async fn sleep(ms: i32) {
    let promise = js_sys::Promise::new(&mut |resolve, _| {
        web_sys::window()
            .unwrap()
            .set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, ms)
            .unwrap();
    });
    JsFuture::from(promise).await.unwrap();
}

fn container() -> HtmlElement {
    let container: HtmlElement = document()
        .create_element("div")
        .unwrap()
        .dyn_into()
        .unwrap();
    document().body().unwrap().append_child(&container).unwrap();
    container
}

async fn mount_review() -> HtmlElement {
    let tree = chess_review::pgn::import(SCHOLARS_MATE).unwrap();
    let container = container();
    leptos::mount::mount_to(container.clone(), move || {
        view! { <GameReview tree=tree classes=Signal::derive(HashMap::new) /> }
    })
    .forget();
    sleep(100).await;
    container
}

fn find(container: &HtmlElement, selector: &str) -> Option<Element> {
    container.query_selector(selector).unwrap()
}

/// Leptos delegates `click`, so the event must bubble.
fn click(element: &Element) {
    let init = web_sys::EventInit::new();
    init.set_bubbles(true);
    let event = web_sys::Event::new_with_event_init_dict("click", &init).unwrap();
    element.dispatch_event(&event).unwrap();
}

async fn click_selector(container: &HtmlElement, selector: &str) {
    click(&find(container, selector).unwrap_or_else(|| panic!("{selector}")));
    sleep(30).await;
}

fn fen(container: &HtmlElement) -> String {
    find(container, "svg.board")
        .unwrap()
        .get_attribute("data-fen")
        .unwrap()
}

#[wasm_bindgen_test]
async fn restart_sits_next_to_the_arrows_without_a_fork() {
    let container = mount_review().await;
    let restart = find(&container, ".nav button.restart").expect("restart in the nav");
    assert_eq!(restart.text_content().as_deref(), Some("Reiniciar partida"));
    for _ in 0..3 {
        click_selector(&container, ".nav button.next").await;
    }
    assert_ne!(fen(&container), START);
    click_selector(&container, ".nav button.restart").await;
    assert_eq!(fen(&container), START);
}

#[wasm_bindgen_test]
async fn restart_from_the_nav_drops_the_fork() {
    let container = mount_review().await;
    // 1. d4 instead of the game's 1. e4 opens a fork at the start.
    click_selector(&container, "rect[data-square=\"d2\"]").await;
    click_selector(&container, "rect[data-square=\"d4\"]").await;
    assert!(
        find(&container, "section.fork").is_some(),
        "the fork opened"
    );
    click_selector(&container, ".nav button.restart").await;
    assert_eq!(fen(&container), START);
    assert!(
        find(&container, "section.fork").is_none(),
        "the fork is gone"
    );
    assert_eq!(
        container
            .query_selector_all("button.restart")
            .unwrap()
            .length(),
        1,
        "one restart button"
    );
}

#[wasm_bindgen_test]
async fn the_opened_game_lists_its_moves_once() {
    let container = container();
    leptos::mount::mount_to(container.clone(), || {
        view! { <GamePicker api_base="tests/fixtures/chesscom" /> }
    })
    .forget();
    let input: HtmlInputElement = find(&container, "input.username")
        .unwrap()
        .dyn_into()
        .unwrap();
    input.set_value("scholarsmate");
    input
        .dispatch_event(&web_sys::Event::new("input").unwrap())
        .unwrap();
    let search: HtmlElement = find(&container, "button.search")
        .unwrap()
        .dyn_into()
        .unwrap();
    search.click();
    let mut game = None;
    for _ in 0..200 {
        game = find(&container, "ul.games button.game");
        if game.is_some() {
            break;
        }
        sleep(20).await;
    }
    game.expect("the game row")
        .dyn_into::<HtmlElement>()
        .unwrap()
        .click();
    for _ in 0..200 {
        if find(&container, ".opened-game ol.move-list button.ply").is_some() {
            break;
        }
        sleep(20).await;
    }
    assert_eq!(
        container
            .query_selector_all(".opened-game ol.move-list button.ply")
            .unwrap()
            .length(),
        7
    );
    assert!(find(&container, ".opened-game .moves").is_none());
}
