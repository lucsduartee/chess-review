use chess_review::move_tree::MoveTree;

#[test]
fn a_legal_move_leads_to_the_new_position() {
    let mut tree = MoveTree::new();

    let node = tree.play(tree.root(), "e2e4").unwrap();

    assert_eq!(
        tree.fen(node),
        "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 0 1"
    );
}
