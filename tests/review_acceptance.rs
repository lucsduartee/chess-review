#![cfg(target_arch = "wasm32")]
//! Criteria 5 and 7: navigating with ← and → moves the board and the eval bar along the
//! game, and an alternative move mid-game becomes an evaluated variation while the main
//! line stays intact.

use chess_review::game_picker::GamePicker;
use chess_review::pgn;
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use wasm_bindgen_test::*;
use web_sys::{Element, HtmlElement, HtmlInputElement};

wasm_bindgen_test_configure!(run_in_browser);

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

/// FEN after each ply of `moves` (index 0 = start), from the PGN importer.
fn fens(moves: &str) -> Vec<String> {
    let tree = pgn::import(moves).unwrap();
    std::iter::once(tree.root())
        .chain(tree.mainline())
        .map(|node| tree.fen(node))
        .collect()
}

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

fn find(container: &HtmlElement, selector: &str) -> Element {
    container
        .query_selector(selector)
        .unwrap()
        .unwrap_or_else(|| panic!("no {selector}"))
}

async fn wait_for(container: &HtmlElement, selector: &str, attribute: &str, wanted: &str) {
    let mut last = None;
    for _ in 0..400 {
        if let Some(element) = container.query_selector(selector).unwrap() {
            last = element.get_attribute(attribute);
            if last.as_deref() == Some(wanted) {
                return;
            }
        }
        sleep(50).await;
    }
    panic!("{selector}[{attribute}] never became {wanted:?}; last {last:?}");
}

fn text(container: &HtmlElement, selector: &str) -> String {
    find(container, selector).text_content().unwrap_or_default()
}

fn press(key: &str) {
    let init = web_sys::KeyboardEventInit::new();
    init.set_key(key);
    init.set_bubbles(true);
    let event =
        web_sys::KeyboardEvent::new_with_keyboard_event_init_dict("keydown", &init).unwrap();
    window().dispatch_event(&event).unwrap();
}

fn click(container: &HtmlElement, selector: &str) {
    let init = web_sys::EventInit::new();
    init.set_bubbles(true);
    let event = web_sys::Event::new_with_event_init_dict("click", &init).unwrap();
    find(container, selector).dispatch_event(&event).unwrap();
}

async fn open_scholars_mate() -> HtmlElement {
    // The test runner wraps `Worker` in a blob, which breaks Stockfish's own `.wasm` lookup.
    js_sys::eval("globalThis.Worker = Worker.prototype.constructor").unwrap();
    let picker = mount_picker();
    let input: HtmlInputElement = find(&picker, "input.username").dyn_into().unwrap();
    input.set_value("scholarsmate");
    input
        .dispatch_event(&web_sys::Event::new("input").unwrap())
        .unwrap();
    find(&picker, "button.search")
        .dyn_into::<HtmlElement>()
        .unwrap()
        .click();
    for _ in 0..400 {
        if let Some(button) = picker.query_selector("ul.games button.game").unwrap() {
            button.dyn_into::<HtmlElement>().unwrap().click();
            break;
        }
        sleep(50).await;
    }
    wait_for(&picker, "svg.board", "data-fen", &fens(SCHOLARS_MATE)[0]).await;
    picker
}

#[wasm_bindgen_test]
async fn arrows_walk_the_game_and_the_eval_bar_follows() {
    let fens = fens(SCHOLARS_MATE);
    let picker = open_scholars_mate().await;

    // Pressed without waiting: the eval shown must be the one of the last position.
    for _ in 0..6 {
        press("ArrowRight");
    }
    wait_for(&picker, "svg.board", "data-fen", &fens[6]).await;
    wait_for(&picker, ".eval", "data-fen", &fens[6]).await;
    assert_eq!(text(&picker, ".eval-score"), "#1");
    wait_for(&picker, ".eval-bar", "aria-valuenow", "100").await;
    find(&picker, ".arrow[data-uci=h5f7]");

    press("ArrowRight");
    wait_for(&picker, ".eval", "data-fen", &fens[7]).await;
    assert_eq!(text(&picker, ".eval-score"), "1-0");
    wait_for(&picker, ".eval-bar", "aria-valuenow", "100").await;

    for _ in 0..7 {
        press("ArrowLeft");
    }
    wait_for(&picker, "svg.board", "data-fen", &fens[0]).await;
    wait_for(&picker, ".eval", "data-fen", &fens[0]).await;
    let share: u32 = find(&picker, ".eval-bar")
        .get_attribute("aria-valuenow")
        .unwrap()
        .parse()
        .unwrap();
    assert!((40..=60).contains(&share), "start position bar at {share}");
}

#[wasm_bindgen_test]
async fn an_alternative_move_becomes_an_evaluated_variation() {
    let main = fens(SCHOLARS_MATE);
    let variation = fens("1. e4 e5 2. Nf3");
    let picker = open_scholars_mate().await;
    press("ArrowRight");
    press("ArrowRight");
    wait_for(&picker, "svg.board", "data-fen", &main[2]).await;

    click(&picker, "[data-square=g1]");
    click(&picker, "[data-square=f3]");

    wait_for(&picker, "svg.board", "data-fen", &variation[3]).await;
    wait_for(&picker, ".eval", "data-fen", &variation[3]).await;
    assert!(text(&picker, ".variation").contains("2. Nf3"));
    let score = text(&picker, ".eval-score");
    assert!(
        !score.is_empty() && score != "…",
        "variation eval {score:?}"
    );
    // The game's list still holds only the game's moves.
    let rows = picker
        .query_selector_all(".opened-game ol.move-list button.ply")
        .unwrap();
    let rows: Vec<String> = (0..rows.length())
        .map(|index| rows.get(index).unwrap().text_content().unwrap())
        .collect();
    assert_eq!(
        rows,
        [
            "1. e4", "1... e5", "2. Qh5", "2... Nc6", "3. Bc4", "3... Nf6", "4. Qxf7#"
        ]
    );
}
