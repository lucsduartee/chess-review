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

fn find(container: &HtmlElement, selector: &str) -> HtmlElement {
    container
        .query_selector(selector)
        .unwrap()
        .unwrap()
        .dyn_into()
        .unwrap()
}

fn search(container: &HtmlElement, user: &str) {
    let input: HtmlInputElement = find(container, "input.username").dyn_into().unwrap();
    input.set_value(user);
    input
        .dispatch_event(&web_sys::Event::new("input").unwrap())
        .unwrap();
    find(container, "button.search").click();
}

async fn wait_for_text(container: &HtmlElement, selector: &str, wanted: &str) -> String {
    let mut text = String::new();
    for _ in 0..400 {
        if let Some(element) = container.query_selector(selector).unwrap() {
            text = element.text_content().unwrap_or_default();
            if text.contains(wanted) {
                return text;
            }
        }
        sleep(50).await;
    }
    panic!("{selector} never contained {wanted:?}; last text {text:?}");
}

#[wasm_bindgen_test]
async fn an_unknown_user_shows_a_message() {
    let picker = mount_picker();

    search(&picker, "nosuchuser");

    wait_for_text(&picker, "p.status", "Usuário não encontrado no Chess.com").await;
}

#[wasm_bindgen_test]
async fn analysing_an_opened_game_marks_the_blunder() {
    // The test runner wraps `Worker` in a blob, which breaks Stockfish's own `.wasm` lookup.
    js_sys::eval("globalThis.Worker = Worker.prototype.constructor").unwrap();
    let picker = mount_picker();
    search(&picker, "scholarsmate");
    wait_for_text(&picker, "ul.games", "1-0").await;
    find(&picker, "ul.games button.game").click();
    wait_for_text(&picker, ".opened-game ol.move-list", "Nf6").await;

    find(&picker, ".opened-game button.analyse").click();

    wait_for_text(&picker, ".opened-game ol.move-list", "Nf6??").await;

    let rows = picker
        .query_selector_all(".opened-game ol.move-list button.ply")
        .unwrap();
    let row = |index: u32| rows.get(index).unwrap().text_content().unwrap();
    for (index, numbered) in [(0, "1. e4"), (2, "2. Qh5"), (4, "3. Bc4"), (6, "4. Qxf7#")] {
        assert!(
            row(index).starts_with(numbered),
            "{numbered} in {}",
            row(index)
        );
    }
    let blunder = find(&picker, ".opened-game ol.move-list .symbol.blunder");
    assert_eq!(blunder.text_content().as_deref(), Some("??"));
    let blunder_row = find(
        &picker,
        ".opened-game ol.move-list button.ply[title=\"Erro grave\"]",
    );
    assert_eq!(blunder_row.text_content().as_deref(), Some("3... Nf6??"));
    assert_eq!(
        picker
            .query_selector_all(".opened-game ol.move-list .symbol")
            .unwrap()
            .length(),
        7
    );
}

#[wasm_bindgen_test]
async fn arrow_keys_with_a_modifier_stay_with_the_browser() {
    const START: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
    let picker = mount_picker();
    search(&picker, "scholarsmate");
    wait_for_text(&picker, "ul.games", "1-0").await;
    find(&picker, "ul.games button.game").click();
    wait_for_text(&picker, ".opened-game ol.move-list", "Nf6").await;
    let board_fen = || {
        picker
            .query_selector("svg.board")
            .unwrap()
            .and_then(|board| board.get_attribute("data-fen"))
    };
    assert_eq!(board_fen().as_deref(), Some(START));

    // ⌘← is Back in Chrome on macOS: the review must not take it.
    let init = web_sys::KeyboardEventInit::new();
    init.set_key("ArrowRight");
    init.set_meta_key(true);
    init.set_cancelable(true);
    let event =
        web_sys::KeyboardEvent::new_with_keyboard_event_init_dict("keydown", &init).unwrap();
    window().dispatch_event(&event).unwrap();
    sleep(200).await;

    assert_eq!(board_fen().as_deref(), Some(START));
    assert!(!event.default_prevented());
}

#[wasm_bindgen_test]
async fn rows_keep_the_users_side_when_the_name_has_spaces() {
    let picker = mount_picker();
    search(&picker, " ScholarsMate ");
    wait_for_text(&picker, "ul.games", "1-0").await;

    let row = find(&picker, "ul.games button.game");
    assert_eq!(row.get_attribute("data-outcome").as_deref(), Some("win"));
}

#[wasm_bindgen_test]
async fn the_eval_bar_tells_its_score_to_screen_readers() {
    let picker = mount_picker();
    search(&picker, "scholarsmate");
    wait_for_text(&picker, "ul.games", "1-0").await;
    find(&picker, "ul.games button.game").click();
    wait_for_text(&picker, ".opened-game ol.move-list", "Nf6").await;

    // A meter hides its children from assistive technology, so the score goes in aria-valuetext.
    let bar = find(&picker, ".eval-bar");
    let score = find(&picker, ".eval-score").text_content();
    assert_eq!(bar.get_attribute("aria-valuetext"), score);
    assert_eq!(
        bar.get_attribute("aria-label").as_deref(),
        Some("Avaliação")
    );
}

