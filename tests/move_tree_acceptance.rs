use chess_review::move_tree::MoveTree;
use chess_review::pgn;

const START: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
const GAME: &str = include_str!("fixtures/chesscom-game.pgn");
// Tag `CurrentPosition` of the recorded game, written by Chess.com.
const GAME_FINAL_FEN: &str = "6k1/pp3rbp/8/4pN2/2Q3nq/8/PPP4P/5RK1 w - - 1 25";

#[test]
fn an_illegal_move_is_rejected_and_the_position_does_not_change() {
    let mut tree = MoveTree::new();
    let root = tree.root();

    assert!(tree.play(root, "e2e5").is_err());

    assert_eq!(tree.fen(root), START);
    assert!(tree.children(root).is_empty());
}

#[test]
fn a_real_pgn_reaches_its_final_position() {
    let tree = pgn::import(GAME).unwrap();

    let last = *tree.mainline().last().unwrap();

    assert_eq!(tree.fen(last), GAME_FINAL_FEN);
}

#[test]
fn an_alternative_move_creates_a_variation_and_keeps_the_main_line() {
    let mut tree = pgn::import(GAME).unwrap();
    let main_line = tree.mainline();
    let sans_before: Vec<_> = main_line
        .iter()
        .map(|&id| tree.san(id).map(String::from))
        .collect();
    // The game goes 1. d4 Nf6 2. f4; branch with 2. c4 instead.
    let after_nf6 = main_line[1];

    let variation = tree.play(after_nf6, "c2c4").unwrap();

    assert_eq!(tree.children(after_nf6), &[main_line[2], variation]);
    assert_eq!(tree.san(variation), Some("c4"));
    assert_eq!(tree.mainline(), main_line);
    let sans_after: Vec<_> = tree
        .mainline()
        .iter()
        .map(|&id| tree.san(id).map(String::from))
        .collect();
    assert_eq!(sans_after, sans_before);
}
