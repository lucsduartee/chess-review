//! Review of an opened game: SVG board, eval bar, best-move arrows, ←/→ navigation
//! and alternative moves played as variations.

use std::collections::HashMap;

use futures::channel::mpsc::{self, UnboundedReceiver, UnboundedSender};
use leptos::prelude::*;
use shakmaty::{Color, Piece, Position, Square};
use wasm_bindgen::JsCast;

use crate::analysis::{Judgment, MoveClass, MoveFacts, Score, classify, severity};
use crate::board;
use crate::move_tree::{MoveTree, NodeId};

/// The engine's verdict on one position, from White's point of view.
#[derive(Clone)]
struct Eval {
    score: Score,
    /// The second line's score, which tells a Great move apart.
    second: Option<Score>,
    /// The best line's first move in UCI: the one arrow on the board.
    best_move: Option<String>,
}

/// A position the engine should evaluate; a request is a list of them, evaluated in order.
// Only the browser build runs the engine.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
struct Request {
    node: NodeId,
    fen: String,
    turn: Color,
}

#[component]
pub fn GameReview(
    tree: MoveTree,
    /// The class of each analysed move, empty before "Analisar".
    #[prop(into)]
    classes: Signal<HashMap<NodeId, MoveClass>>,
    /// White's eval of each main-line position, root included, empty before "Analisar".
    #[prop(optional, into)]
    scores: Signal<HashMap<NodeId, Score>>,
    /// "Analisar"'s judgment of each main-line move (`None`: no error), empty before it.
    #[prop(optional, into)]
    judgments: Signal<HashMap<NodeId, Option<Judgment>>>,
) -> impl IntoView {
    // The game as opened: a move played at its end is a variation, not a longer main line.
    let main = StoredValue::new(tree.mainline());
    let tree = RwSignal::new(tree);
    let current = RwSignal::new(tree.with_untracked(MoveTree::root));
    let selected = RwSignal::new(None::<Square>);
    let evals = RwSignal::new(HashMap::<NodeId, Eval>::new());
    let engine_failed = RwSignal::new(false);

    let (requests, inbox) = mpsc::unbounded::<Vec<Request>>();
    // Dropped with the component: the evaluator loop then ends and its worker terminates.
    let requests = StoredValue::new(requests);
    spawn_evaluator(inbox, evals, engine_failed);
    let root = tree.with_untracked(MoveTree::root);
    let on_game = move |node: NodeId| node == root || main.with_value(|main| main.contains(&node));
    // The class of a move: the game's from "Analisar", a move off the game from the engine's
    // lines once its own and its parent's positions are evaluated, plus its grandparent's when
    // "Analisar" has not judged the parent move.
    let move_class = move |node: NodeId| {
        if on_game(node) {
            classes.with(|classes| classes.get(&node).copied())
        } else {
            tree.with(|tree| {
                evals.with(|evals| {
                    judgments.with(|judgments| off_game_class(tree, evals, judgments, node))
                })
            })
        }
    };

    // The manual path played off the game, in order: its first move leaves the game at its
    // parent. While `in_fork`, → follows this path instead of the game.
    let fork = RwSignal::new(Vec::<NodeId>::new());
    let in_fork = RwSignal::new(false);

    Effect::new(move |_| {
        let node = current.get();
        let line = fork.get();
        let request: Vec<Request> = tree.with_untracked(|tree| {
            positions_needed(tree, node, &line, |node| !on_game(node))
                .into_iter()
                .filter(|node| evals.with_untracked(|cached| !cached.contains_key(node)))
                .map(|node| Request {
                    node,
                    fen: tree.fen(node),
                    turn: tree.position(node).turn(),
                })
                .collect()
        });
        if request.is_empty() {
            return;
        }
        requests.with_value(|sender: &UnboundedSender<Vec<Request>>| {
            let _ = sender.unbounded_send(request);
        });
    });

    // The pieces that slide into the next shown position: (where each lands, where it comes from).
    let motion = RwSignal::new(Vec::<(Square, Square)>::new());
    // Leptos reuses the piece elements between steps: alternating the animation's name
    // restarts it even on an element that was already sliding.
    let odd_step = StoredValue::new(false);
    // The piece a capture takes: going forward it fades out, going back it fades in.
    let fade = RwSignal::new(None::<Fade>);
    let start_slide = move |next: Vec<(Square, Square)>, next_fade: Option<Fade>| {
        odd_step.update_value(|odd| *odd = !*odd);
        fade.set(next_fade);
        motion.set(next);
    };
    let taken_by = move |node| {
        tree.with_untracked(|tree| {
            let before = tree.position(tree.parent(node)?);
            board::captured(before.board(), tree.position(node).board(), before.turn())
        })
    };
    // (from, to) of each piece the move at `node` shifts: castling shifts the rook too.
    let squares_of = move |node| {
        tree.with_untracked(|tree| {
            let rook = tree.parent(node).and_then(|parent| {
                let before = tree.position(parent);
                board::castling_rook(before.board(), tree.position(node).board(), before.turn())
            });
            tree.uci(node)
                .as_deref()
                .and_then(move_squares)
                .into_iter()
                .chain(rook)
                .collect::<Vec<_>>()
        })
    };
    let back = move || {
        let node = current.get_untracked();
        if let Some(parent) = tree.with_untracked(|tree| tree.parent(node)) {
            // Taking a move back slides its piece from `to` home to `from`.
            start_slide(squares_of(node), taken_by(node).map(|(at, _)| Fade::In(at)));
            selected.set(None);
            current.set(parent);
        }
    };
    // Playing a move, by → or by clicks, slides its pieces from `from` to `to`.
    let advance = move |next: NodeId| {
        start_slide(
            squares_of(next)
                .into_iter()
                .map(|(from, to)| (to, from))
                .collect(),
            taken_by(next).map(|(at, piece)| Fade::Out(at, piece)),
        );
        selected.set(None);
        current.set(next);
    };
    let forward = move || {
        let node = current.get_untracked();
        // The fork while in it, else the game: never a branch left behind.
        let leaf = if in_fork.get_untracked() {
            fork.with_untracked(|fork| fork.last().copied())
        } else {
            main.with_value(|main| main.last().copied())
        };
        let next = leaf.and_then(|leaf| tree.with_untracked(|tree| next_toward(tree, node, leaf)));
        if let Some(next) = next {
            advance(next);
        }
    };
    // A click on the move list, the chart or a chip jumps there: no slide, nothing selected.
    // Landing on the game (list, chart, "Voltar à partida", restart) drops the fork.
    let jump = move |node: NodeId| {
        if on_game(node) {
            fork.set(Vec::new());
        }
        in_fork.set(false);
        selected.set(None);
        motion.set(Vec::new());
        fade.set(None);
        current.set(node);
    };
    let keys = window_event_listener(leptos::ev::keydown, move |event| {
        if belongs_elsewhere(&event) {
            return;
        }
        match event.key().as_str() {
            "ArrowLeft" => back(),
            "ArrowRight" => forward(),
            _ => return,
        }
        event.prevent_default();
    });
    on_cleanup(move || keys.remove());

    // A manual move off the game opens a fork; inside the fork it continues it, replacing
    // whatever followed `from`. The game's own move leaves the fork as it was.
    let record_fork = move |from: NodeId, next: NodeId| {
        if main.with_value(|main| main.contains(&next)) {
            in_fork.set(false);
            return;
        }
        let branch = fork.with_untracked(|fork| {
            fork.first()
                .and_then(|first| tree.with_untracked(|tree| tree.parent(*first)))
        });
        fork.update(|fork| {
            // How many fork moves stay: up to `from`, none at the branch point; from any
            // other position of the game, a new fork.
            let kept = match fork.iter().position(|id| *id == from) {
                Some(at) => at + 1,
                None if branch == Some(from) => 0,
                None => {
                    *fork = vec![next];
                    return;
                }
            };
            // Replaying the fork's own next move keeps the rest of it.
            if fork.get(kept) != Some(&next) {
                fork.truncate(kept);
                fork.push(next);
            }
        });
        in_fork.set(true);
    };
    let click_square = move |square: Square| {
        let node = current.get_untracked();
        let own_piece = tree.with_untracked(|tree| {
            let position = tree.position(node);
            position.board().color_at(square) == Some(position.turn())
        });
        let is_target = |from| {
            tree.with_untracked(|tree| board::targets(tree.position(node), from).contains(&square))
        };
        match selected.get_untracked() {
            // Only a legal target plays: any other square never reaches the tree.
            Some(from) if is_target(from) => {
                let uci =
                    tree.with_untracked(|tree| board::move_uci(tree.position(node), from, square));
                if let Some(Ok(next)) = tree.try_update(|tree| tree.play(node, &uci)) {
                    record_fork(node, next);
                    advance(next);
                }
            }
            Some(from) if from == square => selected.set(None),
            _ if own_piece => selected.set(Some(square)),
            _ => selected.set(None),
        }
    };

    let shown = move || {
        let node = current.get();
        evals.with(|cached| cached.get(&node).cloned())
    };
    let fen = move || tree.with(|tree| tree.fen(current.get()));
    let share = move || {
        shown().map_or(50, |eval| {
            (board::white_share(eval.score) * 100.0).round() as u32
        })
    };
    let score_text = move || match shown() {
        Some(eval) => eval.score.to_string(),
        None if engine_failed.get() => "engine indisponível".to_string(),
        None => "…".to_string(),
    };
    let position_text = move || {
        let node = current.get();
        tree.with(|tree| match tree.parent(node) {
            None => "Posição inicial".to_string(),
            Some(_) => board::line_text(tree, &[node]),
        })
    };
    let variation_text = move || {
        let node = current.get();
        main.with_value(|main| {
            tree.with(|tree| {
                let mut line = Vec::new();
                let mut at = Some(node);
                while let Some(id) = at.filter(|id| *id != tree.root() && !main.contains(id)) {
                    line.push(id);
                    at = tree.parent(id);
                }
                line.reverse();
                board::line_text(tree, &line)
            })
        })
    };

    // From and to squares of the move that led to the shown position.
    let last_move =
        move || tree.with(|tree| tree.uci(current.get()).as_deref().and_then(move_squares));
    let badge = move || {
        let class = move_class(current.get())?;
        let (_, to) = last_move()?;
        let (x, y) = board::square_xy(to);
        let (x, y) = (f32::from(x), f32::from(y));
        Some(view! {
            <g class=format!("badge {}", crate::game_picker::css_class(class)) data-square=to.to_string()>
                <circle cx=x + 0.83 cy=y + 0.17 r="0.15" />
                <text x=x + 0.83 y=y + 0.22 text-anchor="middle">
                    {class.symbol()}
                </text>
            </g>
        })
    };

    let squares = Square::ALL
        .into_iter()
        .map(|square| {
            let (x, y) = board::square_xy(square);
            let light = (x + y) % 2 == 0;
            view! {
                <rect
                    data-square=square.to_string()
                    x=x
                    y=y
                    width="1"
                    height="1"
                    class=move || {
                        let base = match (selected.get() == Some(square), light) {
                            (true, _) => "square selected",
                            (false, true) => "square light",
                            (false, false) => "square dark",
                        };
                        let moved = last_move()
                            .is_some_and(|(from, to)| square == from || square == to);
                        if moved { format!("{base} last-move") } else { base.to_string() }
                    }
                    on:click=move |_| click_square(square)
                />
            }
        })
        .collect_view();
    // Files along rank 1 (bottom-right corner), ranks along file a (top-left corner).
    let coords = Square::ALL
        .into_iter()
        .filter_map(|square| {
            let (x, y) = board::square_xy(square);
            let on = if (x + y) % 2 == 0 {
                "coord on-light"
            } else {
                "coord on-dark"
            };
            let (x, y) = (f32::from(x), f32::from(y));
            let file = (y == 7.0).then(|| {
                view! {
                    <text class=on x=x + 0.95 y=y + 0.95 text-anchor="end">
                        {square.file().char().to_string()}
                    </text>
                }
            });
            let rank = (x == 0.0).then(|| {
                view! {
                    <text class=on x=x + 0.05 y=y + 0.22>
                        {square.rank().char().to_string()}
                    </text>
                }
            });
            (file.is_some() || rank.is_some()).then(|| view! { {file} {rank} })
        })
        .collect_view();
    let pieces =
        move || {
            tree.with(|tree| {
                let slides = motion.get_untracked();
                let parity = if odd_step.get_value() { "odd" } else { "even" };
                let (ghost, appearing) = match fade.get_untracked() {
                    Some(Fade::Out(at, piece)) => (Some((at, piece)), None),
                    Some(Fade::In(at)) => (None, Some(at)),
                    None => (None, None),
                };
                let mut placed: Vec<_> = tree.position(current.get()).board().iter().collect();
                // SVG paints in document order: the sliding piece goes last, over the others.
                placed.sort_by_key(|(square, _)| slides.iter().any(|(at, _)| at == square));
                // The taken piece is drawn first, under the piece that took it.
                let ghost = ghost.map(|(square, piece)| (square, piece, "captured"));
                ghost
                .into_iter()
                .chain(placed.into_iter().map(|(square, piece)| {
                    let state = if Some(square) == appearing { "appearing" } else { "" };
                    (square, piece, state)
                }))
                .map(|(square, piece, state)| {
                    let (x, y) = board::square_xy(square);
                    let color = match piece.color {
                        Color::White => "piece white",
                        Color::Black => "piece black",
                    };
                    // The sliding piece starts at its origin, offset in board squares.
                    let slide = slides
                            .iter()
                            .find(|(at, _)| *at == square && state != "captured")
                            .map(|(_, from)| {
                                let (fx, fy) = board::square_xy(*from);
                                (i16::from(fx) - i16::from(x), i16::from(fy) - i16::from(y))
                            });
                    let class = match (slide.is_some(), state) {
                        (true, _) => format!("{color} moving {parity}"),
                        (false, "") => color.to_string(),
                        (false, state) => format!("{color} {state} {parity}"),
                    };
                    let style = slide.map(|(dx, dy)| format!("--dx: {dx}px; --dy: {dy}px"));
                    // U+FE0E asks for the text glyph: iOS draws a bare ♟ as an emoji.
                    view! {
                        <text class=class style=style x=f32::from(x) + 0.5 y=f32::from(y) + 0.78>
                            {format!("{}\u{FE0E}", board::piece_glyph(piece))}
                        </text>
                    }
                })
                .collect_view()
            })
        };
    // A dot on each legal target of the selected piece.
    let target_dots = move || {
        selected
            .get()
            .map(|from| tree.with(|tree| board::targets(tree.position(current.get()), from)))
            .unwrap_or_default()
            .into_iter()
            .map(|square| {
                let (x, y) = board::square_xy(square);
                view! {
                    <circle
                        class="target"
                        data-square=square.to_string()
                        cx=f32::from(x) + 0.5
                        cy=f32::from(y) + 0.5
                        r="0.16"
                    />
                }
            })
            .collect_view()
    };
    let arrows = move || {
        shown().and_then(|eval| eval.best_move).and_then(|uci| {
            let from: Square = uci.get(0..2)?.parse().ok()?;
            let to: Square = uci.get(2..4)?.parse().ok()?;
            let ((x1, y1), (x2, y2)) = (board::square_xy(from), board::square_xy(to));
            Some(view! {
                <line
                    class="arrow best"
                    data-uci=uci
                    x1=f32::from(x1) + 0.5
                    y1=f32::from(y1) + 0.5
                    x2=f32::from(x2) + 0.5
                    y2=f32::from(y2) + 0.5
                    marker-end="url(#arrowhead)"
                />
            })
        })
    };

    // The game's moves, one row per move number (`1 │ e4 │ e5`), one cell per ply; the shown
    // cell is marked and its row kept in view. The game starts with White (no custom start), so
    // every row but the last holds two plies.
    let list = NodeRef::<leptos::html::Ol>::new();
    let move_rows = main.with_value(|main| {
        tree.with_untracked(|tree| {
            main.chunks(2)
                .map(|pair| {
                    let number = tree
                        .parent(pair[0])
                        .map(|parent| tree.position(parent).fullmoves().to_string());
                    let cells = pair
                        .iter()
                        .map(|&node| {
                            let san = tree.san(node).unwrap_or_default().to_string();
                            let class = move || classes.with(|classes| classes.get(&node).copied());
                            view! {
                                <button
                                    class="ply"
                                    aria-current=move || (current.get() == node).then_some("true")
                                    title=move || class().map(MoveClass::name)
                                    on:click=move |_| jump(node)
                                >
                                    {san}
                                    {move || {
                                        class()
                                            .map(|class| {
                                                view! {
                                                    <span class=format!(
                                                        "symbol {}",
                                                        crate::game_picker::css_class(class),
                                                    )>{class.symbol()}</span>
                                                }
                                            })
                                    }}
                                </button>
                            }
                        })
                        .collect_view();
                    view! {
                        <li>
                            <span class="move-number">{number}</span>
                            {cells}
                        </li>
                    }
                })
                .collect_view()
        })
    });
    // Scrolls the list, never the page, by the least that shows the current row.
    Effect::new(move |_| {
        let node = current.get();
        let Some(list) = list.get() else {
            return;
        };
        // The start shows the top of the list; a variation leaves it where it was.
        if tree.with_untracked(|tree| tree.parent(node).is_none()) {
            list.set_scroll_top(0);
            return;
        }
        let Some(index) = main.with_value(|main| main.iter().position(|id| *id == node)) else {
            return;
        };
        let Some(row) = list
            .query_selector(&format!("li:nth-child({})", index / 2 + 1))
            .ok()
            .flatten()
            .and_then(|row| row.dyn_into::<web_sys::HtmlElement>().ok())
        else {
            return;
        };
        let (top, bottom) = (row.offset_top(), row.offset_top() + row.offset_height());
        if top < list.scroll_top() {
            list.set_scroll_top(top);
        } else if bottom > list.scroll_top() + list.client_height() {
            list.set_scroll_top(bottom - list.client_height());
        }
    });

    // The game's eval after "Analisar": one point per main-line position, White up, level in
    // the middle. Expected points, as the bar: a fixed scale where a mate sits on the edge.
    let chart = move || {
        let plies: Vec<NodeId> =
            main.with_value(|main| std::iter::once(root).chain(main.iter().copied()).collect());
        let points: Vec<(usize, NodeId, Score)> = scores.with(|scores| {
            plies
                .iter()
                .enumerate()
                .filter_map(|(ply, node)| Some((ply, *node, *scores.get(node)?)))
                .collect()
        });
        if points.is_empty() {
            return None;
        }
        let step = CHART_WIDTH / plies.len().saturating_sub(1).max(1) as f64;
        let height = |score: Score| 100.0 * (1.0 - board::white_share(score));
        let line = points
            .iter()
            .map(|&(ply, _, score)| format!("{:.2},{:.2}", ply as f64 * step, height(score)))
            .collect::<Vec<_>>()
            .join(" ");
        // Where the shown ply sits, if it is on the game: the marker is drawn over every point.
        let spots: Vec<(NodeId, f64, f64)> = points
            .iter()
            .map(|&(ply, node, score)| (node, ply as f64 * step, height(score)))
            .collect();
        let marker = move || {
            let node = current.get();
            let &(_, x, y) = spots.iter().find(|spot| spot.0 == node)?;
            Some(view! { <circle class="marker" cx=x cy=y r="5" /> })
        };
        // The whole column is the click target, a point alone being a few pixels on a phone;
        // the columns go under every point, so a wide point never loses its own tap.
        let columns = points
            .iter()
            .map(|&(ply, node, _)| {
                let x = ply as f64 * step;
                view! {
                    <rect
                        class="hit"
                        x=x - step / 2.0
                        y="0"
                        width=step
                        height="100"
                        on:click=move |_| jump(node)
                    />
                }
            })
            .collect_view();
        // Error points are drawn bigger, so they go last: a neighbour never covers them.
        let dots = move || {
            let mut points = points.clone();
            points.sort_by_key(|&(_, node, _)| {
                classes.with(|classes| {
                    matches!(
                        classes.get(&node),
                        Some(
                            MoveClass::Inaccuracy
                                | MoveClass::Mistake
                                | MoveClass::Blunder
                                | MoveClass::Miss
                        )
                    )
                })
            });
            points
                .into_iter()
                .map(|(ply, node, score)| {
                    let class = move || {
                        let class = classes.with(|classes| classes.get(&node).copied());
                        format!("ply {}", class.map_or("", crate::game_picker::css_class))
                    };
                    view! {
                        <circle
                            class=class
                            data-ply=ply
                            cx=ply as f64 * step
                            cy=height(score)
                            r="2.5"
                            aria-current=move || (current.get() == node).then_some("true")
                            on:click=move |_| jump(node)
                        />
                    }
                })
                .collect_view()
        };
        Some(view! {
            <svg
                class="eval-chart"
                viewBox=format!("0 0 {CHART_WIDTH} 100")
                role="img"
                aria-label="Avaliação por lance"
            >
                <line class="midline" x1="0" y1="50" x2=CHART_WIDTH y2="50" />
                <polyline class="eval-line" points=line />
                {columns}
                {dots}
                {marker}
            </svg>
        })
    };

    // The fork below the board: one chip per manual move, plus the way back to the game.
    let fork_panel = move || {
        // Only the fork redraws the panel: a node's label never changes as the tree grows.
        let line = fork.get();
        let branch = tree.with_untracked(|tree| tree.parent(*line.first()?))?;
        let chips = tree.with_untracked(|tree| {
            line.iter()
                .map(|&node| {
                    let label = board::line_text(tree, &[node]);
                    let symbol = move || {
                        move_class(node).map(|class| {
                            view! {
                                <span class=format!(
                                    "symbol {}",
                                    crate::game_picker::css_class(class),
                                )>{class.symbol()}</span>
                            }
                        })
                    };
                    view! {
                        <li>
                            <button
                                class="fork-move"
                                aria-current=move || (current.get() == node).then_some("true")
                                on:click=move |_| {
                                    jump(node);
                                    in_fork.set(true);
                                }
                            >
                                {label}
                                {symbol}
                            </button>
                        </li>
                    }
                })
                .collect_view()
        });
        Some(view! {
            <section class="fork">
                <div class="fork-head">
                    <span class="fork-title">"Fork"</span>
                    <button class="fork-exit" on:click=move |_| jump(branch)>
                        "Voltar à partida"
                    </button>
                </div>
                <ol class="fork-moves">{chips}</ol>
            </section>
        })
    };

    view! {
        <div class="review">
            <div class="eval" data-fen=move || shown().map(|_| fen()).unwrap_or_default()>
                <div
                    class="eval-bar"
                    role="meter"
                    aria-label="Avaliação"
                    aria-valuemin="0"
                    aria-valuemax="100"
                    aria-valuenow=share
                    aria-valuetext=score_text
                    style=move || format!("--share: {}%", share())
                >
                    <div class="eval-white"></div>
                    // The score sits on the divide between White's and Black's parts.
                    <span class="eval-score">{score_text}</span>
                </div>
            </div>
            <div class="board-column">
                <svg class="board" viewBox="0 0 8 8" data-fen=fen>
                    <defs>
                        <marker
                            id="arrowhead"
                            viewBox="0 0 4 4"
                            refX="2"
                            refY="2"
                            markerWidth="2"
                            markerHeight="2"
                            orient="auto"
                        >
                            <path d="M0,0 L4,2 L0,4 z" />
                        </marker>
                    </defs>
                    {squares}
                    {coords}
                    {pieces}
                    {target_dots}
                    {arrows}
                    {badge}
                </svg>
                <div class="nav">
                    <button class="prev" on:click=move |_| back()>"‹"</button>
                    <span class="position">{position_text}</span>
                    <button class="next" on:click=move |_| forward()>"›"</button>
                    <button
                        class="restart"
                        on:click=move |_| {
                            fork.set(Vec::new());
                            jump(tree.with_untracked(MoveTree::root));
                        }
                    >
                        "Reiniciar partida"
                    </button>
                </div>
                <p class="variation">{variation_text}</p>
                {chart}
                {fork_panel}
            </div>
            <ol class="move-list" node_ref=list>
                {move_rows}
            </ol>
        </div>
    }
}

