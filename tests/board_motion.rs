#![cfg(target_arch = "wasm32")]

use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;

use chess_review::review::GameReview;
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use wasm_bindgen_futures::JsFuture;
use wasm_bindgen_test::*;
use web_sys::HtmlElement;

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

/// Tests share one page, so each mounts its own board in its own container.
fn mount_board() -> HtmlElement {
    let tree = chess_review::pgn::import(GAME).unwrap();
    let container: HtmlElement = document()
        .create_element("div")
        .unwrap()
        .dyn_into()
        .unwrap();
    document().body().unwrap().append_child(&container).unwrap();
    leptos::mount::mount_to(container.clone(), move || {
        view! { <GameReview tree=tree classes=Signal::derive(HashMap::new) /> }
    })
    .forget();
    container
}

/// Counts the CSS animations that start inside `container`.
fn count_animation_starts(container: &HtmlElement) -> Rc<Cell<u32>> {
    let starts = Rc::new(Cell::new(0));
    let counter = Rc::clone(&starts);
    let listener = Closure::<dyn FnMut()>::new(move || counter.set(counter.get() + 1));
    container
        .add_event_listener_with_callback("animationstart", listener.as_ref().unchecked_ref())
        .unwrap();
    listener.forget();
    starts
}

/// Waits up to 300 ms for one more animation to start than `before`.
async fn slid(starts: &Cell<u32>, before: u32) -> bool {
    for _ in 0..30 {
        if starts.get() > before {
            return true;
        }
        sleep(10).await;
    }
    false
}

fn press(key: &str) {
    let init = web_sys::KeyboardEventInit::new();
    init.set_key(key);
    init.set_cancelable(true);
    let event =
        web_sys::KeyboardEvent::new_with_keyboard_event_init_dict("keydown", &init).unwrap();
    window().dispatch_event(&event).unwrap();
}

#[wasm_bindgen_test]
async fn every_step_slides_a_piece_both_ways() {
    let plies = chess_review::pgn::import(GAME).unwrap().mainline().len() - 1;
    load_app_css().await;
    let board = mount_board();
    sleep(100).await;
    let starts = count_animation_starts(&board);

    let mut still = Vec::new();
    for ply in 1..=plies {
        let before = starts.get();
        press("ArrowRight");
        if !slid(&starts, before).await {
            still.push(format!("forward to ply {ply}"));
        }
    }
    for ply in (0..plies).rev() {
        let before = starts.get();
        press("ArrowLeft");
        if !slid(&starts, before).await {
            still.push(format!("back to ply {ply}"));
        }
    }

    assert!(still.is_empty(), "no slide on {still:?}");
}

#[wasm_bindgen_test]
async fn the_sliding_piece_is_drawn_over_the_others() {
    let plies = chess_review::pgn::import(GAME).unwrap().mainline().len() - 1;
    let board = mount_board();
    sleep(100).await;
    let mut covered = Vec::new();
    let mut check = |label: String| {
        // Sliding pieces (two when castling) come after every piece standing still.
        let pieces = board.query_selector_all("svg.board text.piece").unwrap();
        let classes: Vec<bool> = (0..pieces.length())
            .filter_map(|index| pieces.get(index))
            .filter_map(|node| node.dyn_into::<web_sys::Element>().ok())
            .map(|piece| piece.class_list().contains("moving"))
            .collect();
        if classes.windows(2).any(|pair| pair[0] && !pair[1]) {
            covered.push(label);
        }
    };

    for ply in 1..=plies {
        press("ArrowRight");
        sleep(20).await;
        check(format!("forward to ply {ply}"));
    }
    for ply in (0..plies).rev() {
        press("ArrowLeft");
        sleep(20).await;
        check(format!("back to ply {ply}"));
    }

    assert!(
        covered.is_empty(),
        "drawn under other pieces on {covered:?}"
    );
}

fn piece_at(board: &HtmlElement, selector: &str) -> Option<(String, String)> {
    board.query_selector(selector).unwrap().map(|piece| {
        (
            piece.get_attribute("x").unwrap_or_default(),
            piece.get_attribute("y").unwrap_or_default(),
        )
    })
}

