use chess_review::chesscom::{self, ChessComError, Month};

#[test]
fn a_username_is_trimmed_and_lowercased() {
    assert_eq!(
        chesscom::username("  LucasDuarteee \n"),
        Ok("lucasduarteee".to_string())
    );
}

#[test]
fn a_username_outside_the_allowed_shape_is_rejected() {
    for input in [
        "",
        "ab",
        "../admin",
        "a/b/c",
        "lucas duarte",
        "x".repeat(26).as_str(),
        "ação",
    ] {
        assert_eq!(
            chesscom::username(input),
            Err(ChessComError::InvalidUsername),
            "{input:?}"
        );
    }
}

const ARCHIVES: &str = include_str!("fixtures/chesscom/pub/player/lucasduarteee/games/archives");

#[test]
fn months_come_from_the_archives_newest_first() {
    let months = chesscom::months(ARCHIVES).unwrap();

    assert_eq!(months.len(), 45);
    assert_eq!(
        months[0],
        Month {
            year: 2026,
            month: 12
        }
    );
    assert!(months[0] > months[1]);
}

#[test]
fn an_empty_archive_list_has_no_months() {
    assert_eq!(chesscom::months(r#"{"archives":[]}"#), Ok(vec![]));
}

#[test]
fn an_archive_url_without_a_year_and_month_is_rejected() {
    for url in [
        "https://api.chess.com/pub/player/x/games/2026/13",
        "https://api.chess.com/pub/player/x/games/26/12",
        "https://api.chess.com/pub/player/x/games/../12",
    ] {
        let json = format!(r#"{{"archives":["{url}"]}}"#);
        assert_eq!(
            chesscom::months(&json),
            Err(ChessComError::BadArchive),
            "{url}"
        );
    }
}

#[test]
fn malformed_json_is_an_error() {
    assert!(matches!(chesscom::months("{"), Err(ChessComError::Json(_))));
}

#[test]
fn paths_follow_the_pubapi() {
    let month = Month {
        year: 2026,
        month: 3,
    };

    assert_eq!(
        chesscom::archives_path("lucasduarteee"),
        "/pub/player/lucasduarteee/games/archives"
    );
    assert_eq!(
        chesscom::month_path("lucasduarteee", month),
        "/pub/player/lucasduarteee/games/2026/03"
    );
}

const MONTH: &str = include_str!("fixtures/chesscom/pub/player/lucasduarteee/games/2026/12");

#[test]
fn games_of_a_month_are_listed_newest_first() {
    let games = chesscom::games(MONTH).unwrap();

    assert_eq!(games.len(), 15);
    assert!(games[0].end_time > games[1].end_time);
    assert_eq!(games[0].white.username, "lucasduarteee");
    assert_eq!(games[0].black.username, "Opponent14");
    assert_eq!(games[0].white.rating, 599);
    assert_eq!(games[0].time_class, "rapid");
    assert!(games[0].pgn.starts_with("[Event "));
}

#[test]
fn games_of_other_variants_are_left_out() {
    let json = r#"{"games":[
        {"rules":"chess960","end_time":2,"time_class":"blitz","pgn":"",
         "white":{"username":"a","rating":1,"result":"win"},"black":{"username":"b","rating":1,"result":"resigned"}},
        {"rules":"chess","end_time":1,"time_class":"blitz","pgn":"",
         "white":{"username":"a","rating":1,"result":"win"},"black":{"username":"b","rating":1,"result":"resigned"}}
    ]}"#;

    let games = chesscom::games(json).unwrap();

    assert_eq!(games.len(), 1);
    assert_eq!(games[0].end_time, 1);
}

fn game_with(white_result: &str, black_result: &str, pgn: &str) -> chesscom::GameSummary {
    let json = format!(
        r#"{{"games":[{{"rules":"chess","end_time":1,"time_class":"blitz","pgn":{pgn:?},
        "white":{{"username":"a","rating":1,"result":"{white_result}"}},
        "black":{{"username":"b","rating":1,"result":"{black_result}"}}}}]}}"#
    );
    chesscom::games(&json).unwrap().remove(0)
}

#[test]
fn the_result_follows_the_side_that_won() {
    assert_eq!(game_with("win", "checkmated", "").result(), "1-0");
    assert_eq!(game_with("timeout", "win", "").result(), "0-1");
    for draw in [
        "agreed",
        "repetition",
        "stalemate",
        "insufficient",
        "50move",
        "timevsinsufficient",
    ] {
        assert_eq!(game_with(draw, draw, "").result(), "½-½", "{draw}");
    }
}

#[test]
fn opening_a_game_imports_its_moves() {
    let game = chesscom::games(MONTH).unwrap().remove(0);

    let tree = chesscom::open(&game).unwrap();

    assert_eq!(tree.san(tree.mainline()[0]), Some("e4"));
}

#[test]
fn a_game_with_broken_pgn_does_not_open() {
    assert!(chesscom::open(&game_with("win", "resigned", "1. e4 e5 2. Ke3 *")).is_err());
}

#[test]
fn a_game_missing_optional_fields_does_not_hide_the_others() {
    let json = r#"{"games":[
        {"end_time":2,"white":{"username":"a"},"black":{"username":"b"}},
        {"rules":"chess","end_time":1,"time_class":"blitz","pgn":"1. e4 *",
         "white":{"username":"a","rating":1,"result":"win"},"black":{"username":"b","rating":1,"result":"resigned"}}
    ]}"#;

    let games = chesscom::games(json).unwrap();

    assert_eq!(games.len(), 1);
    assert_eq!(games[0].end_time, 1);
}

#[test]
fn the_searched_user_has_a_side_matched_ignoring_case() {
    use shakmaty::Color;
    let game = game_with("win", "resigned", "");
    assert_eq!(game.side_of("a"), Some(Color::White));
    assert_eq!(game.side_of("B"), Some(Color::Black));
    assert_eq!(game.side_of("c"), None);
}

#[test]
fn the_outcome_is_seen_from_one_side() {
    use chesscom::Outcome;
    use shakmaty::Color;
    let white_won = game_with("win", "resigned", "");
    assert_eq!(white_won.outcome(Color::White), Outcome::Win);
    assert_eq!(white_won.outcome(Color::Black), Outcome::Loss);
    let black_won = game_with("timeout", "win", "");
    assert_eq!(black_won.outcome(Color::Black), Outcome::Win);
    assert_eq!(black_won.outcome(Color::White), Outcome::Loss);
    let drawn = game_with("agreed", "agreed", "");
    assert_eq!(drawn.outcome(Color::White), Outcome::Draw);
    assert_eq!(drawn.outcome(Color::Black), Outcome::Draw);
}