/// The child of `from` on the way to `leaf`, when `from` is one of `leaf`'s ancestors;
/// `None` at `leaf` itself, so → stops at the end of the line.
fn next_toward(tree: &MoveTree, from: NodeId, leaf: NodeId) -> Option<NodeId> {
    let mut at = leaf;
    loop {
        let parent = tree.parent(at)?;
        if parent == from {
            return Some(at);
        }
        at = parent;
    }
}

/// The from and to squares of a UCI move.
fn move_squares(uci: &str) -> Option<(Square, Square)> {
    Some((uci.get(0..2)?.parse().ok()?, uci.get(2..4)?.parse().ok()?))
}

/// True when the key belongs elsewhere: a text field keeps its own arrow keys, and
/// modified arrows are browser shortcuts (⌘← is Back in Chrome on macOS).
fn belongs_elsewhere(event: &web_sys::KeyboardEvent) -> bool {
    if event.alt_key() || event.ctrl_key() || event.meta_key() || event.shift_key() {
        return true;
    }
    event
        .target()
        .and_then(|target| target.dyn_into::<web_sys::Element>().ok())
        .and_then(|element| {
            element
                .closest("input, textarea, select, [contenteditable]")
                .ok()
        })
        .flatten()
        .is_some()
}

/// Width of the eval chart's viewBox; its height is 100, one unit per point of share.
const CHART_WIDTH: f64 = 400.0;

