use chess_review::move_tree::{MoveError, MoveTree};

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
