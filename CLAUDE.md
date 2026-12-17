# chess-review

Rust + Leptos (CSR) app compiled to WebAssembly with Trunk, served as a static site on GitHub Pages at https://lucsduartee.github.io/chess-review/. Domain logic (rules, move tree, analysis) stays in plain Rust modules tested natively with `cargo test`; UI is Leptos, tested in headless Chrome.

## Commands

Toolchain is pinned in `rust-toolchain.toml` (rustup installs it on first use). Tools: `cargo install --locked trunk@0.22.2 wasm-pack@0.15.1`.

- Run locally: `trunk serve` → http://127.0.0.1:8080
- Native tests: `cargo test`
- Browser tests: `wasm-pack test --headless --chrome` (needs Google Chrome; wasm-pack downloads the matching chromedriver on first run)
- Lint: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo clippy --target wasm32-unknown-unknown --all-targets -- -D warnings`
- Release build: `trunk build --release` (Pages build adds `--public-url /chess-review/`)

CI (`.github/workflows/ci.yml`) runs on every PR: fmt, both clippy runs, `cargo test`, `wasm-pack test --headless --chrome` and a plain `trunk build --release`. It does not build with `--public-url`; only `.github/workflows/deploy.yml` does, on every push to `main`, and deploys the result to Pages.

## Rules

- Browser-only tests live in `tests/` behind `#![cfg(target_arch = "wasm32")]` with `wasm_bindgen_test_configure!(run_in_browser)`, so `cargo test` on the host skips them.
- The site lives under `/chess-review/`, not `/`. `index.html` carries `<base data-trunk-public-url />`; resolve any runtime asset URL (workers, fetches of bundled files) against `document.baseURI`, never an absolute `/path`.

## Stockfish engine

- `engine/` holds the vendored stockfish.js lite single-threaded build (version, sha256 and source link in `engine/README.md`, GPL text in `engine/Copying.txt`). `index.html` ships the whole folder with `<link data-trunk rel="copy-dir" href="engine" />`, so the `.js`, the `.wasm` it loads from its own directory, and the license notice stay side by side in `dist/engine/`.
- `src/uci.rs` parses engine output and is tested natively (`tests/uci.rs`). `src/engine.rs` (wasm32 only) runs the engine in a Web Worker: `Engine::spawn(url, timeout_ms)` then `analyse(&mut self, fen, depth, lines)`. Drop the `Engine` after an error; dropping terminates the worker. `analyse` rejects depth 0 or lines 0 (`InvalidSearch`), stops a search left running by a dropped call before starting, and for a checkmate or stalemate returns no best move and one pv-less line scored `Mate(0)` or `Centipawns(0)`.
- Worker URL: in the app, resolve it against `document.baseURI` (`engine/stockfish-19-lite-single.js`), never `/engine/...`. In browser tests the runner serves the crate root, so the relative path works.
- wasm-bindgen-test-runner wraps `Worker` in a blob, which breaks Stockfish's own `.wasm` lookup. Browser tests that spawn the engine first restore the native constructor: `js_sys::eval("globalThis.Worker = Worker.prototype.constructor")` (see `tests/engine_acceptance.rs`).
- To update the engine, follow `engine/README.md` and rerun `wasm-pack test --headless --chrome --test engine_acceptance`.

## Move tree and PGN

- `src/move_tree.rs` (native): `MoveTree` is an arena of positions. The first child of a node is the main line, the others are variations. `play(from, uci)` rejects malformed UCI (`InvalidUci`) and illegal moves (`Illegal`, including `0000`) and leaves the tree unchanged; replaying an existing move returns its node. Each node keeps SAN with check suffix (`Nf3`, `O-O`, `gxh8=Q`) and standard UCI (`e1g1`). `fen(id)` uses `EnPassantMode::Legal`.
- `src/pgn.rs` (native): `import` reads the first game's main line with pgn-reader. Comments, NAGs and PGN variations are skipped. Errors: `NoGame`, `IllegalMove { ply, san }`, `Syntax`, `CustomStart` (a `FEN` tag). pgn-reader silently skips tokens that are not SAN, so garbage between moves is not an error.
- Fixtures in `tests/fixtures/` come from the Chess.com PubAPI with personal tags stripped (players, ratings, link, dates). The `CurrentPosition` tag is the oracle for the final FEN.

