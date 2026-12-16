//! Stockfish running in a Web Worker, driven over UCI.

use std::collections::BTreeMap;

use futures::channel::mpsc::{UnboundedReceiver, unbounded};
use futures::future::{Either, select};
use futures::{StreamExt, pin_mut};
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use web_sys::{ErrorEvent, Event, MessageEvent, Worker};

use crate::uci::{Info, Score, UciEvent, parse_line};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EngineError {
    /// The worker could not start or reported an error.
    Worker(String),
    /// The engine stayed silent longer than the timeout.
    Timeout,
    /// The worker stopped sending messages.
    Closed,
    /// The FEN carries control characters, which could inject UCI commands.
    InvalidFen,
    /// `depth` or `lines` is zero: `go depth 0` would never end and `MultiPV 0` asks for nothing.
    InvalidSearch,
}

/// One of the engine's best lines (MultiPV), with an exact score.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    pub multipv: u32,
    pub depth: Option<u32>,
    pub score: Score,
    pub pv: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Analysis {
    pub best_move: Option<String>,
    /// Ordered by MultiPV number: the first is the engine's best line.
    pub lines: Vec<Line>,
}

enum Message {
    Line(String),
    Error(String),
}

/// A running engine. It serves one analysis at a time (`analyse` takes `&mut self`);
/// after an error it should be dropped, which terminates the worker.
pub struct Engine {
    worker: Worker,
    messages: UnboundedReceiver<Message>,
    timeout_ms: i32,
    // A `go` was sent and its `bestmove` not read yet (e.g. the caller dropped `analyse`).
    searching: bool,
    // JS calls these until the worker is terminated, so the engine keeps them alive.
    _on_message: Closure<dyn FnMut(MessageEvent)>,
    _on_error: Closure<dyn FnMut(Event)>,
}

impl Engine {
    /// Starts the engine script at `url` and waits for its UCI handshake.
    pub async fn spawn(url: &str, timeout_ms: u32) -> Result<Self, EngineError> {
        let worker = Worker::new(url).map_err(js_error)?;
        let (sender, messages) = unbounded();

        let line_sender = sender.clone();
        let on_message = Closure::<dyn FnMut(MessageEvent)>::new(move |event: MessageEvent| {
            // The script also posts download-progress objects; only text is UCI output.
            if let Some(text) = event.data().as_string() {
                for line in text.lines() {
                    let _ = line_sender.unbounded_send(Message::Line(line.to_string()));
                }
            }
        });
        // A script that fails to load fires a plain `Event`, not an `ErrorEvent`.
        let on_error = Closure::<dyn FnMut(Event)>::new(move |event: Event| {
            let message = event
                .dyn_ref::<ErrorEvent>()
                .map(ErrorEvent::message)
                .unwrap_or_else(|| "worker script failed to load".to_string());
            let _ = sender.unbounded_send(Message::Error(message));
        });
        worker.set_onmessage(Some(on_message.as_ref().unchecked_ref()));
        worker.set_onerror(Some(on_error.as_ref().unchecked_ref()));

        let mut engine = Engine {
            worker,
            messages,
            timeout_ms: i32::try_from(timeout_ms).unwrap_or(i32::MAX),
            searching: false,
            _on_message: on_message,
            _on_error: on_error,
        };
        engine.send("uci")?;
        engine.wait_for(UciEvent::UciOk).await?;
        Ok(engine)
    }

    /// Searches `fen` to `depth` plies and returns the `lines` best lines.
    pub async fn analyse(
        &mut self,
        fen: &str,
        depth: u32,
        lines: u32,
    ) -> Result<Analysis, EngineError> {
        if fen.chars().any(char::is_control) {
            return Err(EngineError::InvalidFen);
        }
        if depth == 0 || lines == 0 {
            return Err(EngineError::InvalidSearch);
        }
        // The worker runs `isready` and `position` even mid-search, so a search left running
        // would answer this analysis. Stop it and drain its output first.
        if self.searching {
            self.send("stop")?;
            while !matches!(self.next_event().await?, UciEvent::BestMove { .. }) {}
            self.searching = false;
        }
        self.send(&format!("setoption name MultiPV value {lines}"))?;
        self.send("isready")?;
        self.wait_for(UciEvent::ReadyOk).await?;
        self.send(&format!("position fen {fen}"))?;
        self.searching = true;
        self.send(&format!("go depth {depth}"))?;

        let mut best_lines = BTreeMap::new();
        loop {
            match self.next_event().await? {
                // Bound scores are not final evaluations: skip them. A terminal
                // position (mate or stalemate) comes with a score and no pv.
                UciEvent::Info(Info {
                    depth,
                    multipv,
                    score: Some(score),
                    bound: None,
                    pv,
                }) => {
                    best_lines.insert(
                        multipv,
                        Line {
                            multipv,
                            depth,
                            score,
                            pv,
                        },
                    );
                }
                UciEvent::BestMove { mv, .. } => {
                    self.searching = false;
                    return Ok(Analysis {
                        best_move: mv,
                        lines: best_lines.into_values().collect(),
                    });
                }
                _ => {}
            }
        }
    }

    fn send(&self, command: &str) -> Result<(), EngineError> {
        self.worker
            .post_message(&JsValue::from_str(command))
            .map_err(js_error)
    }

    async fn wait_for(&mut self, expected: UciEvent) -> Result<(), EngineError> {
        while self.next_event().await? != expected {}
        Ok(())
    }

    async fn next_event(&mut self) -> Result<UciEvent, EngineError> {
        let message = self.messages.next();
        let timeout = sleep(self.timeout_ms);
        pin_mut!(timeout);
        match select(message, timeout).await {
            Either::Left((Some(Message::Line(line)), _)) => Ok(parse_line(&line)),
            Either::Left((Some(Message::Error(error)), _)) => Err(EngineError::Worker(error)),
            Either::Left((None, _)) => Err(EngineError::Closed),
            Either::Right(_) => Err(EngineError::Timeout),
        }
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        self.worker.terminate();
    }
}

async fn sleep(ms: i32) {
    let promise = js_sys::Promise::new(&mut |resolve, _| {
        if let Some(window) = web_sys::window() {
            let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, ms);
        }
    });
    let _ = JsFuture::from(promise).await;
}

fn js_error(error: JsValue) -> EngineError {
    EngineError::Worker(format!("{error:?}"))
}
