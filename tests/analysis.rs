use chess_review::analysis::{self, Score};
use chess_review::uci;
use shakmaty::Color::{Black, White};

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

#[test]
fn winning_chances_follow_the_lichess_curve() {
    assert!(close(analysis::winning_chances(0), 0.0));
    // 2 / (1 + e^(-0.00368208 * 300)) - 1
    assert!(close(
        analysis::winning_chances(300),
        0.502_251_001_876_696_8
    ));
    assert!(close(
        analysis::winning_chances(-300),
        -0.502_251_001_876_696_8
    ));
    assert!(analysis::winning_chances(100_000) <= 1.0);
    assert!(analysis::winning_chances(-100_000) >= -1.0);
}

#[test]
fn an_engine_score_is_turned_to_whites_point_of_view() {
    use uci::Score::{Centipawns, Mate};

    assert_eq!(Score::from_engine(Centipawns(35), White), Score::Cp(35));
    assert_eq!(Score::from_engine(Centipawns(35), Black), Score::Cp(-35));
    assert_eq!(Score::from_engine(Mate(2), Black), Score::Mate(-2));
    assert_eq!(Score::from_engine(Mate(-3), Black), Score::Mate(3));
    // The side to move is checkmated.
    assert_eq!(Score::from_engine(Mate(0), White), Score::Mate(0));
    assert_eq!(Score::from_engine(Mate(0), Black), Score::MateGiven);
}
