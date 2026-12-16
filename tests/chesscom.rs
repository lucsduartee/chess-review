use chess_review::chesscom::{self, ChessComError};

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
