//! A game as a tree of positions: the first child of a node is the main line,
//! the others are variations.

use shakmaty::fen::Fen;
use shakmaty::san::{San, SanPlus};
use shakmaty::uci::UciMove;
use shakmaty::{CastlingMode, Chess, EnPassantMode, Move};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct NodeId(usize);

#[derive(Debug, PartialEq, Eq)]
pub enum MoveError {
    /// Well-formed UCI that is not a legal move in this position.
    Illegal,
    /// Text that is not a UCI move at all.
    InvalidUci,
}

#[derive(Clone)]
struct Node {
    position: Chess,
    /// The move that led here; `None` at the root.
    mv: Option<Move>,
    /// `mv` in SAN with its check or mate suffix, as written in PGN.
    san: Option<String>,
    parent: Option<NodeId>,
    children: Vec<NodeId>,
}

#[derive(Clone)]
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
                mv: None,
                san: None,
                parent: None,
                children: Vec::new(),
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
        Ok(self.play_move(from, mv))
    }

    /// Plays a SAN move (as read from PGN) from `from`.
    pub(crate) fn play_san(&mut self, from: NodeId, san: &San) -> Result<NodeId, MoveError> {
        let mv = san
            .to_move(&self.nodes[from.0].position)
            .map_err(|_| MoveError::Illegal)?;
        Ok(self.play_move(from, mv))
    }

    fn play_move(&mut self, from: NodeId, mv: Move) -> NodeId {
        let position = &self.nodes[from.0].position;
        if let Some(&existing) = self.nodes[from.0]
            .children
            .iter()
            .find(|child| self.nodes[child.0].mv.as_ref() == Some(&mv))
        {
            return existing;
        }
        let mut next = position.clone();
        let san = SanPlus::from_move_and_play_unchecked(&mut next, mv).to_string();
        let id = NodeId(self.nodes.len());
        self.nodes.push(Node {
            position: next,
            mv: Some(mv),
            san: Some(san),
            parent: Some(from),
            children: Vec::new(),
        });
        self.nodes[from.0].children.push(id);
        id
    }

    /// The nodes after the root that follow the first child at every step.
    pub fn mainline(&self) -> Vec<NodeId> {
        let mut line = Vec::new();
        let mut node = self.root();
        while let Some(&next) = self.children(node).first() {
            line.push(next);
            node = next;
        }
        line
    }

    pub fn children(&self, id: NodeId) -> &[NodeId] {
        &self.nodes[id.0].children
    }

    pub fn parent(&self, id: NodeId) -> Option<NodeId> {
        self.nodes[id.0].parent
    }

    pub fn san(&self, id: NodeId) -> Option<&str> {
        self.nodes[id.0].san.as_deref()
    }

    pub fn uci(&self, id: NodeId) -> Option<String> {
        self.nodes[id.0]
            .mv
            .map(|mv| mv.to_uci(CastlingMode::Standard).to_string())
    }

    /// The position at `id`, e.g. to list its legal moves.
    pub fn position(&self, id: NodeId) -> &Chess {
        &self.nodes[id.0].position
    }

    pub fn fen(&self, id: NodeId) -> String {
        Fen::from_position(&self.nodes[id.0].position, EnPassantMode::Legal).to_string()
    }
}
