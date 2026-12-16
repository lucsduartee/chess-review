//! Move classification by the Lichess rule, transcribed from
//! lichess-org/lila@347ae4a `modules/tree/src/main/Advice.scala` and
//! lichess-org/scalachess@19e9ef9 `core/src/main/scala/eval.scala`.

use shakmaty::Color;

use crate::move_tree::NodeId;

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

    /// `color`'s expected result from this White-point-of-view score: 1 a win, 0 a loss,
    /// 0.5 level. Chess.com's expected points also weigh the players' ratings, which
    /// this approximation leaves out.
    pub fn expected_points(self, color: Color) -> f64 {
        match self.pov(color) {
            Score::Cp(cp) => (1.0 + winning_chances(cp)) / 2.0,
            Score::Mate(moves) if moves > 0 => 1.0,
            Score::MateGiven => 1.0,
            // Mated, or about to be.
            Score::Mate(_) => 0.0,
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

impl Judgment {
    /// The PGN annotation glyph.
    pub fn glyph(self) -> &'static str {
        match self {
            Judgment::Inaccuracy => "?!",
            Judgment::Mistake => "?",
            Judgment::Blunder => "??",
        }
    }
}

/// A move on Chess.com's expected-points scale ("How are moves classified?", Classification
/// V2: https://support.chess.com/en/articles/8572705), best first. Brilliant, Tricky and Book
/// are not detected.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveClass {
    Great,
    Best,
    Excellent,
    Good,
    Inaccuracy,
    Mistake,
    Blunder,
    Miss,
}

impl MoveClass {
    /// Our own marks, not Chess.com's icons.
    pub fn symbol(self) -> &'static str {
        match self {
            MoveClass::Great => "!",
            MoveClass::Best => "★",
            MoveClass::Excellent => "✓✓",
            MoveClass::Good => "✓",
            MoveClass::Inaccuracy => "?!",
            MoveClass::Mistake => "?",
            MoveClass::Blunder => "??",
            MoveClass::Miss => "✕",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            MoveClass::Great => "Ótimo",
            MoveClass::Best => "Melhor",
            MoveClass::Excellent => "Excelente",
            MoveClass::Good => "Bom",
            MoveClass::Inaccuracy => "Imprecisão",
            MoveClass::Mistake => "Erro",
            MoveClass::Blunder => "Erro grave",
            MoveClass::Miss => "Oportunidade perdida",
        }
    }

    /// How bad the move was, for the error classes. A Miss loses at least a Mistake's worth.
    pub fn judgment(self) -> Option<Judgment> {
        match self {
            MoveClass::Inaccuracy => Some(Judgment::Inaccuracy),
            MoveClass::Mistake | MoveClass::Miss => Some(Judgment::Mistake),
            MoveClass::Blunder => Some(Judgment::Blunder),
            MoveClass::Great | MoveClass::Best | MoveClass::Excellent | MoveClass::Good => None,
        }
    }
}

/// What the engine said about a move: the parent position's lines and the score after it,
/// all from White's point of view.
#[derive(Clone, Copy, Debug)]
pub struct MoveFacts {
    pub mover: Color,
    /// The best line of the position the move was played from.
    pub best: Score,
    /// The second line there, when the position had one.
    pub second: Option<Score>,
    /// The position after the move.
    pub played: Score,
    /// The move is the engine's best move.
    pub played_best: bool,
    /// The opponent's previous move was a Mistake or worse.
    pub after_opponent_error: bool,
}

/// Expected points below which a side is losing, and from which it is winning. Ours:
/// Chess.com's thresholds depend on the rating and are not published.
const LOSING: f64 = 0.30;
const WINNING: f64 = 0.70;
/// Expected points the second line must give up for the best move to be Great.
const GREAT_GAP: f64 = 0.10;
/// Expected points a move must give up to miss a win the opponent handed over (a Mistake).
const MISS_LOSS: f64 = 0.10;

