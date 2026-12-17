#![cfg(target_arch = "wasm32")]
//! Acceptance for #34: after "Analisar", a chart of White's eval per main-line ply that
//! follows the board and moves it.

use std::collections::HashMap;

use chess_review::analysis::{MoveClass, Score};
use chess_review::game_picker::GamePicker;
use chess_review::move_tree::{MoveTree, NodeId};
use chess_review::review::GameReview;
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use wasm_bindgen_test::*;
use web_sys::{Element, HtmlElement, HtmlInputElement};

wasm_bindgen_test_configure!(run_in_browser);

const GAME: &str = include_str!("fixtures/chesscom-game.pgn");

async fn sleep(ms: i32) {
    let promise = js_sys::Promise::new(&mut |resolve, _| {
        web_sys::window()
            .unwrap()
            .set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, ms)
            .unwrap();
    });
    JsFuture::from(promise).await.unwrap();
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

fn container() -> HtmlElement {
    let container: HtmlElement = document()
        .create_element("div")
        .unwrap()
        .dyn_into()
        .unwrap();
    document().body().unwrap().append_child(&container).unwrap();
    container
}

/// Tests share one page, so each mounts its own review in its own container.
async fn mount(
    scores: HashMap<NodeId, Score>,
    classes: HashMap<NodeId, MoveClass>,
) -> (HtmlElement, MoveTree) {
    load_app_css().await;
    let tree = chess_review::pgn::import(GAME).unwrap();
    let container = container();
    let mounted = tree.clone();
    leptos::mount::mount_to(container.clone(), move || {
        view! {
            <GameReview
                tree=mounted
                classes=Signal::derive(move || classes.clone())
                scores=Signal::derive(move || scores.clone())
            />
        }
    })
    .forget();
    sleep(100).await;
    (container, tree)
}

/// Root and main line: 0, +3, -3, +1, then White's and Black's mates, then level.
fn scores(tree: &MoveTree, with_mates: bool) -> HashMap<NodeId, Score> {
    let main = tree.mainline();
    let mut scores = HashMap::from([
        (tree.root(), Score::Cp(0)),
        (main[0], Score::Cp(300)),
        (main[1], Score::Cp(-300)),
        (main[2], Score::Cp(100)),
    ]);
    let mates = [
        Score::MateGiven,
        Score::Mate(3),
        Score::Mate(0),
        Score::Mate(-2),
    ];
    for (index, mate) in mates.into_iter().enumerate() {
        scores.insert(
            main[3 + index],
            if with_mates { mate } else { Score::Cp(0) },
        );
    }
    for &node in &main[7..] {
        scores.insert(node, Score::Cp(0));
    }
    scores
}

fn classes(tree: &MoveTree) -> HashMap<NodeId, MoveClass> {
    let main = tree.mainline();
    HashMap::from([
        (main[0], MoveClass::Best),
        (main[1], MoveClass::Blunder),
        (main[2], MoveClass::Mistake),
    ])
}

fn press(key: &str) {
    let init = web_sys::KeyboardEventInit::new();
    init.set_key(key);
    init.set_cancelable(true);
    let event =
        web_sys::KeyboardEvent::new_with_keyboard_event_init_dict("keydown", &init).unwrap();
    window().dispatch_event(&event).unwrap();
}

/// Leptos delegates `click`, so the event must bubble.
fn click(element: &Element) {
    let init = web_sys::EventInit::new();
    init.set_bubbles(true);
    let event = web_sys::Event::new_with_event_init_dict("click", &init).unwrap();
    element.dispatch_event(&event).unwrap();
}

fn find(container: &HtmlElement, selector: &str) -> Element {
    container
        .query_selector(selector)
        .unwrap()
        .unwrap_or_else(|| panic!("{selector}"))
}

fn points(container: &HtmlElement) -> Vec<Element> {
    let found = container
        .query_selector_all("svg.eval-chart circle.ply")
        .unwrap();
    (0..found.length())
        .filter_map(|index| found.get(index))
        .filter_map(|node| node.dyn_into().ok())
        .collect()
}

fn point(container: &HtmlElement, ply: usize) -> Element {
    find(
        container,
        &format!("svg.eval-chart circle.ply[data-ply=\"{ply}\"]"),
    )
}

fn cy(container: &HtmlElement, ply: usize) -> f64 {
    point(container, ply)
        .get_attribute("cy")
        .unwrap()
        .parse()
        .unwrap()
}

/// The ply of the point marked as shown.
fn marked(container: &HtmlElement) -> Option<usize> {
    container
        .query_selector("svg.eval-chart circle.ply[aria-current=\"true\"]")
        .unwrap()
        .and_then(|point| point.get_attribute("data-ply"))
        .and_then(|ply| ply.parse().ok())
}

fn fen(container: &HtmlElement) -> String {
    find(container, "svg.board")
        .get_attribute("data-fen")
        .unwrap()
}

async fn step(key: &str) {
    press(key);
    sleep(30).await;
}

#[wasm_bindgen_test]
async fn no_chart_before_the_game_is_analysed() {
    let (container, _) = mount(HashMap::new(), HashMap::new()).await;
    assert!(
        container
            .query_selector("svg.eval-chart")
            .unwrap()
            .is_none()
    );
}

#[wasm_bindgen_test]
async fn one_point_per_position_with_zero_in_the_middle() {
    let (container, tree) = mount(scores(&tree_of_game(), true), HashMap::new()).await;
    let plies = tree.mainline().len() + 1;
    assert_eq!(points(&container).len(), plies);
    assert!(
        (cy(&container, 0) - 50.0).abs() < 1e-6,
        "level is the middle"
    );
    assert!(cy(&container, 1) < 50.0, "+3 is above the middle");
    let line = find(&container, "svg.eval-chart polyline.eval-line")
        .get_attribute("points")
        .unwrap();
    assert_eq!(line.split_whitespace().count(), plies);
}

