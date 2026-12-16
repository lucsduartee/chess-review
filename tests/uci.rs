use chess_review::uci::{Info, Score, UciEvent, parse_line};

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
