use chess_review::analysis::{self, Judgment, Score};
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

#[test]
fn a_drop_in_winning_chances_is_judged_for_the_side_that_moved() {
    // Drops computed independently: 0 → -50 is 0.0918, -60 is 0.1100, -110 is 0.1998,
    // -120 is 0.2174, -160 is 0.2862, -170 is 0.3031.
    let cases = [
        (-50, None),
        (-60, Some(Judgment::Inaccuracy)),
        (-110, Some(Judgment::Inaccuracy)),
        (-120, Some(Judgment::Mistake)),
        (-160, Some(Judgment::Mistake)),
        (-170, Some(Judgment::Blunder)),
    ];
    for (after, judgment) in cases {
        assert_eq!(
            analysis::judge(Score::Cp(0), Score::Cp(after), White),
            judgment,
            "White, 0 → {after}"
        );
        assert_eq!(
            analysis::judge(Score::Cp(0), Score::Cp(-after), Black),
            judgment,
            "Black, 0 → {}",
            -after
        );
    }
}

#[test]
fn a_gain_is_never_judged() {
    assert_eq!(analysis::judge(Score::Cp(0), Score::Cp(300), White), None);
    assert_eq!(analysis::judge(Score::Cp(0), Score::Cp(-300), Black), None);
}
