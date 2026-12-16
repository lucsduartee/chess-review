//! Parsing of the text lines a UCI engine prints.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Score {
    Centipawns(i32),
    Mate(i32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bound {
    Lower,
    Upper,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Info {
    pub depth: Option<u32>,
    pub multipv: u32,
    pub score: Option<Score>,
    pub bound: Option<Bound>,
    pub pv: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UciEvent {
    UciOk,
    ReadyOk,
    Info(Info),
    BestMove {
        mv: Option<String>,
        ponder: Option<String>,
    },
    Other,
}

pub fn parse_line(line: &str) -> UciEvent {
    let mut tokens = line.split_whitespace();
    match tokens.next() {
        Some("uciok") => UciEvent::UciOk,
        Some("readyok") => UciEvent::ReadyOk,
        // "info string" carries free text, not search data
        Some("info") if tokens.clone().next() != Some("string") => {
            UciEvent::Info(parse_info(tokens))
        }
        Some("bestmove") => {
            // "(none)" means there is no legal move (mate or stalemate)
            let mv = tokens.next().filter(|m| *m != "(none)").map(str::to_string);
            let ponder = match tokens.next() {
                Some("ponder") => tokens.next().map(str::to_string),
                _ => None,
            };
            UciEvent::BestMove { mv, ponder }
        }
        _ => UciEvent::Other,
    }
}

fn parse_info<'a>(mut tokens: impl Iterator<Item = &'a str>) -> Info {
    let mut info = Info {
        depth: None,
        multipv: 1,
        score: None,
        bound: None,
        pv: Vec::new(),
    };
    while let Some(token) = tokens.next() {
        match token {
            "depth" => info.depth = tokens.next().and_then(|v| v.parse().ok()),
            "multipv" => info.multipv = tokens.next().and_then(|v| v.parse().ok()).unwrap_or(1),
            "score" => {
                info.score = match (tokens.next(), tokens.next().and_then(|v| v.parse().ok())) {
                    (Some("cp"), Some(value)) => Some(Score::Centipawns(value)),
                    (Some("mate"), Some(value)) => Some(Score::Mate(value)),
                    _ => None,
                }
            }
            "lowerbound" => info.bound = Some(Bound::Lower),
            "upperbound" => info.bound = Some(Bound::Upper),
            // pv is always the last field: everything after it is a move
            "pv" => {
                info.pv = tokens.by_ref().map(str::to_string).collect();
            }
            _ => {}
        }
    }
    info
}