#[cfg(target_arch = "wasm32")]
fn spawn_evaluator(
    mut inbox: UnboundedReceiver<Vec<Request>>,
    evals: RwSignal<HashMap<NodeId, Eval>>,
    engine_failed: RwSignal<bool>,
) {
    use futures::StreamExt;
    /// Depth of the position on screen: tens of milliseconds per position.
    const DEPTH: u32 = 12;
    /// The best line draws the arrow; the second one is what `classify` needs for Great.
    const LINES: u32 = 2;
    const ENGINE_URL: &str = "engine/stockfish-19-lite-single.js";
    const ENGINE_TIMEOUT_MS: u32 = 30_000;

    leptos::task::spawn_local(async move {
        let mut engine = None;
        while let Some(batch) = inbox.next().await {
            let mut batch = std::collections::VecDeque::from(batch);
            loop {
                // Only the newest request matters: drop the rest of one navigated past, even
                // halfway through it.
                while let Ok(newer) = inbox.try_recv() {
                    batch = newer.into();
                }
                let Some(request) = batch.pop_front() else {
                    break;
                };
                // Already evaluated by an earlier request: a second search could disagree.
                if evals.try_with_untracked(|cached| cached.contains_key(&request.node))
                    != Some(false)
                {
                    continue;
                }
                if engine.is_none() {
                    // A relative URL resolves against the document base (`/chess-review/` on Pages).
                    engine = crate::engine::Engine::spawn(ENGINE_URL, ENGINE_TIMEOUT_MS)
                        .await
                        .ok();
                }
                // A failure gives up the rest of the request: the next one may be newer.
                let Some(running) = engine.as_mut() else {
                    let _ = engine_failed.try_set(true);
                    break;
                };
                let Ok(analysis) = running.analyse(&request.fen, DEPTH, LINES).await else {
                    // A failed engine is dropped, which terminates its worker; the next request respawns it.
                    engine = None;
                    let _ = engine_failed.try_set(true);
                    break;
                };
                let mut scores = analysis
                    .lines
                    .iter()
                    .map(|line| Score::from_engine(line.score.clone(), request.turn));
                let Some(score) = scores.next() else {
                    continue;
                };
                let eval = Eval {
                    score,
                    second: scores.next(),
                    // Stockfish's `bestmove`, as "Analisar" uses it.
                    best_move: analysis.best_move.clone(),
                };
                let _ = engine_failed.try_set(false);
                // The component is gone: stop, dropping the engine.
                if evals
                    .try_update(|cached| cached.insert(request.node, eval))
                    .is_none()
                {
                    return;
                }
            }
        }
    });
}

