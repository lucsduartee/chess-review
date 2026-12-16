//! A game as a tree of positions: the first child of a node is the main line,
//! the others are variations.

use shakmaty::fen::Fen;
use shakmaty::uci::UciMove;
use shakmaty::{Chess, EnPassantMode, Position};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NodeId(usize);

#[derive(Debug, PartialEq, Eq)]
pub enum MoveError {
    /// Well-formed UCI that is not a legal move in this position.
    Illegal,
    /// Text that is not a UCI move at all.
    InvalidUci,
}

struct Node {
    position: Chess,
}

pub struct MoveTree {
    nodes: Vec<Node>,
}

impl Default for MoveTree {
    fn default() -> Self {
        Self::new()
    }
}

impl MoveTree {
    pub fn new() -> Self {
        Self {
            nodes: vec![Node {
                position: Chess::default(),
            }],
        }
    }

    pub fn root(&self) -> NodeId {
        NodeId(0)
    }

    /// Plays `uci` from `from` and returns the node of the resulting position.
    pub fn play(&mut self, from: NodeId, uci: &str) -> Result<NodeId, MoveError> {
        let position = &self.nodes[from.0].position;
        let mv = UciMove::from_ascii(uci.as_bytes())
            .map_err(|_| MoveError::InvalidUci)?
            .to_move(position)
            .map_err(|_| MoveError::Illegal)?;
        let mut next = position.clone();
        next.play_unchecked(mv);
        self.nodes.push(Node { position: next });
        Ok(NodeId(self.nodes.len() - 1))
    }

    pub fn fen(&self, id: NodeId) -> String {
        Fen::from_position(&self.nodes[id.0].position, EnPassantMode::Legal).to_string()
    }
}
