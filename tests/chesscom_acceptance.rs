#![cfg(target_arch = "wasm32")]

use chess_review::game_picker::GamePicker;
use chess_review::pgn;
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use wasm_bindgen_test::*;
use web_sys::{HtmlElement, HtmlInputElement};

wasm_bindgen_test_configure!(run_in_browser);

// Recorded from the Chess.com PubAPI; the test runner serves it at the same path as the API.
const API_BASE: &str = "tests/fixtures/chesscom";
const MONTH: &str = include_str!("fixtures/chesscom/pub/player/lucasduarteee/games/2026/12");

async fn sleep(ms: i32) {
    let promise = js_sys::Promise::new(&mut |resolve, _| {
        web_sys::window()
            .unwrap()
            .set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, ms)
            .unwrap();
    });
    JsFuture::from(promise).await.unwrap();
}

async fn wait_for(selector: &str) -> web_sys::NodeList {
    for _ in 0..100 {
        let found = document().query_selector_all(selector).unwrap();
        if found.length() > 0 {
            return found;
        }
        sleep(50).await;
    }
    panic!("nothing matched {selector}");
}

#[wasm_bindgen_test]
async fn lists_the_most_recent_month_and_opens_the_chosen_game() {
    let month: serde_json::Value = serde_json::from_str(MONTH).unwrap();
    let standard: Vec<_> = month["games"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|game| game["rules"] == "chess")
        .collect();
    let newest = standard.last().unwrap();
    let opened = pgn::import(newest["pgn"].as_str().unwrap()).unwrap();
    // The side list numbers each row on its own: `1. e4`, then `1... e5`.
    let first_rows = [
        format!("1. {}", opened.san(opened.mainline()[0]).unwrap()),
        format!("1... {}", opened.san(opened.mainline()[1]).unwrap()),
    ];
    leptos::mount::mount_to_body(|| view! { <GamePicker api_base=API_BASE /> });

    let input: HtmlInputElement = wait_for("input.username")
        .await
        .get(0)
        .unwrap()
        .dyn_into()
        .unwrap();
    input.set_value("lucasduarteee");
    input
        .dispatch_event(&web_sys::Event::new("input").unwrap())
        .unwrap();
    let search: HtmlElement = wait_for("button.search")
        .await
        .get(0)
        .unwrap()
        .dyn_into()
        .unwrap();
    search.click();

    let games = wait_for("ul.games button.game").await;
    assert_eq!(games.length() as usize, standard.len());
    let first: HtmlElement = games.get(0).unwrap().dyn_into().unwrap();
    let opponent = newest["black"]["username"].as_str().unwrap();
    assert!(
        first.text_content().unwrap().contains(opponent),
        "newest game first, against {opponent}"
    );

    first.click();

    let rows = wait_for(".opened-game ol.move-list button.ply").await;
    for (index, row) in first_rows.iter().enumerate() {
        let text = rows.get(index as u32).unwrap().text_content().unwrap();
        assert_eq!(&text, row, "row {index}");
    }
}
