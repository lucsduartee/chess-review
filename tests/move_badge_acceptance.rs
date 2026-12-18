#![cfg(target_arch = "wasm32")]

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
        .unwrap_or_else(|| panic!("{selector} missing"))
        .dyn_into()
        .unwrap()
}

fn element(container: &HtmlElement, selector: &str) -> Element {
    container
        .query_selector(selector)
        .unwrap()
        .unwrap_or_else(|| panic!("{selector} missing"))
}

async fn wait_for_text(container: &HtmlElement, selector: &str, wanted: &str) {
    for _ in 0..1200 {
        if let Some(found) = container.query_selector(selector).unwrap()
            && found.text_content().unwrap_or_default().contains(wanted)
        {
            return;
        }
        sleep(50).await;
    }
    panic!("{selector} never contained {wanted:?}");
}

fn press_right() {
    let init = web_sys::KeyboardEventInit::new();
    init.set_key("ArrowRight");
    init.set_cancelable(true);
    let event =
        web_sys::KeyboardEvent::new_with_keyboard_event_init_dict("keydown", &init).unwrap();
    window().dispatch_event(&event).unwrap();
}

#[wasm_bindgen_test]
async fn an_analysed_move_shows_its_class_on_the_board_and_slides_in() {
    // The test runner wraps `Worker` in a blob, which breaks Stockfish's own `.wasm` lookup.
    js_sys::eval("globalThis.Worker = Worker.prototype.constructor").unwrap();
    let picker = mount_picker();
    let input: HtmlInputElement = html(&picker, "input.username").dyn_into().unwrap();
    input.set_value("scholarsmate");
    input
        .dispatch_event(&web_sys::Event::new("input").unwrap())
        .unwrap();
    html(&picker, "button.search").click();
    wait_for_text(&picker, "ul.games", "1-0").await;
    html(&picker, "ul.games button.game").click();
    wait_for_text(&picker, ".opened-game ol.move-list", "Nf6").await;

    // No badge before the analysis.
    press_right();
    assert!(picker.query_selector("svg.board .badge").unwrap().is_none());
    html(&picker, ".opened-game button.analyse").click();
    wait_for_text(&picker, ".opened-game ol.move-list", "Nf6??").await;

    // 1. e4 e5 2. Qh5 Nc6 3. Bc4 Nf6: five more plies reach Nf6.
    for _ in 0..5 {
        press_right();
    }
    sleep(50).await;

    let badge = element(&picker, "svg.board .badge.blunder");
    assert_eq!(badge.text_content().as_deref(), Some("??"));
    assert_eq!(badge.get_attribute("data-square").as_deref(), Some("f6"));
    for square in ["g8", "f6"] {
        let rect = element(&picker, &format!("rect[data-square=\"{square}\"]"));
        let class = rect.get_attribute("class").unwrap_or_default();
        assert!(class.contains("last-move"), "{square}: {class}");
    }
    let moving = element(&picker, "svg.board text.piece.moving");
    // f6 is column 5, row 2 seen from White.
    assert_eq!(moving.get_attribute("x").as_deref(), Some("5.5"));
    assert_eq!(moving.get_attribute("y").as_deref(), Some("2.78"));
}
