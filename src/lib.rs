use leptos::prelude::*;

pub mod analysis;
pub mod board;
pub mod chesscom;
#[cfg(target_arch = "wasm32")]
pub mod engine;
pub mod game_picker;
pub mod http;
pub mod move_tree;
pub mod pgn;
pub mod review;
pub mod uci;

#[component]
pub fn App() -> impl IntoView {
    view! {
        <header class="masthead">
            <h1>"chess-review"</h1>
            <p>"Revisão de partidas do Chess.com, lance a lance, com o Stockfish no navegador."</p>
        </header>
        <game_picker::GamePicker api_base="https://api.chess.com" />
    }
}
