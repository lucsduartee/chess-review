//! Move classification by the Lichess rule, transcribed from
//! lichess-org/lila@347ae4a `modules/tree/src/main/Advice.scala` and
//! lichess-org/scalachess@19e9ef9 `core/src/main/scala/eval.scala`.

/// Winning chances in [-1, 1] for a centipawn score, as scalachess `WinPercent.winningChances`.
pub fn winning_chances(cp: i32) -> f64 {
    const MULTIPLIER: f64 = -0.00368208; // https://github.com/lichess-org/lila/pull/11148
    (2.0 / (1.0 + (MULTIPLIER * f64::from(cp)).exp()) - 1.0).clamp(-1.0, 1.0)
}
