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
