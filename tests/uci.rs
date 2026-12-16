use chess_review::uci::{Bound, Info, Score, UciEvent, parse_line};

fn moves(list: &[&str]) -> Vec<String> {
    list.iter().map(|m| m.to_string()).collect()
}

#[test]
fn parses_an_info_line_with_a_centipawn_score() {
    let event = parse_line(
        "info depth 10 seldepth 12 multipv 1 score cp 35 nodes 1000 nps 50000 pv e2e4 e7e5 g1f3",
    );

    assert_eq!(
        event,
        UciEvent::Info(Info {
            depth: Some(10),
            multipv: 1,
            score: Some(Score::Centipawns(35)),
            bound: None,
            pv: moves(&["e2e4", "e7e5", "g1f3"]),
        })
    );
}

#[test]
fn parses_a_mate_score_for_the_side_being_mated() {
    let event = parse_line("info depth 5 multipv 1 score mate -2 pv h7h6 a1a8");

    let UciEvent::Info(info) = event else {
        panic!("expected an info event, got {event:?}");
    };
    assert_eq!(info.score, Some(Score::Mate(-2)));
}

#[test]
fn reads_the_line_number_of_a_multipv_info() {
    let event = parse_line("info depth 9 multipv 2 score cp -15 pv d2d4");

    let UciEvent::Info(info) = event else {
        panic!("expected an info event, got {event:?}");
    };
    assert_eq!(info.multipv, 2);
}

#[test]
fn marks_a_lowerbound_score_as_not_exact() {
    let event = parse_line("info depth 8 multipv 1 score cp 40 lowerbound nodes 10 pv e2e4");

    let UciEvent::Info(info) = event else {
        panic!("expected an info event, got {event:?}");
    };
    assert_eq!(info.score, Some(Score::Centipawns(40)));
    assert_eq!(info.bound, Some(Bound::Lower));
}

#[test]
fn keeps_an_info_without_score_or_pv_empty() {
    let event = parse_line("info depth 1 currmove e2e4 currmovenumber 1");

    let UciEvent::Info(info) = event else {
        panic!("expected an info event, got {event:?}");
    };
    assert_eq!(info.score, None);
    assert!(info.pv.is_empty());
}

#[test]
fn treats_an_info_string_as_other() {
    assert_eq!(
        parse_line("info string NNUE evaluation using nn-37f18f62d772.nnue enabled"),
        UciEvent::Other
    );
}

#[test]
fn parses_a_bestmove_with_ponder() {
    assert_eq!(
        parse_line("bestmove e2e4 ponder e7e5"),
        UciEvent::BestMove {
            mv: Some("e2e4".to_string()),
            ponder: Some("e7e5".to_string()),
        }
    );
}

#[test]
fn reads_bestmove_none_as_no_move() {
    assert_eq!(
        parse_line("bestmove (none)"),
        UciEvent::BestMove {
            mv: None,
            ponder: None,
        }
    );
}

#[test]
fn recognizes_the_handshake_replies() {
    assert_eq!(parse_line("uciok"), UciEvent::UciOk);
    assert_eq!(parse_line("readyok"), UciEvent::ReadyOk);
}