#[wasm_bindgen_test]
async fn the_shown_ply_is_marked_and_follows_the_board() {
    let (container, tree) = mount(scores(&tree_of_game(), true), HashMap::new()).await;
    assert_eq!(marked(&container), Some(0));
    step("ArrowRight").await;
    step("ArrowRight").await;
    assert_eq!(marked(&container), Some(2));
    step("ArrowLeft").await;
    assert_eq!(marked(&container), Some(1));
    click(&find(&container, ".nav button.next"));
    sleep(30).await;
    assert_eq!(marked(&container), Some(2));
    click(&find(&container, ".nav button.prev"));
    sleep(30).await;
    assert_eq!(marked(&container), Some(1));
    let rows = container
        .query_selector_all("ol.move-list button.ply")
        .unwrap();
    click(&rows.get(4).unwrap().dyn_into().unwrap());
    sleep(30).await;
    assert_eq!(marked(&container), Some(5));
    assert_eq!(fen(&container), tree.fen(tree.mainline()[4]));
}

#[wasm_bindgen_test]
async fn clicking_a_point_shows_that_ply() {
    let (container, tree) = mount(scores(&tree_of_game(), true), HashMap::new()).await;
    click(&point(&container, 6));
    sleep(30).await;
    assert_eq!(fen(&container), tree.fen(tree.mainline()[5]));
    assert_eq!(marked(&container), Some(6));
    click(&point(&container, 0));
    sleep(30).await;
    assert_eq!(fen(&container), tree.fen(tree.root()));
}

#[wasm_bindgen_test]
async fn errors_take_their_class_color() {
    let game = tree_of_game();
    let (container, _) = mount(scores(&game, true), classes(&game)).await;
    assert!(point(&container, 2).class_list().contains("blunder"));
    assert!(point(&container, 3).class_list().contains("mistake"));
    let fill = |ply| {
        window()
            .get_computed_style(&point(&container, ply))
            .unwrap()
            .unwrap()
            .get_property_value("fill")
            .unwrap()
    };
    // Ply 8 has no class.
    assert_ne!(fill(2), fill(8), "a blunder is colored");
    assert_ne!(fill(3), fill(8), "a mistake is colored");
    assert_ne!(fill(2), fill(3), "each error has its own color");
}

#[wasm_bindgen_test]
async fn mates_sit_on_the_edges_without_stretching_the_scale() {
    let (container, _) = mount(scores(&tree_of_game(), true), HashMap::new()).await;
    assert!(cy(&container, 4).abs() < 1e-6, "1-0 at the top");
    assert!(cy(&container, 5).abs() < 1e-6, "White mates at the top");
    assert!(
        (cy(&container, 6) - 100.0).abs() < 1e-6,
        "0-1 at the bottom"
    );
    assert!(
        (cy(&container, 7) - 100.0).abs() < 1e-6,
        "Black mates at the bottom"
    );
    assert!(
        (cy(&container, 1) + cy(&container, 2) - 100.0).abs() < 1e-6,
        "+3 and -3 mirror around the middle"
    );
    let with_mates = cy(&container, 3);
    let (level, _) = mount(scores(&tree_of_game(), false), HashMap::new()).await;
    assert!(
        (cy(&level, 3) - with_mates).abs() < 1e-6,
        "+1 sits at the same height with or without a mate in the game"
    );
}

#[wasm_bindgen_test]
async fn analysing_a_game_draws_its_chart() {
    // The test runner wraps `Worker` in a blob, which breaks Stockfish's own `.wasm` lookup.
    js_sys::eval("globalThis.Worker = Worker.prototype.constructor").unwrap();
    let picker = container();
    leptos::mount::mount_to(picker.clone(), || {
        view! { <GamePicker api_base="tests/fixtures/chesscom" /> }
    })
    .forget();
    let input: HtmlInputElement = find(&picker, "input.username").dyn_into().unwrap();
    input.set_value("scholarsmate");
    input
        .dispatch_event(&web_sys::Event::new("input").unwrap())
        .unwrap();
    // A real click: the search button submits its form, which a synthetic event does not.
    find(&picker, "button.search")
        .dyn_into::<HtmlElement>()
        .unwrap()
        .click();
    let mut game = None;
    for _ in 0..400 {
        game = picker.query_selector("ul.games button.game").unwrap();
        if game.is_some() {
            break;
        }
        sleep(50).await;
    }
    game.expect("the scholar's mate game")
        .dyn_into::<HtmlElement>()
        .unwrap()
        .click();
    sleep(100).await;
    find(&picker, ".opened-game button.analyse")
        .dyn_into::<HtmlElement>()
        .unwrap()
        .click();
    // 1. e4 e5 2. Bc4 Nc6 3. Qh5 Nf6?? 4. Qxf7#: root and seven plies.
    for _ in 0..1200 {
        if points(&picker).len() == 8 {
            break;
        }
        sleep(50).await;
    }
    assert_eq!(points(&picker).len(), 8, "one point per position");
    assert!(point(&picker, 6).class_list().contains("blunder"), "Nf6??");
    assert!(cy(&picker, 7).abs() < 1e-6, "mate at the top edge");
}

fn tree_of_game() -> MoveTree {
    chess_review::pgn::import(GAME).unwrap()
}
