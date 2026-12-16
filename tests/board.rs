use chess_review::board;
use shakmaty::Square;

#[test]
fn squares_are_laid_out_with_white_at_the_bottom() {
    assert_eq!(board::square_xy(Square::A8), (0, 0));
    assert_eq!(board::square_xy(Square::H1), (7, 7));
    assert_eq!(board::square_xy(Square::E4), (4, 4));
}

#[test]
fn pieces_are_drawn_as_unicode_glyphs() {
    use shakmaty::{Color, Piece, Role};
    let glyph = |color, role| board::piece_glyph(Piece { color, role });
    assert_eq!(glyph(Color::White, Role::King), '♔');
    assert_eq!(glyph(Color::White, Role::Pawn), '♙');
    assert_eq!(glyph(Color::Black, Role::Queen), '♛');
    assert_eq!(glyph(Color::Black, Role::Knight), '♞');
}

#[test]
fn the_eval_bar_gives_white_its_winning_share() {
    use chess_review::analysis::Score;
    assert_eq!(board::white_share(Score::Cp(0)), 0.5);
    assert!((board::white_share(Score::Cp(100)) - 0.5910258971916128).abs() < 1e-9);
    assert!((board::white_share(Score::Cp(-300)) - 0.2488744990616516).abs() < 1e-9);
    assert_eq!(board::white_share(Score::Mate(3)), 1.0);
    assert_eq!(board::white_share(Score::MateGiven), 1.0);
    assert_eq!(board::white_share(Score::Mate(-2)), 0.0);
    assert_eq!(board::white_share(Score::Mate(0)), 0.0);
}

#[test]
fn two_clicks_make_a_uci_move_promoting_to_a_queen() {
    use shakmaty::fen::Fen;
    use shakmaty::{CastlingMode, Chess};
    let position = |fen: &str| -> Chess {
        fen.parse::<Fen>()
            .unwrap()
            .into_position(CastlingMode::Standard)
            .unwrap()
    };
    let start = Chess::default();
    assert_eq!(board::move_uci(&start, Square::E2, Square::E4), "e2e4");
    let pawns = position("k7/4P3/8/8/8/8/3p4/7K w - - 0 1");
    assert_eq!(board::move_uci(&pawns, Square::E7, Square::E8), "e7e8q");
    assert_eq!(board::move_uci(&pawns, Square::D2, Square::D1), "d2d1q");
    // Not a promotion: a pawn that does not reach the last rank.
    assert_eq!(board::move_uci(&pawns, Square::D2, Square::D3), "d2d3");
}

#[test]
fn a_line_is_numbered_from_its_first_move() {
    let tree = chess_review::pgn::import("1. e4 e5 2. Qh5 Nc6").unwrap();
    let main = tree.mainline();
    assert_eq!(board::line_text(&tree, &main[2..]), "2. Qh5 Nc6");
    assert_eq!(board::line_text(&tree, &main[1..]), "1... e5 2. Qh5 Nc6");
    assert_eq!(board::line_text(&tree, &[]), "");
}
