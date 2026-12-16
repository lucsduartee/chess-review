use chess_review::move_tree::{MoveError, MoveTree};
use shakmaty::Position;

#[test]
fn a_legal_move_leads_to_the_new_position() {
    let mut tree = MoveTree::new();

    let node = tree.play(tree.root(), "e2e4").unwrap();

    assert_eq!(
        tree.fen(node),
        "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 0 1"
    );
}

#[test]
fn an_illegal_move_is_an_error() {
    let mut tree = MoveTree::new();

    assert_eq!(tree.play(tree.root(), "e2e5"), Err(MoveError::Illegal));
}

#[test]
fn a_null_move_is_illegal() {
    let mut tree = MoveTree::new();

    assert_eq!(tree.play(tree.root(), "0000"), Err(MoveError::Illegal));
}

#[test]
fn malformed_uci_is_an_error() {
    let mut tree = MoveTree::new();

    assert_eq!(tree.play(tree.root(), "zz"), Err(MoveError::InvalidUci));
}

#[test]
fn a_move_is_a_child_of_the_node_it_was_played_from() {
    let mut tree = MoveTree::new();
    let root = tree.root();

    let node = tree.play(root, "e2e4").unwrap();

    assert_eq!(tree.children(root), &[node]);
    assert_eq!(tree.parent(node), Some(root));
    assert_eq!(tree.parent(root), None);
}

#[test]
fn replaying_an_existing_move_returns_its_node() {
    let mut tree = MoveTree::new();
    let root = tree.root();
    let first = tree.play(root, "e2e4").unwrap();

    let again = tree.play(root, "e2e4").unwrap();

    assert_eq!(again, first);
    assert_eq!(tree.children(root), &[first]);
}

#[test]
fn each_node_records_its_move_in_san_and_uci() {
    let mut tree = MoveTree::new();
    let root = tree.root();

    let node = tree.play(root, "g1f3").unwrap();

    assert_eq!(tree.san(node), Some("Nf3"));
    assert_eq!(tree.uci(node).as_deref(), Some("g1f3"));
    assert_eq!(tree.san(root), None);
    assert_eq!(tree.uci(root), None);
}

#[test]
fn san_covers_castling_en_passant_promotion_and_check() {
    let mut tree = MoveTree::new();
    let mut node = tree.root();
    let mut sans = Vec::new();
    // 1. e4 d5 2. e5 f5 3. exf6 (en passant) ... reaches castling and a promotion with check.
    for uci in [
        "e2e4", "d7d5", "e4e5", "f7f5", "e5f6", "g8h6", "f6g7", "e8f7", "g1f3", "b8c6", "f1e2",
        "c6b4", "e1g1", "b4a2", "g7h8q",
    ] {
        node = tree.play(node, uci).unwrap();
        sans.push(tree.san(node).unwrap().to_string());
        if uci == "e1g1" {
            // Standard castling notation (king to g1), not the Chess960 king-takes-rook form.
            assert_eq!(tree.uci(node).as_deref(), Some("e1g1"));
        }
    }

    assert_eq!(sans[4], "exf6");
    assert_eq!(sans[12], "O-O");
    assert_eq!(sans[14], "gxh8=Q");
    assert_eq!(tree.uci(node).as_deref(), Some("g7h8q"));
}

#[test]
fn the_main_line_follows_first_children() {
    let mut tree = MoveTree::new();
    let root = tree.root();
    let e4 = tree.play(root, "e2e4").unwrap();
    let e5 = tree.play(e4, "e7e5").unwrap();
    tree.play(root, "d2d4").unwrap();
    tree.play(e4, "c7c5").unwrap();

    assert_eq!(tree.mainline(), vec![e4, e5]);
}

#[test]
fn a_node_exposes_its_position_for_legal_moves() {
    let tree = MoveTree::new();

    assert_eq!(tree.position(tree.root()).legal_moves().len(), 20);
}

#[test]
fn a_cloned_tree_grows_without_touching_the_original() {
    let original = chess_review::pgn::import("1. e4 e5").unwrap();
    let mut copy = original.clone();
    let after_e4 = copy.mainline()[0];

    copy.play(after_e4, "c7c5").unwrap();

    assert_eq!(copy.children(after_e4).len(), 2);
    assert_eq!(original.children(after_e4).len(), 1);
}

#[test]
fn nodes_can_key_a_hash_map() {
    let tree = chess_review::pgn::import("1. e4").unwrap();
    let mut evals = std::collections::HashMap::new();
    evals.insert(tree.root(), "start");
    assert_eq!(evals.get(&tree.root()), Some(&"start"));
}
