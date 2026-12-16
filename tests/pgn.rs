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
