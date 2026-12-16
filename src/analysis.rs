//! Move classification by the Lichess rule, transcribed from
//! lichess-org/lila@347ae4a `modules/tree/src/main/Advice.scala` and
//! lichess-org/scalachess@19e9ef9 `core/src/main/scala/eval.scala`.

use shakmaty::Color;

/// Winning chances in [-1, 1] for a centipawn score, as scalachess `WinPercent.winningChances`.
pub fn winning_chances(cp: i32) -> f64 {
    const MULTIPLIER: f64 = -0.00368208; // https://github.com/lichess-org/lila/pull/11148
    (2.0 / (1.0 + (MULTIPLIER * f64::from(cp)).exp()) - 1.0).clamp(-1.0, 1.0)
}

/// An evaluation seen from one side, as scalachess `Score`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Score {
    Cp(i32),
    /// Mate in `n` moves: positive when this side mates, negative when it is mated.
    /// `Mate(0)` means this side is checkmated now.
    Mate(i32),
    /// The other side is checkmated now.
    MateGiven,
}

impl Score {
    /// Turns the engine's score (from the side to move) into White's point of view.
    pub fn from_engine(score: crate::uci::Score, side_to_move: Color) -> Score {
        let own = match score {
            crate::uci::Score::Centipawns(cp) => Score::Cp(cp),
            crate::uci::Score::Mate(n) => Score::Mate(n),
        };
        own.pov(side_to_move)
    }

    /// The same score seen from `color`, given that `self` is from White's point of view.
    pub fn pov(self, color: Color) -> Score {
        match color {
            Color::White => self,
            Color::Black => self.invert(),
        }
    }

    fn invert(self) -> Score {
        match self {
            Score::Cp(cp) => Score::Cp(-cp),
            Score::Mate(0) => Score::MateGiven,
            Score::Mate(n) => Score::Mate(-n),
            Score::MateGiven => Score::Mate(0),
        }
    }
}
