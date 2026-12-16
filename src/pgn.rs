//! PGN import: the main line of the first game, as a [`MoveTree`].

use std::ops::ControlFlow;

use pgn_reader::{Reader, SanPlus, Visitor};

use crate::move_tree::{MoveTree, NodeId};

#[derive(Debug, PartialEq, Eq)]
pub enum PgnError {
    /// The input holds no game.
    NoGame,
}

pub fn import(pgn: &str) -> Result<MoveTree, PgnError> {
    let mut reader = Reader::new(pgn.as_bytes());
    reader
        .read_game(&mut Importer)
        .unwrap()
        .ok_or(PgnError::NoGame)
}

struct Importer;

impl Visitor for Importer {
    type Tags = ();
    type Movetext = (MoveTree, NodeId);
    type Output = MoveTree;

    fn begin_tags(&mut self) -> ControlFlow<Self::Output, Self::Tags> {
        ControlFlow::Continue(())
    }

    fn begin_movetext(&mut self, _tags: ()) -> ControlFlow<Self::Output, Self::Movetext> {
        let tree = MoveTree::new();
        let root = tree.root();
        ControlFlow::Continue((tree, root))
    }

    fn san(
        &mut self,
        (tree, node): &mut Self::Movetext,
        san_plus: SanPlus,
    ) -> ControlFlow<Self::Output> {
        *node = tree.play_san(*node, &san_plus.san).unwrap();
        ControlFlow::Continue(())
    }

    fn end_game(&mut self, (tree, _): Self::Movetext) -> Self::Output {
        tree
    }
}