## Chess.com

- `src/chesscom.rs` (native): `username` (3–25 of `[a-z0-9_-]`, it goes into a URL path), `archives_path`, `month_path`, `months` (newest first, archive URLs must end in `/YYYY/MM`), `games` (standard chess only, newest first), `GameSummary::result`, `side_of(user)` (case-insensitive), `outcome(side)`, `open` (PGN into a `MoveTree`).
- `src/http.rs`: `get_text` with `window.fetch`; 404/410 → `NotFound`, other non-2xx → `Status`, no response → `Network`.
- `src/game_picker.rs`: `search(api_base, input)` walks the months newest first to the first with standard games; `GamePicker { api_base }` is the UI. `App` points it at `https://api.chess.com` (CORS `*`, no auth).
- The web crates (web-sys, js-sys, wasm-bindgen-futures) are regular dependencies: they compile on the host, so UI code needs no `cfg`. Only `src/engine.rs` is wasm32-only.
- Browser tests point `api_base` at `tests/fixtures/chesscom`, which mirrors the API paths (`/pub/player/<user>/games/...`, files without extension); the test runner serves them. Recorded responses are pseudonymized, not anonymous (the public API can map them back): opponents become `OpponentN` everywhere (fields, `@id`, PGN), game `url`/`uuid`/`tcn`, player `uuid` and PGN `Link` are removed.
- api.chess.com sits behind Cloudflare: requests whose User-Agent says `HeadlessChrome` (or a browser UA from curl) get `403` with `cf-mitigated: challenge` and no CORS header, which the app reports as "Sem conexão". Validate against the real API with a normal Chrome UA (headless Chrome plus `--user-agent=<regular Chrome UA>` through the chromedriver wasm-pack downloaded works); curl with a non-browser UA gets `200`.

## Analysis

- `src/analysis.rs` classifies moves on Chess.com's expected-points scale (Help article "How are moves classified?", Classification V2: https://support.chess.com/en/articles/8572705-how-are-moves-classified-what-is-a-blunder-or-brilliant-etc). Chess.com does not publish its formula (it weighs ratings) nor the thresholds of its special labels, so this is our approximation: `Score::expected_points(color)` = (1 + winning chances)/2 with the curve of lichess-org/scalachess@19e9ef9 `eval.scala`, mate → 0 or 1. `classify(&MoveFacts)`: loss = expected points of the parent's best line minus the played one; the engine's own move, or a loss under .005, is Best; else cuts at .02/.05/.10/.20 (Excellent, Good, Inaccuracy, Mistake, Blunder). Our constants: Great = the engine's own move when its second line is ≥ .10 worse and in a worse band (losing < .30 ≤ level < .70 ≤ winning); Miss = not the engine's move, after an opponent's Mistake or worse, the best line was winning and the move lost ≥ .10. Brilliant, Tricky and Book are not detected. Symbols are ours (`!`, `★`, `✓✓`, `✓`, `?!`, `?`, `??`, `✕`).
- `Score` is White's point of view (`Cp`, `Mate(n)` with `Mate(0)` = White mated, `MateGiven` = Black mated); `Score::from_engine` converts the engine's side-to-move score.
- `analyse_game` (wasm32) evaluates the root and the main line with two engine lines each and returns one `MoveReview` per position (root first, no class); a move is classified with its parent's lines and its own score; `judgment` is `severity(&facts)`: the error level of the points lost (a Miss keeps the level of what it gave back), `None` for the engine's own move.
- The move list after "Analisar" is one `span.move.<class>` per move with the class name in `title`; the text stays `SAN + symbol + score` (`Nf6?? #1`).
- The opened game's "Analisar" button spawns the engine with the relative URL `engine/stockfish-19-lite-single.js` (it resolves against the document base) at depth 12; a generation counter drops results for a game that is no longer open.
- Browser tests that mount components share one page: mount each into its own container (`leptos::mount::mount_to`) and query inside it. Never clear `body`: the test runner reports through it.

## Review

