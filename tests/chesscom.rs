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
