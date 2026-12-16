# chess-review: avaliador de partidas de xadrez no navegador

Ideia refinada em conversa (2026-12-16). Serve de entrada para `/personal-issue --plan plan.md`.

## Objetivo

Uma página web, rodando inteira no navegador e sem servidor, onde eu:

1. jogo lances livres num tabuleiro;
2. busco minhas partidas do Chess.com pelo usuário e escolho uma;
3. reviso a partida lance a lance, com a avaliação da engine (barra e número) e setas dos melhores lances em cada posição;
4. vejo cada lance meu classificado como imprecisão, erro ou blunder;
5. faço outro lance em qualquer ponto e a engine avalia essa variante, sem perder a linha original.

Motivo de construir em vez de usar o Lichess, que já faz isso ([lichess.org/analysis](https://lichess.org/analysis)): aprender Rust com um projeto real.

## Decisões

| Tema | Decisão | Por quê / fonte |
|---|---|---|
| Linguagem | Rust compilado para WebAssembly | quero aprender Rust; o domínio (peças, lances, `Result` para lance ilegal) se encaixa nos tipos |
| UI | [Leptos](https://github.com/leptos-rs/leptos) 0.8 + [Trunk](https://github.com/trunk-rs/trunk) 0.22, tabuleiro em SVG | framework web em Rust; Trunk empacota o WASM e os assets |
| Regras e PGN | [shakmaty](https://github.com/niklasf/shakmaty) 0.30 e pgn-reader 0.29 (mesmo repo) | Rust puro, compila para WASM; mesmo autor do python-chess |
| Engine | [stockfish.js](https://github.com/nmrugg/stockfish.js) `stockfish-19-lite-single` (~1,7 MB) num Web Worker, via UCI, ponte com `wasm-bindgen` | o README recomenda o lite single-thread: roda sem os headers COOP/COEP, que o GitHub Pages não permite configurar |
| Partidas | [PubAPI do Chess.com](https://www.chess.com/news/view/published-data-api): `GET /pub/player/{user}/games/archives` e `GET /pub/player/{user}/games/{AAAA}/{MM}` | testado em 2026-12-16: público, sem auth, `access-control-allow-origin: *`, cada partida traz `pgn` |
| Classificação | queda na chance de vitória, no critério do Lichess ([Advice.scala](https://github.com/lichess-org/lila/blob/master/modules/analyse/src/main/Advice.scala)) | critério conhecido e testável |
| Hospedagem | GitHub Pages via Actions | estático, grátis em repo público |
| Repo | `lucsduartee/chess-review`, **público**, licença GPL-3.0 | o Stockfish é GPL-3.0 ([Copying.txt](https://github.com/official-stockfish/Stockfish/blob/master/Copying.txt)) e vai junto no bundle |
| Desenvolvimento | local no Mac (`rustup`, target `wasm32-unknown-unknown`, `trunk`), validação no Chrome | ferramentas no espaço do usuário, removíveis |
| Modo | solo (eu não escrevo código; leio depois) | |

## Fora do escopo (por enquanto)

- salvar análises entre sessões (cada sessão começa do zero);
- Lichess como fonte de partidas;
- partidas de variantes (Chess960 etc.): só xadrez padrão.

## Critérios de aceitação

1. Um lance ilegal no tabuleiro é rejeitado e a posição não muda.
2. Numa posição de mate em 1, a engine devolve o lance do mate como melhor lance.
3. Colar um PGN real reproduz a posição final esperada (FEN).
4. Com um usuário do Chess.com, a página lista as partidas do mês mais recente e abre a escolhida.
5. Navegar com ← e → percorre a partida, e a barra de avaliação acompanha cada posição.
6. Numa partida com um blunder conhecido, esse lance é marcado como blunder.
7. Um lance alternativo no meio da partida cria uma variante avaliada pela engine, e a linha principal continua intacta.
8. A URL pública do GitHub Pages abre o app e passa pelos critérios 4 e 5.

## Backlog proposto (épico com sub-issues, um PR cada)

1. **Bootstrap:** projeto Leptos + Trunk, CI rodando `cargo test` e build, deploy no Pages. Prova: a URL pública mostra o app vazio.
2. **Ponte com a engine:** Rust ↔ Worker do Stockfish, com avaliação e as N melhores linhas (`MultiPV`). Prova: critério 2.
3. **Árvore de lances e PGN:** linha principal e variantes, importação de PGN. Prova: critérios 1, 3 e 7 (só o modelo).
4. **Chess.com:** usuário → meses → partidas. Prova: critério 4, com teste sobre um JSON real gravado.
5. **Análise e classificação:** avaliar a partida inteira e classificar os lances. Prova: critério 6.
6. **Interface de revisão:** tabuleiro SVG, lista de lances, barra de avaliação, setas e lance alternativo. Prova: critérios 5, 7 e 8 no Chrome.

## A confirmar no gate

- Meu usuário no Chess.com, para testar com partidas reais.
