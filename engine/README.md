# Stockfish engine (vendored)

These files are an unmodified copy of the lite single-threaded build of stockfish.js, a WebAssembly port of the Stockfish chess engine. They run in a Web Worker inside chess-review.

| File | Size (bytes) | sha256 |
|---|---|---|
| `stockfish-19-lite-single.js` | 28360 | `2ecba87750dc4dbd47085c1975610980f0cedba87ebab2e47a91f43ba5c3404c` |
| `stockfish-19-lite-single.wasm` | 1845971 | `ee4f115bdb2d32cadf96cada104a05b5ec257d7ad6f57582190b49bc71f096de` |

- Version: stockfish.js v19.0.2
- Downloaded from: https://github.com/nmrugg/stockfish.js/releases/tag/v19.0.2 (the hashes match the release's published digests)
- Corresponding source: https://github.com/nmrugg/stockfish.js/tree/6ab3d63f7fe06d609b113f1caff2eac039542843 (tag v19.0.2: the Stockfish C++ source plus the build script that produced these files)

## License

Stockfish and stockfish.js are free software under the GNU General Public License v3; see `Copying.txt` next to this file. They come with no warranty.

## Updating

Download the new `*-lite-single.js` and `.wasm` from a stockfish.js release, keep both names matching (the `.js` loads the `.wasm` with the same base name from its own directory), then update the table, the version and the source commit above.
