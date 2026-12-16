use chess_review::pgn::{self, PgnError};

fn sans(movetext: &str) -> Vec<String> {
    let tree = pgn::import(movetext).unwrap();
    tree.mainline()
        .iter()
        .map(|&id| tree.san(id).unwrap().to_string())
        .collect()
}

#[test]
fn imports_the_main_line_of_a_game() {
    assert_eq!(sans("1. e4 e5 2. Nf3 *"), ["e4", "e5", "Nf3"]);
}

#[test]
fn empty_input_has_no_game() {
    assert_eq!(pgn::import("").err(), Some(PgnError::NoGame));
}

#[test]
fn an_illegal_move_is_reported_with_its_ply() {
    assert_eq!(
        pgn::import("1. e4 e5 2. Ke3 *").err(),
        Some(PgnError::IllegalMove {
            ply: 3,
            san: "Ke3".to_string()
        })
    );
}

#[test]
fn an_unterminated_comment_is_a_syntax_error() {
    assert!(matches!(
        pgn::import("1. e4 { never closed"),
        Err(PgnError::Syntax(_))
    ));
}

#[test]
fn a_custom_start_position_is_rejected() {
    let pgn = "[SetUp \"1\"]\n[FEN \"6k1/5ppp/8/8/8/8/8/R5K1 w - - 0 1\"]\n\n1. Ra8# *";

    assert_eq!(pgn::import(pgn).err(), Some(PgnError::CustomStart));
}

#[test]
fn set_up_zero_is_the_standard_start() {
    assert_eq!(sans("[SetUp \"0\"]\n\n1. d4 *"), ["d4"]);
}

#[test]
fn nags_and_variations_are_skipped() {
    assert_eq!(
        sans("1. e4 $1 e5 (1... c5 2. Nf3) 2. Nf3 {a comment} Nc6 *"),
        ["e4", "e5", "Nf3", "Nc6"]
    );
}

#[test]
fn san_keeps_the_check_suffix_of_the_game() {
    let tree = pgn::import(include_str!("fixtures/chesscom-game.pgn")).unwrap();

    // 23. Qxc4+ is White's 23rd move: ply 45.
    assert_eq!(tree.san(tree.mainline()[44]), Some("Qxc4+"));
}
