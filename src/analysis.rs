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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Judgment {
    Inaccuracy,
    Mistake,
    Blunder,
}

/// Judges the move by `mover` that took the evaluation from `prev` to `next`
/// (both from White's point of view), as Lichess `Advice.apply`.
pub fn judge(prev: Score, next: Score, mover: Color) -> Option<Judgment> {
    cp_advice(prev, next, mover).or_else(|| mate_advice(prev, next, mover))
}

/// Lichess `MateAdvice`: only the transitions `MateSequence` names, seen from the mover.
fn mate_advice(prev: Score, next: Score, mover: Color) -> Option<Judgment> {
    let (prev, next) = (prev.pov(mover), next.pov(mover));
    let cp_or_zero = |score: Score| match score {
        Score::Cp(cp) => cp,
        _ => 0,
    };
    match (prev, next) {
        // MateCreated: the mover now gets mated.
        (Score::Cp(_), Score::Mate(n)) if n <= 0 => Some(match cp_or_zero(prev) {
            cp if cp < -999 => Judgment::Inaccuracy,
            cp if cp < -700 => Judgment::Mistake,
            _ => Judgment::Blunder,
        }),
        // MateLost: the mover had a forced mate and no longer has one.
        (Score::Mate(p), Score::Cp(_) | Score::Mate(_))
            if p > 0 && !matches!(next, Score::Mate(n) if n > 0) =>
        {
            Some(match cp_or_zero(next) {
                cp if cp > 999 => Judgment::Inaccuracy,
                cp if cp > 700 => Judgment::Mistake,
                _ => Judgment::Blunder,
            })
        }
        _ => None,
    }
}

fn cp_advice(prev: Score, next: Score, mover: Color) -> Option<Judgment> {
    let (Score::Cp(prev), Score::Cp(next)) = (prev, next) else {
        return None;
    };
    let delta = winning_chances(next) - winning_chances(prev);
    let drop = match mover {
        Color::White => -delta,
        Color::Black => delta,
    };
    [
        (0.3, Judgment::Blunder),
        (0.2, Judgment::Mistake),
        (0.1, Judgment::Inaccuracy),
    ]
    .into_iter()
    .find(|&(threshold, _)| threshold <= drop)
    .map(|(_, judgment)| judgment)
}