/// Classifies a move by the expected points it lost against the best line.
pub fn classify(facts: &MoveFacts) -> MoveClass {
    let points = |score: Score| score.expected_points(facts.mover);
    let loss = (points(facts.best) - points(facts.played)).max(0.0);
    let class = if facts.played_best {
        MoveClass::Best
    } else {
        class_for_loss(loss)
    };
    // Miss: the opponent's error had handed over a win, and this move gives it back.
    if facts.after_opponent_error && points(facts.best) >= WINNING && loss >= MISS_LOSS {
        return MoveClass::Miss;
    }
    // Great: the only move that keeps a better outcome (losing → level, level → winning).
    let only_good_move = facts.second.is_some_and(|second| {
        let (best, second) = (points(facts.best), points(second));
        best - second >= GREAT_GAP && outcome(best) > outcome(second)
    });
    if class == MoveClass::Best && only_good_move {
        MoveClass::Great
    } else {
        class
    }
}

fn class_for_loss(loss: f64) -> MoveClass {
    // Chess.com prints losses with two decimals: below 0.005 reads 0.00, the Best range.
    [
        (0.005, MoveClass::Best),
        (0.02, MoveClass::Excellent),
        (0.05, MoveClass::Good),
        (0.10, MoveClass::Inaccuracy),
        (0.20, MoveClass::Mistake),
    ]
    .into_iter()
    .find(|&(cut, _)| loss < cut)
    .map_or(MoveClass::Blunder, |(_, class)| class)
}

/// 0 losing, 1 level, 2 winning.
fn outcome(points: f64) -> u8 {
    u8::from(points >= LOSING) + u8::from(points >= WINNING)
}

/// From White's point of view: `+0.35`, `#3` (White mates), `#-2` (Black mates),
/// `1-0` / `0-1` once a side is checkmated.
impl std::fmt::Display for Score {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            Score::Cp(cp) if cp > 0 => write!(f, "+{:.2}", f64::from(cp) / 100.0),
            Score::Cp(cp) => write!(f, "{:.2}", f64::from(cp) / 100.0),
            Score::Mate(0) => f.write_str("0-1"),
            Score::Mate(n) => write!(f, "#{n}"),
            Score::MateGiven => f.write_str("1-0"),
        }
    }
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

/// One evaluated position of the main line and the judgment of the move that reached it.
#[derive(Clone, Debug, PartialEq)]
pub struct MoveReview {
    pub node: NodeId,
    /// From White's point of view.
    pub score: Score,
    /// The engine's best move from this position, in UCI.
    pub best_move: Option<String>,
    /// `None` at the root and for good moves.
    pub judgment: Option<Judgment>,
}

#[cfg(target_arch = "wasm32")]
#[derive(Debug, PartialEq, Eq)]
pub enum AnalysisError {
    Engine(crate::engine::EngineError),
    /// The engine answered without any line for this position.
    NoLine(NodeId),
}

/// Evaluates the root and every main-line position, one engine line each, and judges each move.
#[cfg(target_arch = "wasm32")]
pub async fn analyse_game(
    engine: &mut crate::engine::Engine,
    tree: &crate::move_tree::MoveTree,
    depth: u32,
) -> Result<Vec<MoveReview>, AnalysisError> {
    use shakmaty::Position;

    let mut reviews: Vec<MoveReview> = Vec::new();
    for node in std::iter::once(tree.root()).chain(tree.mainline()) {
        let analysis = engine
            .analyse(&tree.fen(node), depth, 1)
            .await
            .map_err(AnalysisError::Engine)?;
        let line = analysis.lines.first().ok_or(AnalysisError::NoLine(node))?;
        let score = Score::from_engine(line.score.clone(), tree.position(node).turn());
        // The mover is the side to move in the parent position.
        let judgment = tree
            .parent(node)
            .zip(reviews.last())
            .and_then(|(parent, prev)| judge(prev.score, score, tree.position(parent).turn()));
        reviews.push(MoveReview {
            node,
            score,
            best_move: analysis.best_move,
            judgment,
        });
    }
    Ok(reviews)
}