#[wasm_bindgen_test]
async fn a_captured_piece_fades_out_forward_and_back_in_backward() {
    let board = mount_board();
    sleep(100).await;
    // 8... Nxg4 is ply 16: the knight takes the pawn on g4 (column 6, row 4).
    for _ in 0..16 {
        press("ArrowRight");
        sleep(20).await;
    }
    let g4 = Some(("6.5".to_string(), "4.7799997".to_string()));
    assert_eq!(
        piece_at(&board, "svg.board text.piece.captured"),
        g4,
        "ghost on g4"
    );

    press("ArrowLeft");
    sleep(20).await;
    assert_eq!(
        piece_at(&board, "svg.board text.piece.captured"),
        None,
        "no ghost going back"
    );
    assert_eq!(
        piece_at(&board, "svg.board text.piece.appearing"),
        g4,
        "pawn fades back in on g4"
    );
}

/// The `--dx`/`--dy` offsets (in squares) of every sliding piece, sorted.
fn slides(board: &HtmlElement) -> Vec<String> {
    let moving = board
        .query_selector_all("svg.board text.piece.moving")
        .unwrap();
    let mut styles: Vec<String> = (0..moving.length())
        .filter_map(|index| moving.item(index))
        .filter_map(|node| node.dyn_into::<web_sys::Element>().ok())
        .map(|piece| piece.get_attribute("style").unwrap_or_default())
        .collect();
    styles.sort();
    styles
}

#[wasm_bindgen_test]
async fn castling_slides_the_rook_too_both_ways() {
    let board = mount_board();
    sleep(100).await;
    // 6... O-O is ply 12: the king goes e8→g8 and the rook h8→f8.
    for _ in 0..12 {
        press("ArrowRight");
        sleep(20).await;
    }
    assert_eq!(
        slides(&board),
        ["--dx: -2px; --dy: 0px", "--dx: 2px; --dy: 0px"],
        "king from e8 and rook from h8"
    );

    press("ArrowLeft");
    sleep(20).await;
    assert_eq!(
        slides(&board),
        ["--dx: -2px; --dy: 0px", "--dx: 2px; --dy: 0px"],
        "king back from g8 and rook back from f8"
    );
}

/// Leptos delegates `click`, so the event must bubble.
fn click(element: &web_sys::Element) {
    let init = web_sys::EventInit::new();
    init.set_bubbles(true);
    let event = web_sys::Event::new_with_event_init_dict("click", &init).unwrap();
    element.dispatch_event(&event).unwrap();
}

fn click_square(board: &HtmlElement, square: shakmaty::Square) {
    let rect = board
        .query_selector(&format!("rect[data-square=\"{square}\"]"))
        .unwrap()
        .unwrap();
    click(&rect);
}

fn move_list(board: &HtmlElement) -> HtmlElement {
    board
        .query_selector("ol.move-list")
        .unwrap()
        .unwrap()
        .dyn_into()
        .unwrap()
}

#[wasm_bindgen_test]
async fn a_variation_keeps_the_move_list_where_it_was() {
    use shakmaty::Position;
    load_app_css().await;
    let tree = chess_review::pgn::import(GAME).unwrap();
    let board = mount_board();
    sleep(100).await;
    for _ in 0..30 {
        press("ArrowRight");
        sleep(10).await;
    }
    sleep(50).await;
    let scrolled = move_list(&board).scroll_top();
    assert!(scrolled > 0, "the list followed the game");

    // Any legal move other than the game's 31st ply starts a variation.
    let main = tree.mainline();
    let game_move = tree.uci(main[30]).unwrap();
    let other = tree
        .position(main[29])
        .legal_moves()
        .into_iter()
        .find(|mv| {
            mv.to_uci(shakmaty::CastlingMode::Standard).to_string() != game_move
                && mv.promotion().is_none()
        })
        .unwrap();
    click_square(&board, other.from().unwrap());
    sleep(20).await;
    click_square(&board, other.to());
    sleep(50).await;
    assert!(
        board
            .query_selector("ol.move-list [aria-current]")
            .unwrap()
            .is_none(),
        "a variation marks no game move"
    );
    assert_eq!(
        move_list(&board).scroll_top(),
        scrolled,
        "the list stays put"
    );
}

