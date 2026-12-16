//! Geometry and labels for drawing a position, independent of the UI.

use crate::analysis::{Score, winning_chances};
use shakmaty::{Chess, Color, Piece, Position, Rank, Role, Square};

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

/// White's part of the eval bar, from 0 (Black wins) to 1 (White wins).
pub fn white_share(score: Score) -> f64 {
    match score {
        Score::Cp(cp) => (1.0 + winning_chances(cp)) / 2.0,
        Score::Mate(moves) if moves > 0 => 1.0,
        Score::MateGiven => 1.0,
        // Black mates, or White is mated (`Mate(0)`).
        Score::Mate(_) => 0.0,
    }
}

/// The UCI move of clicking `from` then `to`; a pawn reaching the last rank becomes a queen.
pub fn move_uci(position: &Chess, from: Square, to: Square) -> String {
    let pawn = position.board().role_at(from) == Some(Role::Pawn);
    let promotes = pawn && matches!(to.rank(), Rank::First | Rank::Eighth);
    format!("{from}{to}{}", if promotes { "q" } else { "" })
}
