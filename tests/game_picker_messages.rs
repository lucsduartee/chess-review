use chess_review::chesscom::ChessComError;
use chess_review::game_picker::SearchError;
use chess_review::http::HttpError;

#[test]
fn each_search_error_has_a_message_for_the_user() {
    let cases = [
        (
            SearchError::Data(ChessComError::InvalidUsername),
            "Usuário inválido: use de 3 a 25 letras, números, _ ou -",
        ),
        (
            SearchError::Http(HttpError::NotFound),
            "Usuário não encontrado no Chess.com",
        ),
        (
            SearchError::Http(HttpError::Status(429)),
            "Muitas requisições ao Chess.com, tente de novo em instantes",
        ),
        (
            SearchError::Http(HttpError::Status(500)),
            "O Chess.com respondeu com erro 500",
        ),
        (
            SearchError::Http(HttpError::Network("x".into())),
            "Sem conexão com o Chess.com",
        ),
        (
            SearchError::Data(ChessComError::BadArchive),
            "Resposta inesperada do Chess.com",
        ),
        (
            SearchError::NoGames,
            "Nenhuma partida de xadrez padrão encontrada",
        ),
    ];
    for (error, message) in cases {
        assert_eq!(error.to_string(), message, "{error:?}");
    }
}

#[test]
fn moves_are_numbered_by_move_pair() {
    let tree = chess_review::pgn::import("1. e4 c5 2. Nf3 *").unwrap();

    assert_eq!(
        chess_review::game_picker::move_text(&tree),
        "1. e4 c5 2. Nf3"
    );
}

#[test]
fn analysed_moves_carry_their_glyph_and_score() {
    use chess_review::analysis::{MoveClass, MoveReview, Score};

    let tree = chess_review::pgn::import("1. f3 e5 2. g4 Qh4# *").unwrap();
    let scores = [
        Score::Cp(30),
        Score::Cp(-60),
        Score::Cp(-40),
        Score::Mate(-1),
        Score::Mate(0),
    ];
    let classes = [
        None,
        Some(MoveClass::Inaccuracy),
        Some(MoveClass::Best),
        Some(MoveClass::Blunder),
        Some(MoveClass::Best),
    ];
    let nodes = std::iter::once(tree.root()).chain(tree.mainline());
    let reviews: Vec<_> = nodes
        .zip(scores)
        .zip(classes)
        .map(|((node, score), class)| MoveReview {
            node,
            score,
            best_move: None,
            class,
            judgment: class.and_then(MoveClass::judgment),
        })
        .collect();

    assert_eq!(
        chess_review::game_picker::annotated_move_text(&tree, &reviews),
        "1. f3?! -0.60 e5 -0.40 2. g4?? #-1 Qh4# 0-1"
    );
}
