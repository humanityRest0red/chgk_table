use serde::{Deserialize, Serialize};


#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Default)]
pub enum Answer {
    Plus,
    Minus,
    Question,
    #[default]
    Empty,
}

impl Answer {
    pub fn score(self) -> usize {
        match self {
            Answer::Plus => 1,
            _ => 0,
        }
    }
    
    pub fn sign(self) -> i32 {
        match self {
            Answer::Plus => 1,
            Answer::Minus => -1,
            Answer::Empty => 0,
            Answer::Question => 0,
        }
    }
}