#[cfg(not(target_arch = "wasm32"))]
fn spawn_evaluator(
    _inbox: UnboundedReceiver<Vec<Request>>,
    _evals: RwSignal<HashMap<NodeId, Eval>>,
    _engine_failed: RwSignal<bool>,
) {
    // The engine runs in a browser Web Worker only.
}

#[derive(Clone, Copy)]
enum Fade {
    /// Going forward: the taken piece, drawn where it stood while it fades out.
    Out(Square, Piece),
    /// Going back: the square where the taken piece comes back.
    In(Square),
}

/// The class of a move off the game, by the same rule as the game's: its parent's lines
/// against its own score, after an opponent's error when the parent move was one.
fn off_game_class(
    tree: &MoveTree,
    evals: &HashMap<NodeId, Eval>,
    judgments: &HashMap<NodeId, Option<Judgment>>,
    node: NodeId,
) -> Option<MoveClass> {
    let facts = |node: NodeId, after_opponent_error: bool| {
        let parent = tree.parent(node)?;
        let (before, after) = (evals.get(&parent)?, evals.get(&node)?);
        Some(MoveFacts {
            mover: tree.position(parent).turn(),
            best: before.score,
            second: before.second,
            played: after.score,
            played_best: before.best_move.is_some() && before.best_move == tree.uci(node),
            after_opponent_error,
        })
    };
    let parent = tree.parent(node)?;
    // The root's children follow no move; a parent move "Analisar" judged keeps that judgment
    // (`None` included), any other needs its own lines first.
    let parent_judgment = match (tree.parent(parent), judgments.get(&parent)) {
        (None, _) => None,
        (Some(_), Some(judgment)) => *judgment,
        (Some(_), None) => severity(&facts(parent, false)?),
    };
    let after_opponent_error =
        matches!(parent_judgment, Some(Judgment::Mistake | Judgment::Blunder));
    facts(node, after_opponent_error).as_ref().map(classify)
}

