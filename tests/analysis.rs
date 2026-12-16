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

#[test]
fn allowing_a_forced_mate_is_judged_by_how_bad_the_position_already_was() {
    use Judgment::{Blunder, Inaccuracy, Mistake};
    // White moves and Black now mates in 2; the cut uses White's evaluation before the move.
    let cases = [
        (50, Blunder),
        (-700, Blunder),
        (-701, Mistake),
        (-999, Mistake),
        (-1000, Inaccuracy),
    ];
    for (before, judgment) in cases {
        assert_eq!(
            analysis::judge(Score::Cp(before), Score::Mate(-2), White),
            Some(judgment),
            "{before}"
        );
    }
    // Black moves and White now mates in 2 (scores stay from White's point of view).
    assert_eq!(
        analysis::judge(Score::Cp(-50), Score::Mate(2), Black),
        Some(Blunder)
    );
    // The mover is checkmated at once.
    assert_eq!(
        analysis::judge(Score::Cp(0), Score::Mate(0), White),
        Some(Blunder)
    );
    assert_eq!(
        analysis::judge(Score::Cp(0), Score::MateGiven, Black),
        Some(Blunder)
    );
}

#[test]
fn losing_a_forced_mate_is_judged_by_what_is_left() {
    use Judgment::{Blunder, Inaccuracy, Mistake};
    // White had mate in 3; the cut uses White's evaluation after the move.
    let cases = [
        (500, Blunder),
        (700, Blunder),
        (701, Mistake),
        (999, Mistake),
        (1000, Inaccuracy),
    ];
    for (after, judgment) in cases {
        assert_eq!(
            analysis::judge(Score::Mate(3), Score::Cp(after), White),
            Some(judgment),
            "{after}"
        );
    }
    assert_eq!(
        analysis::judge(Score::Mate(3), Score::Mate(-2), White),
        Some(Blunder)
    );
    assert_eq!(
        analysis::judge(Score::Mate(3), Score::Mate(0), White),
        Some(Blunder)
    );
    // Black had mate in 3 and lets it go.
    assert_eq!(
        analysis::judge(Score::Mate(-3), Score::Cp(-500), Black),
        Some(Blunder)
    );
}

#[test]
fn other_mate_transitions_are_not_judged() {
    // A longer mate for the same side, a mate that gets shorter, and delivering mate.
    assert_eq!(analysis::judge(Score::Mate(3), Score::Mate(5), White), None);
    assert_eq!(
        analysis::judge(Score::Mate(-3), Score::Mate(-1), White),
        None
    );
    assert_eq!(
        analysis::judge(Score::Mate(1), Score::MateGiven, White),
        None
    );
    assert_eq!(
        analysis::judge(Score::Cp(200), Score::MateGiven, White),
        None
    );
    assert_eq!(
        analysis::judge(Score::Mate(-1), Score::Mate(0), Black),
        None
    );
}

#[test]
fn judgments_and_scores_have_short_labels() {
    assert_eq!(Judgment::Inaccuracy.glyph(), "?!");
    assert_eq!(Judgment::Mistake.glyph(), "?");
    assert_eq!(Judgment::Blunder.glyph(), "??");
    assert_eq!(Score::Cp(35).to_string(), "+0.35");
    assert_eq!(Score::Cp(-120).to_string(), "-1.20");
    assert_eq!(Score::Cp(0).to_string(), "0.00");
    assert_eq!(Score::Mate(3).to_string(), "#3");
    assert_eq!(Score::Mate(-2).to_string(), "#-2");
    assert_eq!(Score::MateGiven.to_string(), "1-0");
    assert_eq!(Score::Mate(0).to_string(), "0-1");
}

#[test]
fn mate_cuts_mirror_for_black() {
    use Judgment::{Blunder, Inaccuracy, Mistake};
    // Black moves; scores are from White's point of view, so Black's cp is the negation.
    for (black_before, judgment) in [(-700, Blunder), (-701, Mistake), (-1000, Inaccuracy)] {
        assert_eq!(
            analysis::judge(Score::Cp(-black_before), Score::Mate(2), Black),
            Some(judgment),
            "{black_before}"
        );
    }
    for (black_after, judgment) in [(700, Blunder), (701, Mistake), (1000, Inaccuracy)] {
        assert_eq!(
            analysis::judge(Score::Mate(-3), Score::Cp(-black_after), Black),
            Some(judgment),
            "{black_after}"
        );
    }
    // Black had mate and walks into being mated.
    assert_eq!(
        analysis::judge(Score::Mate(-3), Score::MateGiven, Black),
        Some(Blunder)
    );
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
    assert!(close(Score::Cp(100).expected_points(White), 0.5910258971916128));
    assert!(close(Score::Cp(100).expected_points(Black), 0.4089741028083872));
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
        assert_eq!(analysis::classify(&facts(White, Score::Cp(cp))), class, "White {cp}");
        assert_eq!(analysis::classify(&facts(Black, Score::Cp(-cp))), class, "Black {cp}");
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

fn after_error(mover: shakmaty::Color, best: Score, played: Score, erred: bool) -> analysis::MoveClass {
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
    assert_eq!(after_error(Black, Score::Cp(-300), Score::Cp(0), true), Miss);
    assert_eq!(after_error(White, Score::Cp(300), Score::Cp(0), false), Blunder);
    assert_eq!(after_error(White, Score::Cp(200), Score::Cp(-100), true), Blunder);
    assert_eq!(after_error(White, Score::Cp(300), Score::Cp(250), true), Good);
}

#[test]
fn each_class_has_a_symbol_a_name_and_an_error_severity() {
    use analysis::MoveClass::*;
    let table = [
        (Great, "!", "Ótimo", None),
        (Best, "★", "Melhor", None),
        (Excellent, "✓✓", "Excelente", None),
        (Good, "✓", "Bom", None),
        (Inaccuracy, "?!", "Imprecisão", Some(Judgment::Inaccuracy)),
        (Mistake, "?", "Erro", Some(Judgment::Mistake)),
        (Blunder, "??", "Erro grave", Some(Judgment::Blunder)),
        (Miss, "✕", "Oportunidade perdida", Some(Judgment::Mistake)),
    ];
    for (class, symbol, name, judgment) in table {
        assert_eq!((class.symbol(), class.name(), class.judgment()), (symbol, name, judgment));
    }
}
