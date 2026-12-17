#![cfg(target_arch = "wasm32")]
//! The eval chart on a phone-sized screen and its line.

use std::collections::HashMap;

use chess_review::analysis::{MoveClass, Score};
use chess_review::move_tree::{MoveTree, NodeId};
use chess_review::review::GameReview;
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use wasm_bindgen_test::*;
use web_sys::{Element, HtmlElement};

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

fn point(container: &HtmlElement, ply: usize) -> Element {
    find(
        container,
        &format!("svg.eval-chart circle.ply[data-ply=\"{ply}\"]"),
    )
}

fn fen(container: &HtmlElement) -> String {
    find(container, "svg.board")
        .get_attribute("data-fen")
        .unwrap()
}

#[wasm_bindgen_test]
async fn on_a_phone_a_tap_beside_a_point_still_reaches_its_ply() {
    let game = tree_of_game();
    let (container, tree) = mount(scores(&game, false), HashMap::new()).await;
    container.style().set_property("width", "306px").unwrap();
    find(&container, "svg.eval-chart").scroll_into_view();
    sleep(50).await;
    let chart = find(&container, "svg.eval-chart").get_bounding_client_rect();
    let ply = 20;
    let dot = point(&container, ply).get_bounding_client_rect();
    let x = dot.left() + dot.width() / 2.0;
    // A finger lands on the ply's column, well away from its dot.
    let y = if dot.top() - chart.top() > chart.height() / 2.0 {
        chart.top() + 4.0
    } else {
        chart.bottom() - 4.0
    };
    let target = document()
        .element_from_point(x as f32, y as f32)
        .expect("something under the finger");
    click(&target);
    sleep(30).await;
    assert_eq!(fen(&container), tree.fen(tree.mainline()[ply - 1]));
}

#[wasm_bindgen_test]
async fn the_line_runs_through_the_points() {
    let (container, tree) = mount(scores(&tree_of_game(), true), HashMap::new()).await;
    let line = find(&container, "svg.eval-chart polyline.eval-line")
        .get_attribute("points")
        .unwrap();
    let pairs: Vec<(f64, f64)> = line
        .split_whitespace()
        .map(|pair| {
            let (x, y) = pair.split_once(',').unwrap();
            (x.parse().unwrap(), y.parse().unwrap())
        })
        .collect();
    assert_eq!(pairs.len(), tree.mainline().len() + 1);
    for (ply, (x, y)) in pairs.into_iter().enumerate() {
        let dot = point(&container, ply);
        let at = |name: &str| -> f64 { dot.get_attribute(name).unwrap().parse().unwrap() };
        assert!(
            (at("cx") - x).abs() < 0.01 && (at("cy") - y).abs() < 0.01,
            "ply {ply}"
        );
    }
}

fn tree_of_game() -> MoveTree {
    chess_review::pgn::import(GAME).unwrap()
}