/// The positions the screen needs evaluated, most urgent first: the shown one, then for each
/// move off the game (the shown one, then the fork's) itself, its parent and its grandparent,
/// which classify it.
fn positions_needed(
    tree: &MoveTree,
    shown: NodeId,
    fork: &[NodeId],
    off_game: impl Fn(NodeId) -> bool,
) -> Vec<NodeId> {
    let mut needed = vec![shown];
    for &node in std::iter::once(&shown).chain(fork) {
        if !off_game(node) {
            continue;
        }
        for ancestor in std::iter::successors(Some(node), |&node| tree.parent(node)).take(3) {
            if !needed.contains(&ancestor) {
                needed.push(ancestor);
            }
        }
    }
    needed
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 1. f3 e5 2. g4 Qh4# played off a game that has no moves.
    fn fork_line() -> (MoveTree, Vec<NodeId>) {
        let mut tree = MoveTree::new();
        let mut line = Vec::new();
        let mut at = tree.root();
        for uci in ["f2f3", "e7e5", "g2g4", "d8h4"] {
            at = tree.play(at, uci).unwrap();
            line.push(at);
        }
        (tree, line)
    }

    #[test]
    fn every_fork_move_and_its_ancestors_are_needed_shown_first() {
        let (tree, line) = fork_line();
        let root = tree.root();
        let needed = positions_needed(&tree, line[3], &line, |node| node != root);
        assert_eq!(needed.first(), Some(&line[3]));
        for node in std::iter::once(root).chain(line.iter().copied()) {
            assert!(needed.contains(&node), "{node:?} missing from {needed:?}");
        }
        assert_eq!(needed.len(), 5, "no position twice");
    }

    fn eval(cp: i32, second: Option<i32>, best_move: &str) -> Eval {
        Eval {
            score: Score::Cp(cp),
            second: second.map(Score::Cp),
            best_move: Some(best_move.to_string()),
        }
    }

    #[test]
    fn the_engines_only_good_move_off_the_game_is_great() {
        let (tree, line) = fork_line();
        // From the start, 1. f3 keeps the balance and the next best line loses.
        let evals = HashMap::from([
            (tree.root(), eval(0, Some(-400), "f2f3")),
            (line[0], eval(0, None, "e7e5")),
        ]);
        assert_eq!(
            off_game_class(&tree, &evals, &HashMap::new(), line[0]),
            Some(MoveClass::Great)
        );
    }

    #[test]
    fn a_win_given_back_after_the_opponents_blunder_is_a_miss() {
        let (tree, line) = fork_line();
        // 1... e5 hands White a win; 2. g4 instead of the engine's d4 gives it back.
        let evals = HashMap::from([
            (line[0], eval(0, None, "e7e6")),
            (line[1], eval(800, None, "d2d4")),
            (line[2], eval(0, None, "d8h4")),
        ]);
        assert_eq!(
            off_game_class(&tree, &evals, &HashMap::new(), line[2]),
            Some(MoveClass::Miss)
        );
    }

    /// 1... e5 and 2. g4 as in the Miss test, with the eval before 1... e5 unknown.
    fn win_given_back() -> (MoveTree, Vec<NodeId>, HashMap<NodeId, Eval>) {
        let (tree, line) = fork_line();
        let evals = HashMap::from([
            (line[0], eval(0, None, "e7e6")),
            (line[1], eval(800, None, "d2d4")),
            (line[2], eval(0, None, "d8h4")),
        ]);
        (tree, line, evals)
    }

    #[test]
    fn a_parent_move_analysed_as_fine_rules_out_a_miss() {
        let (tree, line, evals) = win_given_back();
        let judgments = HashMap::from([(line[1], None)]);
        assert_eq!(
            off_game_class(&tree, &evals, &judgments, line[2]),
            Some(MoveClass::Blunder)
        );
    }

    #[test]
    fn a_parent_move_analysed_as_a_blunder_needs_no_eval_before_it() {
        let (tree, line, mut evals) = win_given_back();
        evals.remove(&line[0]);
        let judgments = HashMap::from([(line[1], Some(Judgment::Blunder))]);
        assert_eq!(
            off_game_class(&tree, &evals, &judgments, line[2]),
            Some(MoveClass::Miss)
        );
    }
}
