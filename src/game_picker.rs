//! Search a Chess.com user's most recent games and open one.

use leptos::prelude::*;

use crate::analysis::{MoveClass, MoveReview};
use crate::chesscom::{self, ChessComError, GameSummary, Outcome};
use crate::http::{self, HttpError};
use crate::move_tree::MoveTree;
use shakmaty::Color;
use std::sync::Arc;

#[derive(Debug, PartialEq, Eq)]
pub enum SearchError {
    Data(ChessComError),
    Http(HttpError),
    /// No month of the archives has a standard-chess game.
    NoGames,
}

impl std::fmt::Display for SearchError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SearchError::Data(ChessComError::InvalidUsername) => {
                f.write_str("Usuário inválido: use de 3 a 25 letras, números, _ ou -")
            }
            SearchError::Data(_) => f.write_str("Resposta inesperada do Chess.com"),
            SearchError::Http(HttpError::NotFound) => {
                f.write_str("Usuário não encontrado no Chess.com")
            }
            SearchError::Http(HttpError::Status(429)) => {
                f.write_str("Muitas requisições ao Chess.com, tente de novo em instantes")
            }
            SearchError::Http(HttpError::Status(status)) => {
                write!(f, "O Chess.com respondeu com erro {status}")
            }
            SearchError::Http(HttpError::Network(_)) => f.write_str("Sem conexão com o Chess.com"),
            SearchError::NoGames => f.write_str("Nenhuma partida de xadrez padrão encontrada"),
        }
    }
}

/// Finds the standard games of `input`'s most recent month on the API at `api_base`.
pub async fn search(api_base: &str, input: &str) -> Result<Vec<GameSummary>, SearchError> {
    let user = chesscom::username(input).map_err(SearchError::Data)?;
    let archives = http::get_text(&format!("{api_base}{}", chesscom::archives_path(&user)))
        .await
        .map_err(SearchError::Http)?;
    let months = chesscom::months(&archives).map_err(SearchError::Data)?;
    // The newest month may hold only variants: walk back to the first with standard games.
    for month in months {
        let json = match http::get_text(&format!(
            "{api_base}{}",
            chesscom::month_path(&user, month)
        ))
        .await
        {
            Ok(json) => json,
            // The user exists (the archives answered): a month that is gone is skipped.
            Err(HttpError::NotFound) => continue,
            Err(err) => return Err(SearchError::Http(err)),
        };
        let games = chesscom::games(&json).map_err(SearchError::Data)?;
        if !games.is_empty() {
            return Ok(games);
        }
    }
    Err(SearchError::NoGames)
}

/// The main line in SAN, numbered by move pair: `1. e4 c5 2. Nf3`.
pub fn move_text(tree: &MoveTree) -> String {
    crate::board::line_text(tree, &tree.mainline())
}

/// The main line with each move's class symbol and the score after it, one `span.move`
/// per move. `reviews` holds the root first, then the main line, as `analyse_game` returns.
fn annotated_moves(tree: &MoveTree, reviews: &[MoveReview]) -> impl IntoView {
    reviews
        .iter()
        .skip(1)
        .enumerate()
        .map(|(ply, review)| {
            let separator = if ply == 0 { "" } else { " " };
            let number = if ply % 2 == 0 {
                format!("{}. ", ply / 2 + 1)
            } else {
                String::new()
            };
            let class = review.class;
            let text = format!(
                "{}{}",
                tree.san(review.node).unwrap_or_default(),
                class.map_or("", MoveClass::symbol)
            );
            view! {
                {separator}
                {number}
                <span
                    class=format!("move {}", class.map_or("", css_class))
                    title=class.map_or("", MoveClass::name)
                >
                    {text}
                </span>
                {format!(" {}", review.score)}
            }
        })
        .collect_view()
}

/// The CSS class of a move class, shared by the move list and the board badge.
pub(crate) fn css_class(class: MoveClass) -> &'static str {
    match class {
        MoveClass::Great => "great",
        MoveClass::Best => "best",
        MoveClass::Excellent => "excellent",
        MoveClass::Good => "good",
        MoveClass::Inaccuracy => "inaccuracy",
        MoveClass::Mistake => "mistake",
        MoveClass::Blunder => "blunder",
        MoveClass::Miss => "miss",
    }
}

