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

## Notes for the Stockfish engine (sub-issue #3)

- Ship `stockfish-19-lite-single.js` and `.wasm` side by side in `dist` with Trunk `<link data-trunk rel="copy-file" href="..."/>`; the `.js` loads the `.wasm` from its own directory.
- Stockfish and stockfish.js are GPL-3.0: ship their license notice, the exact version and a link to the corresponding source next to the files.
