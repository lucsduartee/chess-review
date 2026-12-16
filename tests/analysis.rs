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
fn winning_chances_at_the_cp_ceiling() {
    // 2 / (1 + e^(-0.00368208 * 1000)) - 1
    assert!(close(
        analysis::winning_chances(1000),
        0.950_894_872_682_864_5
    ));
    assert!(close(
        analysis::winning_chances(-1000),
        -0.950_894_872_682_864_5
    ));
}

#[test]
fn expected_points_give_each_side_its_share_of_the_result() {
    assert!(close(
        Score::Cp(100).expected_points(White),
        0.5910258971916128
    ));
    assert!(close(
        Score::Cp(100).expected_points(Black),
        0.4089741028083872
    ));
    assert_eq!(Score::Cp(0).expected_points(Black), 0.5);
    assert_eq!(Score::Mate(3).expected_points(White), 1.0);
    assert_eq!(Score::Mate(3).expected_points(Black), 0.0);
    assert_eq!(Score::Mate(-2).expected_points(White), 0.0);
    assert_eq!(Score::MateGiven.expected_points(White), 1.0);
    assert_eq!(Score::MateGiven.expected_points(Black), 0.0);
    assert_eq!(Score::Mate(0).expected_points(White), 0.0);
    assert_eq!(Score::Mate(0).expected_points(Black), 1.0);
}

fn facts(mover: shakmaty::Color, played: Score) -> analysis::MoveFacts {
    analysis::MoveFacts {
        mover,
        best: Score::Cp(0),
        second: None,
        played,
        played_best: false,
        after_opponent_error: false,
    }
}

#[test]
fn the_expected_points_lost_pick_the_class() {
    use analysis::MoveClass::*;
    // Losses against a level best line, from Python: -5 → .0046, -6 → .0055, -21 → .0193,
    // -22 → .0202, -54 → .0495, -55 → .0505, -110 → .0999, -111 → .1008, -230 → .1999, -231 → .2007.
    let cases = [
        (-5, Best),
        (-6, Excellent),
        (-21, Excellent),
        (-22, Good),
        (-54, Good),
        (-55, Inaccuracy),
        (-110, Inaccuracy),
        (-111, Mistake),
        (-230, Mistake),
        (-231, Blunder),
    ];
    for (cp, class) in cases {
        assert_eq!(
            analysis::classify(&facts(White, Score::Cp(cp))),
            class,
            "White {cp}"
        );
        assert_eq!(
            analysis::classify(&facts(Black, Score::Cp(-cp))),
            class,
            "Black {cp}"
        );
    }
}

#[test]
fn the_engines_own_move_is_best_even_when_the_next_search_sees_less() {
    let played_best = analysis::MoveFacts {
        played_best: true,
        ..facts(White, Score::Cp(-100))
    };
    assert_eq!(analysis::classify(&played_best), analysis::MoveClass::Best);
}

fn best_move(mover: shakmaty::Color, best: i32, second: Option<i32>) -> analysis::MoveClass {
    analysis::classify(&analysis::MoveFacts {
        mover,
        best: Score::Cp(best),
        second: second.map(Score::Cp),
        played: Score::Cp(best),
        played_best: true,
        after_opponent_error: false,
    })
}

#[test]
fn a_best_move_that_alone_keeps_a_better_outcome_is_great() {
    use analysis::MoveClass::{Best, Great};
    // Expected points (Python): 0 → .50 level vs -231 → .2993 losing; 300 → .7511 winning
    // vs 100 → .591 level; 600 → .9011 vs 300 → .7511 both winning; 240 → .7076 winning
    // vs 200 → .6762 level, only .0314 apart.
    assert_eq!(best_move(White, 0, Some(-231)), Great);
    assert_eq!(best_move(White, 300, Some(100)), Great);
    assert_eq!(best_move(Black, -300, Some(-100)), Great);
    assert_eq!(best_move(White, 600, Some(300)), Best);
    assert_eq!(best_move(White, 240, Some(200)), Best);
    assert_eq!(best_move(White, 0, None), Best);
}