/// What the panel below the list shows after a click.
#[derive(Clone)]
enum Opened {
    Game { title: String, tree: Arc<MoveTree> },
    Failed,
}

#[derive(Clone)]
enum Review {
    Running,
    // Only the browser build runs the engine.
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    Done(Vec<MoveReview>),
    Failed,
}

/// The searched `user`'s result in `game` as a `data-outcome` value; `None` when they did not play it.
fn outcome_mark(game: &GameSummary, user: &str) -> Option<&'static str> {
    game.side_of(user).map(|side| match game.outcome(side) {
        Outcome::Win => "win",
        Outcome::Loss => "loss",
        Outcome::Draw => "draw",
    })
}

/// The fields of one game row, seen from the searched `user`; a game without them shows both players.
fn row_fields(game: &GameSummary, user: &str) -> impl IntoView + use<> {
    let date = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(
        game.end_time as f64 * 1000.0,
    ))
    .to_locale_date_string("pt-BR", &wasm_bindgen::JsValue::UNDEFINED);
    let player = |p: &chesscom::Player| format!("{} ({})", p.username, p.rating);
    let opponent = match game.side_of(user) {
        Some(Color::White) => format!("vs {}", player(&game.black)),
        Some(Color::Black) => format!("vs {}", player(&game.white)),
        None => format!("{} vs {}", player(&game.white), player(&game.black)),
    };
    view! {
        <span class="opponent">{opponent}</span>
        <span class="result">{game.result()}</span>
        <span class="time-class">{game.time_class.clone()}</span>
        <span class="date">{String::from(date)}</span>
    }
}

fn open(game: &GameSummary) -> Opened {
    match chesscom::open(game) {
        Ok(tree) => Opened::Game {
            title: format!(
                "{} vs {} · {}",
                game.white.username,
                game.black.username,
                game.result()
            ),
            tree: Arc::new(tree),
        },
        Err(_) => Opened::Failed,
    }
}

