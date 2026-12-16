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
