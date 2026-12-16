//! Geometry and labels for drawing a position, independent of the UI.

use shakmaty::{Color, Piece, Role, Square};

/// Column and row of `square` on an 8×8 grid seen from White: a8 is (0, 0), h1 is (7, 7).
pub fn square_xy(square: Square) -> (u8, u8) {
    (square.file() as u8, 7 - square.rank() as u8)
}

/// The Unicode chess symbol of `piece` (♔ to ♟).
pub fn piece_glyph(piece: Piece) -> char {
    let white = match piece.role {
        Role::King => '♔',
        Role::Queen => '♕',
        Role::Rook => '♖',
        Role::Bishop => '♗',
        Role::Knight => '♘',
        Role::Pawn => '♙',
    };
    match piece.color {
        Color::White => white,
        // The black symbols follow the white ones six code points later.
        Color::Black => char::from_u32(white as u32 + 6).unwrap_or(white),
    }
}
