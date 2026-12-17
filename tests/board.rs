use chess_review::board;
use shakmaty::Square;

#[test]
fn squares_are_laid_out_with_white_at_the_bottom() {
    assert_eq!(board::square_xy(Square::A8), (0, 0));
    assert_eq!(board::square_xy(Square::H1), (7, 7));
    assert_eq!(board::square_xy(Square::E4), (4, 4));
}

#[test]
fn both_colors_use_the_filled_glyph() {
    use shakmaty::{Color, Piece, Role};
    let glyph = |color, role| board::piece_glyph(Piece { color, role });
    assert_eq!(glyph(Color::White, Role::King), '♚');
    assert_eq!(glyph(Color::White, Role::Pawn), '♟');
    assert_eq!(glyph(Color::Black, Role::Queen), '♛');
    assert_eq!(glyph(Color::Black, Role::Knight), '♞');
}

#[test]
fn the_eval_bar_gives_white_its_winning_share() {
    use chess_review::analysis::Score;
    assert_eq!(board::white_share(Score::Cp(0)), 0.5);
    assert!((board::white_share(Score::Cp(100)) - 0.5910258971916128).abs() < 1e-9);
    assert!((board::white_share(Score::Cp(-300)) - 0.2488744990616516).abs() < 1e-9);
    assert_eq!(board::white_share(Score::Mate(3)), 1.0);
    assert_eq!(board::white_share(Score::MateGiven), 1.0);
    assert_eq!(board::white_share(Score::Mate(-2)), 0.0);
    assert_eq!(board::white_share(Score::Mate(0)), 0.0);
}

#[test]
fn two_clicks_make_a_uci_move_promoting_to_a_queen() {
    use shakmaty::fen::Fen;
    use shakmaty::{CastlingMode, Chess};
    let position = |fen: &str| -> Chess {
        fen.parse::<Fen>()
            .unwrap()
            .into_position(CastlingMode::Standard)
            .unwrap()
    };
    let start = Chess::default();
    assert_eq!(board::move_uci(&start, Square::E2, Square::E4), "e2e4");
    let pawns = position("k7/4P3/8/8/8/8/3p4/7K w - - 0 1");
    assert_eq!(board::move_uci(&pawns, Square::E7, Square::E8), "e7e8q");
    assert_eq!(board::move_uci(&pawns, Square::D2, Square::D1), "d2d1q");
    // Not a promotion: a pawn that does not reach the last rank.
    assert_eq!(board::move_uci(&pawns, Square::D2, Square::D3), "d2d3");
}

#[test]
fn a_line_is_numbered_from_its_first_move() {
    let tree = chess_review::pgn::import("1. e4 e5 2. Qh5 Nc6").unwrap();
    let main = tree.mainline();
    assert_eq!(board::line_text(&tree, &main[2..]), "2. Qh5 Nc6");
    assert_eq!(board::line_text(&tree, &main[1..]), "1... e5 2. Qh5 Nc6");
    assert_eq!(board::line_text(&tree, &[]), "");
}

#[test]
fn a_capture_names_the_piece_taken_and_its_square() {
    use shakmaty::fen::Fen;
    use shakmaty::{CastlingMode, Chess, Color, Piece, Position, Role};
    let board = |fen: &str| {
        let position: Chess = fen
            .parse::<Fen>()
            .unwrap()
            .into_position(CastlingMode::Standard)
            .unwrap();
        position.board().clone()
    };
    let black_pawn = Piece {
        color: Color::Black,
        role: Role::Pawn,
    };
    // 1. e4 d5 2. exd5
    let before = board("rnbqkbnr/ppp1pppp/8/3p4/4P3/8/PPPP1PPP/RNBQKBNR w KQkq - 0 2");
    let after = board("rnbqkbnr/ppp1pppp/8/3P4/8/8/PPPP1PPP/RNBQKBNR b KQkq - 0 2");
    assert_eq!(
        board::captured(&before, &after, Color::White),
        Some((Square::D5, black_pawn))
    );
    // En passant: exd6 takes the pawn on d5, not on d6.
    let before = board("rnbqkbnr/ppp1pppp/8/3pP3/8/8/PPPP1PPP/RNBQKBNR w KQkq d6 0 3");
    let after = board("rnbqkbnr/ppp1pppp/3P4/8/8/8/PPPP1PPP/RNBQKBNR b KQkq - 0 3");
    assert_eq!(
        board::captured(&before, &after, Color::White),
        Some((Square::D5, black_pawn))
    );
    // A quiet move and castling take nothing.
    let start = board("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
    let e4 = board("rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 0 1");
    assert_eq!(board::captured(&start, &e4, Color::White), None);
    let before = board("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1");
    let after = board("r3k2r/8/8/8/8/8/8/R4RK1 b kq - 1 1");
    assert_eq!(board::captured(&before, &after, Color::White), None);
}

#[test]
fn castling_names_the_rook_it_shifts() {
    use shakmaty::fen::Fen;
    use shakmaty::{CastlingMode, Chess, Color, Position};
    let board = |fen: &str| {
        let position: Chess = fen
            .parse::<Fen>()
            .unwrap()
            .into_position(CastlingMode::Standard)
            .unwrap();
        position.board().clone()
    };
    let before = board("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1");
    // O-O: h1→f1; O-O-O: a1→d1.
    let short = board("r3k2r/8/8/8/8/8/8/R4RK1 b kq - 1 1");
    let long = board("r3k2r/8/8/8/8/8/8/2KR3R b kq - 1 1");
    assert_eq!(
        board::castling_rook(&before, &short, Color::White),
        Some((Square::H1, Square::F1))
    );
    assert_eq!(
        board::castling_rook(&before, &long, Color::White),
        Some((Square::A1, Square::D1))
    );
    // A plain rook move is not castling: the main slide already covers it.
    let rook_move = board("r3k2r/8/8/8/8/8/8/R3K1R1 b Qkq - 1 1");
    assert_eq!(
        board::castling_rook(&before, &rook_move, Color::White),
        None
    );
}

#[test]
fn targets_are_the_legal_destinations_in_standard_uci() {
    use shakmaty::fen::Fen;
    use shakmaty::{CastlingMode, Chess};
    let position = |fen: &str| -> Chess {
        fen.parse::<Fen>()
            .unwrap()
            .into_position(CastlingMode::Standard)
            .unwrap()
    };
    // Castling targets the king's square, never the rook's.
    let castles = position("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1");
    let king = board::targets(&castles, Square::E1);
    assert!(
        king.contains(&Square::G1) && king.contains(&Square::C1),
        "{king:?}"
    );
    assert!(
        !king.contains(&Square::H1) && !king.contains(&Square::A1),
        "{king:?}"
    );
    // En passant lands behind the pawn it takes.
    let en_passant = position("rnbqkbnr/ppp1pppp/8/3pP3/8/8/PPPP1PPP/RNBQKBNR w KQkq d6 0 3");
    assert_eq!(
        board::targets(&en_passant, Square::E5),
        [Square::D6, Square::E6]
    );
    // Four promotions share one square: one target, and the click still makes a queen.
    let promotion = position("8/P6k/8/8/8/8/8/K7 w - - 0 1");
    assert_eq!(board::targets(&promotion, Square::A7), [Square::A8]);
    assert_eq!(board::move_uci(&promotion, Square::A7, Square::A8), "a7a8q");
    // No targets for an empty square or the opponent's piece.
    assert!(board::targets(&promotion, Square::B2).is_empty());
    assert!(board::targets(&promotion, Square::H7).is_empty());
}
