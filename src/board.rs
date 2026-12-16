//! Geometry and labels for drawing a position, independent of the UI.

use shakmaty::Square;

/// Column and row of `square` on an 8×8 grid seen from White: a8 is (0, 0), h1 is (7, 7).
pub fn square_xy(square: Square) -> (u8, u8) {
    (square.file() as u8, 7 - square.rank() as u8)
}