#[component]
pub fn GamePicker(#[prop(into)] api_base: String) -> impl IntoView {
    let api_base = StoredValue::new(api_base);
    let username = RwSignal::new(String::new());
    let searching = RwSignal::new(false);
    let status = RwSignal::new(None::<String>);
    let games = RwSignal::new(Vec::<GameSummary>::new());
    // The name the listed games were searched with, to show them from that player's side.
    let searched = RwSignal::new(String::new());
    let opened = RwSignal::new(None::<Opened>);
    let review = RwSignal::new(None::<Review>);
    // Bumped whenever the opened game changes, so a running analysis of another game is ignored.
    let generation = RwSignal::new(0_u32);
    let show = move |next: Option<Opened>| {
        generation.update(|g| *g += 1);
        review.set(None);
        opened.set(next);
    };
    let analyse = move |tree: Arc<MoveTree>| {
        let current = generation.get_untracked();
        review.set(Some(Review::Running));
        leptos::task::spawn_local(async move {
            let result = run_analysis(&tree).await;
            if generation.get_untracked() == current {
                review.set(Some(result));
            }
        });
    };

    let on_submit = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        // One search at a time: no parallel requests, no stale result overwriting a newer one.
        if searching.get_untracked() {
            return;
        }
        searching.set(true);
        status.set(Some("Buscando…".to_string()));
        games.set(Vec::new());
        show(None);
        let input = username.get_untracked();
        leptos::task::spawn_local(async move {
            match search(&api_base.get_value(), &input).await {
                Ok(found) => {
                    status.set(None);
                    // The same normalized name the search used.
                    searched.set(chesscom::username(&input).unwrap_or_default());
                    games.set(found);
                }
                Err(err) => status.set(Some(err.to_string())),
            }
            searching.set(false);
        });
    };

    view! {
        <section class="game-picker">
            <form on:submit=on_submit>
                <input
                    class="username"
                    placeholder="usuário do Chess.com"
                    prop:value=move || username.get()
                    on:input=move |event| username.set(event_target_value(&event))
                />
                <button class="search" type="submit" disabled=move || searching.get()>
                    "Buscar"
                </button>
            </form>
            <p class="status">{move || status.get()}</p>
            <ul class="games">
                {move || {
                    games
                        .get()
                        .into_iter()
                        .map(|game| {
                            let user = searched.get_untracked();
                            let fields = row_fields(&game, &user);
                            view! {
                                <li>
                                    <button
                                        class="game"
                                        data-outcome=outcome_mark(&game, &user)
                                        on:click=move |_| show(Some(open(&game)))
                                    >
                                        {fields}
                                    </button>
                                </li>
                            }
                        })
                        .collect_view()
                }}
            </ul>
            {move || match opened.get() {
                Some(Opened::Game { title, tree }) => {
                    let for_button = Arc::clone(&tree);
                    // Running it again on the same game at the same depth adds nothing; a
                    // failed run can be retried, and another game starts with no review.
                    let nothing_to_run = move || {
                        matches!(review.get(), Some(Review::Running | Review::Done(_)))
                    };
                    view! {
                        <div class="opened-game">
                            <h2>{title}</h2>
                            <crate::review::GameReview
                                tree=(*tree).clone()
                                classes=Signal::derive(move || match review.get() {
                                    Some(Review::Done(reviews)) => {
                                        reviews
                                            .iter()
                                            .filter_map(|r| r.class.map(|class| (r.node, class)))
                                            .collect()
                                    }
                                    _ => std::collections::HashMap::new(),
                                })
                                judgments=Signal::derive(move || match review.get() {
                                    // Every analysed move, `None` included: "no error" is a judgment.
                                    Some(Review::Done(reviews)) => {
                                        reviews.iter().map(|r| (r.node, r.judgment)).collect()
                                    }
                                    _ => std::collections::HashMap::new(),
                                })
                                scores=Signal::derive(move || match review.get() {
                                    Some(Review::Done(reviews)) => {
                                        reviews.iter().map(|r| (r.node, r.score)).collect()
                                    }
                                    _ => std::collections::HashMap::new(),
                                })
                            />
                            <button
                                class="analyse"
                                disabled=nothing_to_run
                                on:click=move |_| analyse(Arc::clone(&for_button))
                            >
                                "Analisar"
                            </button>
                            <p class="analysis-status">
                                {move || match review.get() {
                                    Some(Review::Running) => "Analisando…",
                                    Some(Review::Failed) => "Não foi possível analisar a partida",
                                    _ => "",
                                }}
                            </p>
                            <p class="moves">
                                {move || match review.get() {
                                    Some(Review::Done(reviews)) => annotated_moves(&tree, &reviews).into_any(),
                                    _ => move_text(&tree).into_any(),
                                }}
                            </p>
                        </div>
                    }
                        .into_any()
                }
                Some(Opened::Failed) => {
                    view! { <p class="opened-game error">"Não foi possível abrir a partida"</p> }
                        .into_any()
                }
                None => ().into_any(),
            }}
        </section>
    }
}

#[cfg(target_arch = "wasm32")]
async fn run_analysis(tree: &MoveTree) -> Review {
    /// Depth of each position in "Analisar": a few seconds for a typical game.
    const ANALYSIS_DEPTH: u32 = 12;
    const ENGINE_URL: &str = "engine/stockfish-19-lite-single.js";
    const ENGINE_TIMEOUT_MS: u32 = 30_000;
    // A relative URL resolves against the document base (`/chess-review/` on Pages).
    let Ok(mut engine) = crate::engine::Engine::spawn(ENGINE_URL, ENGINE_TIMEOUT_MS).await else {
        return Review::Failed;
    };
    match crate::analysis::analyse_game(&mut engine, tree, ANALYSIS_DEPTH).await {
        Ok(reviews) => Review::Done(reviews),
        Err(_) => Review::Failed,
    }
}

#[cfg(not(target_arch = "wasm32"))]
async fn run_analysis(_tree: &MoveTree) -> Review {
    // The engine runs in a browser Web Worker only.
    Review::Failed
}
