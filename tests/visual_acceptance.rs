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

async fn wait_for(container: &HtmlElement, selector: &str) -> Element {
    for _ in 0..400 {
        if let Some(element) = container.query_selector(selector).unwrap() {
            return element;
        }
        sleep(50).await;
    }
    panic!("{selector} never appeared");
}

fn text(row: &Element, selector: &str) -> String {
    row.query_selector(selector)
        .unwrap()
        .unwrap_or_else(|| panic!("{selector} missing"))
        .text_content()
        .unwrap_or_default()
}

async fn search_scholarsmate() -> (HtmlElement, Element) {
    let picker = mount_picker();
    let input: HtmlInputElement = picker
        .query_selector("input.username")
        .unwrap()
        .unwrap()
        .dyn_into()
        .unwrap();
    input.set_value("scholarsmate");
    input
        .dispatch_event(&web_sys::Event::new("input").unwrap())
        .unwrap();
    picker
        .query_selector("button.search")
        .unwrap()
        .unwrap()
        .dyn_into::<HtmlElement>()
        .unwrap()
        .click();
    let row = wait_for(&picker, "ul.games button.game").await;
    (picker, row)
}

#[wasm_bindgen_test]
async fn a_game_row_shows_opponent_result_date_and_the_users_outcome() {
    let (_picker, row) = search_scholarsmate().await;

    // scholarsmate played White and won against "b".
    assert!(text(&row, ".opponent").contains('b'));
    assert!(!text(&row, ".opponent").contains("scholarsmate"));
    assert_eq!(text(&row, ".result"), "1-0");
    assert!(!text(&row, ".date").is_empty());
    assert_eq!(row.get_attribute("data-outcome").as_deref(), Some("win"));
}

#[wasm_bindgen_test]
async fn the_board_has_coordinates_and_colored_filled_pieces() {
    let (picker, row) = search_scholarsmate().await;
    row.dyn_into::<HtmlElement>().unwrap().click();
    wait_for(&picker, "svg.board").await;

    let coords = picker.query_selector_all("svg.board text.coord").unwrap();
    let labels: Vec<String> = (0..coords.length())
        .map(|i| coords.get(i).unwrap().text_content().unwrap_or_default())
        .collect();
    for label in ["a", "h", "1", "8"] {
        assert!(labels.iter().any(|l| l == label), "{label} in {labels:?}");
    }
    assert_eq!(labels.len(), 16);

    let count = |selector| picker.query_selector_all(selector).unwrap().length();
    assert_eq!(count("svg.board text.piece.white"), 16);
    assert_eq!(count("svg.board text.piece.black"), 16);
    // Both colors use the filled glyph; CSS paints White.
    let king = picker
        .query_selector("svg.board text.piece.white")
        .unwrap()
        .unwrap()
        .text_content()
        .unwrap_or_default();
    assert!(
        "♚♛♜♝♞♟".contains(king.trim_end_matches('\u{FE0E}')),
        "{king:?}"
    );
}