#[wasm_bindgen_test]
async fn on_a_narrow_screen_the_move_list_sits_below_the_board() {
    load_app_css().await;
    let board = mount_board();
    sleep(100).await;
    assert!(
        window().inner_width().unwrap().as_f64().unwrap() < 1100.0,
        "the test runner's window is narrow"
    );
    let svg = board.query_selector("svg.board").unwrap().unwrap();
    let list = move_list(&board);
    assert!(list.get_bounding_client_rect().top() >= svg.get_bounding_client_rect().bottom());
}

fn board_fen(board: &HtmlElement) -> String {
    board
        .query_selector("svg.board")
        .unwrap()
        .unwrap()
        .get_attribute("data-fen")
        .unwrap()
}

/// A legal move from `node` that the game did not play: no castling, no promotion.
fn manual_move(
    tree: &chess_review::move_tree::MoveTree,
    node: chess_review::move_tree::NodeId,
) -> shakmaty::Move {
    use shakmaty::Position;
    let played = tree
        .children(node)
        .first()
        .and_then(|child| tree.uci(*child));
    tree.position(node)
        .legal_moves()
        .into_iter()
        .find(|mv| {
            !mv.is_castle()
                && mv.promotion().is_none()
                && Some(mv.to_uci(shakmaty::CastlingMode::Standard).to_string()) != played
        })
        .unwrap()
}

async fn play_by_click(board: &HtmlElement, mv: &shakmaty::Move) {
    click_square(board, mv.from().unwrap());
    sleep(20).await;
    click_square(board, mv.to());
    sleep(30).await;
}

#[wasm_bindgen_test]
async fn after_a_restart_the_arrow_never_reaches_the_dropped_fork() {
    load_app_css().await;
    let tree = chess_review::pgn::import(GAME).unwrap();
    let last = *tree.mainline().last().unwrap();
    let board = mount_board();
    sleep(100).await;
    // A fork from the game's last position, then a restart.
    let rows = board.query_selector_all("ol.move-list button.ply").unwrap();
    click(&rows.get(rows.length() - 1).unwrap().dyn_into().unwrap());
    sleep(30).await;
    play_by_click(&board, &manual_move(&tree, last)).await;
    click(
        &board
            .query_selector("section.fork button.restart")
            .unwrap()
            .unwrap(),
    );
    sleep(30).await;

    click(&rows.get(rows.length() - 1).unwrap().dyn_into().unwrap());
    sleep(30).await;
    press("ArrowRight");
    sleep(30).await;
    assert_eq!(
        board_fen(&board),
        tree.fen(last),
        "→ stops at the end of the game"
    );
}

#[wasm_bindgen_test]
async fn replaying_the_forks_first_move_keeps_the_fork() {
    load_app_css().await;
    let mut tree = chess_review::pgn::import(GAME).unwrap();
    let branch = tree.mainline()[3];
    let board = mount_board();
    sleep(100).await;
    for _ in 0..4 {
        press("ArrowRight");
        sleep(20).await;
    }
    let first = manual_move(&tree, branch);
    play_by_click(&board, &first).await;
    let first_node = tree
        .play(
            branch,
            &first.to_uci(shakmaty::CastlingMode::Standard).to_string(),
        )
        .unwrap();
    play_by_click(&board, &manual_move(&tree, first_node)).await;
    press("ArrowLeft");
    sleep(20).await;
    press("ArrowLeft");
    sleep(20).await;

    play_by_click(&board, &first).await;
    let chips = board
        .query_selector_all("section.fork button.fork-move")
        .unwrap();
    assert_eq!(chips.length(), 2, "the fork goes on");
}
