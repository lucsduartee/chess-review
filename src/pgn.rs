//! PGN import: the main line of the first game, as a [`MoveTree`].

use std::ops::ControlFlow;

use pgn_reader::{RawTag, Reader, SanPlus, Visitor};

use crate::move_tree::{MoveTree, NodeId};

#[derive(Debug, PartialEq, Eq)]
pub enum PgnError {
    /// The input holds no game.
    NoGame,
    /// The move at `ply` (1 = White's first move) is not legal in its position.
    IllegalMove { ply: usize, san: String },
    /// The text is not valid PGN.
    Syntax(String),
    /// The game starts from a `FEN` tag; only the standard start is supported.
    CustomStart,
}

pub fn import(pgn: &str) -> Result<MoveTree, PgnError> {
    let mut reader = Reader::new(pgn.as_bytes());
    reader
        .read_game(&mut Importer)
        .map_err(|err| PgnError::Syntax(err.to_string()))?
        .ok_or(PgnError::NoGame)?
}

struct Importer;

impl Visitor for Importer {
    type Tags = ();
    type Movetext = (MoveTree, NodeId);
    type Output = Result<MoveTree, PgnError>;

    fn begin_tags(&mut self) -> ControlFlow<Self::Output, Self::Tags> {
        ControlFlow::Continue(())
    }

    fn tag(
        &mut self,
        _tags: &mut (),
        name: &[u8],
        _value: RawTag<'_>,
    ) -> ControlFlow<Self::Output> {
        if name == b"FEN" {
            return ControlFlow::Break(Err(PgnError::CustomStart));
        }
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
        match tree.play_san(*node, &san_plus.san) {
            Ok(next) => {
                *node = next;
                ControlFlow::Continue(())
            }
            Err(_) => ControlFlow::Break(Err(PgnError::IllegalMove {
                ply: tree.mainline().len() + 1,
                san: san_plus.to_string(),
            })),
        }
    }

    fn end_game(&mut self, (tree, _): Self::Movetext) -> Self::Output {
        Ok(tree)
    }
}