- `src/board.rs` (native): drawing helpers. `square_xy` (white at the bottom, a8 = (0, 0)), `piece_glyph` (filled Unicode for both colors; the view appends U+FE0E and marks `text.piece.white|black`), `white_share(Score)` for the eval bar, `move_uci(position, from, to)` (two clicks to UCI, auto-queen), `line_text(tree, nodes)` (SAN numbered from any ply; `move_text` uses it), `targets(position, from)` (legal destinations in standard UCI: castling on the king's square, one target per promotion square).
- `src/review.rs`: `GameReview { tree, classes }` is mounted inside the opened game with its own clone of the tree. Variations are played into that clone; the main line is the one captured at mount, so the picker's `.moves` and "Analisar" never see variations. ← and → are a window keydown listener (ignored inside editable fields) plus the ‹ › buttons; ← goes to the parent; → follows the game's main line captured at mount, or the fork while in it (never a dropped branch). A click move off the game opens the fork (`fork: Vec<NodeId>`, its first node's parent is the branch point); inside the fork (or at the branch point) a different move replaces whatever followed, and replaying the fork's next move keeps the rest; the game's own move leaves the fork alone. The tree only grows (no delete), so a NodeId never names another position and the eval cache stays keyed by NodeId.
- One evaluator loop per review, fed by an unbounded channel: before each position it skips to the newest request (dropping the rest of an older one), skips positions already cached, gives up the request on an engine failure, spawns the engine on first use (depth 12, 2 lines: the best one draws the one arrow, the second tells a Great move apart) and caches `Eval { score, second, best_move }` per `NodeId`. A request is the list from `positions_needed`: the shown position first, then each move off the game (the shown one and every fork move) with its parent and grandparent, so every chip can be classified. A move off the game gets its class from `classify` once its own, its parent's and its grandparent's evals exist (`after_opponent_error` from `severity` of the parent move); game moves keep the classes from "Analisar". Dropping the component drops the sender, which ends the loop and terminates the worker; async writes use `try_set`/`try_update`.
- Test hooks: `svg.board[data-fen]`, `rect[data-square]`, `.arrow.best[data-uci]` (the one best-move arrow), `.eval[data-fen]` (FEN the shown eval belongs to, empty while pending), `.eval-bar[aria-valuenow]` (0–100) carrying `--share`, `.eval-score` (inside the bar, on the divide), `.position`, `.variation`, `g.badge.<class>[data-square]` (class symbol on the shown move's destination: game moves after "Analisar", fork moves once evaluated), `rect.last-move` (from and to of the shown move), `text.piece.moving` (each piece sliding in, two when castling; ←/→ and click moves, `--dx`/`--dy` in squares, plus `odd`/`even` alternating per step: Leptos reuses the piece elements, so the animation name must change to restart), `text.piece.captured` (forward only: the taken piece fading out, drawn before the others, invisible without animation), `text.piece.appearing` (back only: the taken piece fading back in), `circle.target[data-square]` (legal targets of the selected piece, castling on the king's square; a click elsewhere never reaches the tree, and a click move slides like →), `section.fork` (only while a fork exists) with `button.fork-move` per manual move (`aria-current` on the shown one, `.symbol.<class>` once classified), `button.fork-exit` (back to the game at the branch point) and `button.restart` (start position, fork dropped), `ol.move-list button.ply` (one row per main-line ply, `aria-current="true"` on the shown one, `title` and `.symbol.<class>` after "Analisar"; the list scrolls itself through `scrollTop`, so it needs `position: relative`). Browser tests dispatch `keydown` on `window` and bubbling `click` events on squares (Leptos delegates `click`).

## UI

- All CSS lives in `index.html`; system fonts only (serif headings, sans UI, mono numbers with tabular figures), no font download. Palette: slate `#1F2A33`, panel `#283641`, squares `#D6DDD3`/`#6E8A82`, amber `#E3A72F` for selection, arrows, focus and the eval score.
- `--board` sizes the board and the eval bar together: one column below 900px (fits 390px), game list | board above; the move list (`--list`) sits below the board up to 1100px and becomes a third column from there, so the board does not shrink at 900px. The `.moves` paragraph scrolls inside a capped height.
- Game rows (`button.game[data-outcome=win|loss|draw]`) show `.opponent`, `.result`, `.time-class`, `.date` from the searched user's side. The board draws `text.coord` (files on rank 1, ranks on file a) before the pieces.
