//! Geometry and labels for drawing a position, independent of the UI.

use crate::analysis::Score;
use crate::move_tree::{MoveTree, NodeId};
use shakmaty::uci::UciMove;
use shakmaty::{Board, CastlingMode, Chess, Color, Piece, Position, Rank, Role, Square};

/// Column and row of `square` on an 8×8 grid seen from White: a8 is (0, 0), h1 is (7, 7).
pub fn square_xy(square: Square) -> (u8, u8) {
    (square.file() as u8, 7 - square.rank() as u8)
}

/// The filled Unicode chess symbol of `piece` (♚ to ♟) for both colors; CSS paints the color.
pub fn piece_glyph(piece: Piece) -> char {
    match piece.role {
        Role::King => '♚',
        Role::Queen => '♛',
        Role::Rook => '♜',
        Role::Bishop => '♝',
        Role::Knight => '♞',
        Role::Pawn => '♟',
    }
}

/// White's part of the eval bar, from 0 (Black wins) to 1 (White wins).
pub fn white_share(score: Score) -> f64 {
    score.expected_points(Color::White)
}

/// The UCI move of clicking `from` then `to`; a pawn reaching the last rank becomes a queen.
pub fn move_uci(position: &Chess, from: Square, to: Square) -> String {
    let pawn = position.board().role_at(from) == Some(Role::Pawn);
    let promotes = pawn && matches!(to.rank(), Rank::First | Rank::Eighth);
    format!("{from}{to}{}", if promotes { "q" } else { "" })
}

/// Where the piece on `from` can legally go, as clicks name squares: castling targets the
/// king's square (standard UCI), and the four promotions share one target. Sorted.
pub fn targets(position: &Chess, from: Square) -> Vec<Square> {
    let mut squares: Vec<Square> = position
        .legal_moves()
        .iter()
        .filter(|mv| mv.from() == Some(from))
        .filter_map(|mv| match mv.to_uci(CastlingMode::Standard) {
            UciMove::Normal { to, .. } => Some(to),
            _ => None,
        })
        .collect();
    squares.sort();
    squares.dedup();
    squares
}

/// `line` in SAN numbered from its first move: `2. Qh5 Nc6`, or `1... e5 2. Qh5` from Black.
pub fn line_text(tree: &MoveTree, line: &[NodeId]) -> String {
    let mut text = Vec::new();
    for (index, &node) in line.iter().enumerate() {
        let Some(parent) = tree.parent(node) else {
            continue;
        };
        let before = tree.position(parent);
        let number = before.fullmoves();
        match before.turn() {
            Color::White => text.push(format!("{number}.")),
            Color::Black if index == 0 => text.push(format!("{number}...")),
            Color::Black => {}
        }
        text.push(tree.san(node).unwrap_or_default().to_string());
    }
    text.join(" ")
}

/// The opponent's piece that `mover`'s move from `before` to `after` took, and where it stood
/// (for en passant, beside the landing square).
pub fn captured(before: &Board, after: &Board, mover: Color) -> Option<(Square, Piece)> {
    before
        .iter()
        .find(|(square, piece)| piece.color != mover && after.piece_at(*square) != Some(*piece))
}

/// The rook that `mover`'s castling from `before` to `after` shifts (from, to); `None` for
/// any other move, since only castling moves the king and a rook together.
pub fn castling_rook(before: &Board, after: &Board, mover: Color) -> Option<(Square, Square)> {
    let rook = Piece {
        color: mover,
        role: Role::Rook,
    };
    let king = Piece {
        color: mover,
        role: Role::King,
    };
    let from = (before.by_piece(rook) & !after.by_piece(rook)).single_square()?;
    let to = (after.by_piece(rook) & !before.by_piece(rook)).single_square()?;
    (before.by_piece(king) != after.by_piece(king)).then_some((from, to))
}