#[wasm_bindgen_test]
async fn coordinates_sit_on_rank_1_and_file_a_and_pieces_ask_for_text_glyphs() {
    let picker = mount_picker();
    search(&picker, "scholarsmate");
    wait_for_text(&picker, "ul.games", "1-0").await;
    find(&picker, "ul.games button.game").click();
    wait_for_text(&picker, ".opened-game ol.move-list", "Nf6").await;

    let coord = |label: &str| {
        let all = picker.query_selector_all("svg.board text.coord").unwrap();
        (0..all.length())
            .map(|i| all.get(i).unwrap().dyn_into::<web_sys::Element>().unwrap())
            .find(|e| e.text_content().as_deref() == Some(label))
            .unwrap()
    };
    let at = |e: &web_sys::Element, name| e.get_attribute(name).unwrap().parse::<f32>().unwrap();
    assert!(at(&coord("h"), "y") > 7.0 && at(&coord("h"), "x") > 7.0);
    assert!(at(&coord("8"), "x") < 1.0 && at(&coord("8"), "y") < 1.0);

    let piece = picker
        .query_selector("svg.board text.piece")
        .unwrap()
        .unwrap()
        .text_content()
        .unwrap();
    assert_eq!(piece.chars().count(), 2, "{piece:?}");
    assert!(piece.ends_with('\u{FE0E}'), "{piece:?}");
}

#[wasm_bindgen_test]
async fn a_game_without_the_user_shows_both_players_and_no_outcome() {
    let picker = mount_picker();
    search(&picker, "missingmonth");
    wait_for_text(&picker, "ul.games", "variantsonly").await;

    let row = find(&picker, "ul.games button.game");
    assert_eq!(
        find(&row, ".opponent").text_content().as_deref(),
        Some("variantsonly (1) vs b (1)")
    );
    assert_eq!(row.get_attribute("data-outcome"), None);
}

fn press(key: &str) {
    let init = web_sys::KeyboardEventInit::new();
    init.set_key(key);
    init.set_cancelable(true);
    let event =
        web_sys::KeyboardEvent::new_with_keyboard_event_init_dict("keydown", &init).unwrap();
    window().dispatch_event(&event).unwrap();
}

fn click_square(picker: &HtmlElement, square: &str) {
    let init = web_sys::EventInit::new();
    init.set_bubbles(true);
    let event = web_sys::Event::new_with_event_init_dict("click", &init).unwrap();
    picker
        .query_selector(&format!("rect[data-square=\"{square}\"]"))
        .unwrap()
        .unwrap()
        .dispatch_event(&event)
        .unwrap();
}

fn moving_style(picker: &HtmlElement) -> Option<String> {
    picker
        .query_selector("svg.board text.piece.moving")
        .unwrap()
        .and_then(|piece| piece.get_attribute("style"))
}

#[wasm_bindgen_test]
async fn the_moved_piece_slides_from_its_origin_both_ways() {
    let picker = mount_picker();
    search(&picker, "scholarsmate");
    wait_for_text(&picker, "ul.games", "1-0").await;
    find(&picker, "ul.games button.game").click();
    wait_for_text(&picker, ".opened-game ol.move-list", "Nf6").await;

    // 1. e4: the pawn lands on e4 and starts two squares lower, on e2.
    press("ArrowRight");
    sleep(50).await;
    assert_eq!(
        moving_style(&picker).as_deref(),
        Some("--dx: 0px; --dy: 2px")
    );
    // Back: the pawn lands on e2 and starts on e4.
    press("ArrowLeft");
    sleep(50).await;
    assert_eq!(
        moving_style(&picker).as_deref(),
        Some("--dx: 0px; --dy: -2px")
    );
}

/// The app's real stylesheet: the runner serves the crate root, so `index.html` is fetchable.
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

#[wasm_bindgen_test]
async fn an_illegal_click_does_not_replay_the_slide() {
    load_app_css().await;
    let picker = mount_picker();
    search(&picker, "scholarsmate");
    wait_for_text(&picker, "ul.games", "1-0").await;
    find(&picker, "ul.games button.game").click();
    wait_for_text(&picker, ".opened-game ol.move-list", "Nf6").await;
    // Counts the animations that start: the → slide must, the illegal click must not.
    let starts = std::rc::Rc::new(std::cell::Cell::new(0));
    let counter = std::rc::Rc::clone(&starts);
    let listener =
        wasm_bindgen::closure::Closure::<dyn FnMut()>::new(move || counter.set(counter.get() + 1));
    picker
        .add_event_listener_with_callback("animationstart", listener.as_ref().unchecked_ref())
        .unwrap();
    listener.forget();
    press("ArrowRight");
    sleep(300).await;
    assert!(
        starts.get() > 0,
        "the → slide animates, so a replay would show"
    );
    starts.set(0);

    // Black's king, then an empty square it cannot reach: e8e6 is illegal.
    click_square(&picker, "e8");
    click_square(&picker, "e6");
    sleep(300).await;

    assert_eq!(starts.get(), 0, "no animation replays");
}

#[wasm_bindgen_test]
async fn the_board_shows_only_the_best_move_arrow() {
    // The test runner wraps `Worker` in a blob, which breaks Stockfish's own `.wasm` lookup.
    js_sys::eval("globalThis.Worker = Worker.prototype.constructor").unwrap();
    let picker = mount_picker();
    search(&picker, "scholarsmate");
    wait_for_text(&picker, "ul.games", "1-0").await;
    find(&picker, "ul.games button.game").click();
    wait_for_text(&picker, ".opened-game ol.move-list", "Nf6").await;

    for _ in 0..400 {
        if picker.query_selector(".arrow.best").unwrap().is_some() {
            break;
        }
        sleep(50).await;
    }
    let arrows = picker.query_selector_all("svg.board .arrow").unwrap();
    assert_eq!(arrows.length(), 1);
}