fn after_error(
    mover: shakmaty::Color,
    best: Score,
    played: Score,
    erred: bool,
) -> analysis::MoveClass {
    analysis::classify(&analysis::MoveFacts {
        mover,
        best,
        second: None,
        played,
        played_best: false,
        after_opponent_error: erred,
    })
}

#[test]
fn letting_a_winning_chance_go_after_the_opponents_error_is_a_miss() {
    use analysis::MoveClass::{Blunder, Good, Miss};
    // Expected points (Python): 300 → .7511 vs 0 → .50 loses .2511; 200 → .6762 is not
    // winning; 300 vs 250 loses only .0362.
    assert_eq!(after_error(White, Score::Mate(1), Score::Cp(0), true), Miss);
    assert_eq!(after_error(White, Score::Cp(300), Score::Cp(0), true), Miss);
    assert_eq!(
        after_error(Black, Score::Cp(-300), Score::Cp(0), true),
        Miss
    );
    assert_eq!(
        after_error(White, Score::Cp(300), Score::Cp(0), false),
        Blunder
    );
    assert_eq!(
        after_error(White, Score::Cp(200), Score::Cp(-100), true),
        Blunder
    );
    assert_eq!(
        after_error(White, Score::Cp(300), Score::Cp(250), true),
        Good
    );
}

#[test]
fn each_class_has_a_symbol_and_a_name() {
    use analysis::MoveClass::*;
    let table = [
        (Great, "!", "Ótimo"),
        (Best, "★", "Melhor"),
        (Excellent, "✓✓", "Excelente"),
        (Good, "✓", "Bom"),
        (Inaccuracy, "?!", "Imprecisão"),
        (Mistake, "?", "Erro"),
        (Blunder, "??", "Erro grave"),
        (Miss, "✕", "Oportunidade perdida"),
    ];
    for (class, symbol, name) in table {
        assert_eq!((class.symbol(), class.name()), (symbol, name));
    }
}

#[test]
fn the_engines_own_move_is_never_a_miss() {
    let own_move = analysis::MoveFacts {
        mover: White,
        best: Score::Cp(300),
        second: None,
        played: Score::Cp(0),
        played_best: true,
        after_opponent_error: true,
    };
    assert_eq!(analysis::classify(&own_move), analysis::MoveClass::Best);
}

#[test]
fn only_the_engines_own_move_can_be_great() {
    // -4 loses .0037 (Python): Best by the cut, but not the move the engine chose.
    let close_second = analysis::MoveFacts {
        mover: White,
        best: Score::Cp(0),
        second: Some(Score::Cp(-231)),
        played: Score::Cp(-4),
        played_best: false,
        after_opponent_error: false,
    };
    assert_eq!(analysis::classify(&close_second), analysis::MoveClass::Best);
}

#[test]
fn the_error_severity_follows_the_points_lost_even_for_a_miss() {
    use Judgment::{Blunder, Mistake};
    let facts = |best, played, played_best| analysis::MoveFacts {
        mover: White,
        best,
        second: None,
        played,
        played_best,
        after_opponent_error: true,
    };
    // A mate given back loses .5; 300 → 100 loses .16 (Python).
    assert_eq!(
        analysis::severity(&facts(Score::Mate(1), Score::Cp(0), false)),
        Some(Blunder)
    );
    assert_eq!(
        analysis::severity(&facts(Score::Cp(300), Score::Cp(100), false)),
        Some(Mistake)
    );
    assert_eq!(
        analysis::severity(&facts(Score::Cp(300), Score::Cp(0), true)),
        None
    );
    assert_eq!(
        analysis::severity(&facts(Score::Cp(0), Score::Cp(-10), false)),
        None
    );
}

#[test]
fn scores_have_short_labels() {
    assert_eq!(Score::Cp(35).to_string(), "+0.35");
    assert_eq!(Score::Cp(-120).to_string(), "-1.20");
    assert_eq!(Score::Cp(0).to_string(), "0.00");
    assert_eq!(Score::Mate(3).to_string(), "#3");
    assert_eq!(Score::Mate(-2).to_string(), "#-2");
    assert_eq!(Score::MateGiven.to_string(), "1-0");
    assert_eq!(Score::Mate(0).to_string(), "0-1");
}
