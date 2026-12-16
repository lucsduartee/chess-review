use leptos::prelude::*;

#[cfg(target_arch = "wasm32")]
pub mod engine;
pub mod move_tree;
pub mod uci;

#[component]
pub fn App() -> impl IntoView {
    view! { <h1>"chess-review"</h1> }
}
