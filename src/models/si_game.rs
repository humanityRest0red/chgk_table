use serde::{Deserialize, Serialize};

/// Стандартные цены вопросов в туре «Своей игры».
pub const QUESTION_PRICES: [i32; 5] = [10, 20, 30, 40, 50];

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Default)]
pub enum SiAnswer {
    #[default]
    Empty,      // ещё не отвечено
    Correct,    // верно: +цена
    Incorrect,  // неверно: −цена
}

impl SiAnswer {
    /// Вклад ответа в счёт: +1, −1 или 0.
    pub fn sign(self) -> i32 {
        match self {
            SiAnswer::Correct => 1,
            SiAnswer::Incorrect => -1,
            SiAnswer::Empty => 0,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct SiPlayer {
    pub name: String,
    pub id: String, // код из базы, если потом понадобится поиск
}

impl SiPlayer {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            id: String::new(),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct SiQuestion {
    pub price: i32,
    /// Ответы игроков по индексу игрока.
    pub answers: Vec<SiAnswer>,
}

impl SiQuestion {
    pub fn new(player_count: usize, price: i32) -> Self {
        Self {
            price,
            answers: vec![SiAnswer::Empty; player_count],
        }
    }

    pub fn answer_of(&self, player_index: usize) -> SiAnswer {
        self.answers
            .get(player_index)
            .copied()
            .unwrap_or(SiAnswer::Empty)
    }

    pub fn set_answer(&mut self, player_index: usize, answer: SiAnswer) {
        if let Some(slot) = self.answers.get_mut(player_index) {
            *slot = answer;
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct SiRound {
    pub questions: Vec<SiQuestion>,
}

impl SiRound {
    pub fn new(questions_per_round: usize, player_count: usize) -> Self {
        Self {
            questions: (0..questions_per_round)
                .map(|i| {
                    let price = QUESTION_PRICES
                        .get(i)
                        .copied()
                        .unwrap_or((i as i32 + 1) * 10);
                    SiQuestion::new(player_count, price)
                })
                .collect(),
        }
    }

    /// Счёт игрока за этот тур: сумма +цена/−цена по вопросам.
    pub fn player_score(&self, player_index: usize) -> i32 {
        self.questions
            .iter()
            .map(|q| q.answer_of(player_index).sign() * q.price)
            .sum()
    }
}

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct SiGame {
    pub players: Vec<SiPlayer>,
    pub rounds: Vec<SiRound>,
}

impl SiGame {
    pub fn new(round_count: usize, questions_per_round: usize, player_count: usize) -> Self {
        Self {
            players: (1..=player_count)
                .map(|n| SiPlayer::new(format!("Игрок {n}")))
                .collect(),
            rounds: (0..round_count)
                .map(|_| SiRound::new(questions_per_round, player_count))
                .collect(),
        }
    }

    pub fn player_count(&self) -> usize {
        self.players.len()
    }

    pub fn round_count(&self) -> usize {
        self.rounds.len()
    }

    pub fn questions_per_round(&self) -> usize {
        self.rounds.first().map_or(0, |r| r.questions.len())
    }

    // ---- агрегаты ----

    /// Общий счёт игрока по всем турам.
    pub fn player_score(&self, player_index: usize) -> i32 {
        self.rounds.iter().map(|r| r.player_score(player_index)).sum()
    }

    /// Счёт игрока за конкретный тур.
    pub fn round_player_score(&self, player_index: usize, round_index: usize) -> i32 {
        self.rounds
            .get(round_index)
            .map_or(0, |r| r.player_score(player_index))
    }

    pub fn answer(
        &self,
        round_index: usize,
        question_index: usize,
        player_index: usize,
    ) -> SiAnswer {
        self.rounds
            .get(round_index)
            .and_then(|r| r.questions.get(question_index))
            .map_or(SiAnswer::Empty, |q| q.answer_of(player_index))
    }

    pub fn answer_mut(
        &mut self,
        round_index: usize,
        question_index: usize,
        player_index: usize,
    ) -> &mut SiAnswer {
        self.rounds
            .get_mut(round_index)
            .and_then(|r| r.questions.get_mut(question_index))
            .and_then(|q| q.answers.get_mut(player_index))
            .expect("индекс вне таблицы ответов")
    }

    pub fn add_player(&mut self) {
        self.players.push(SiPlayer::new("Новый игрок"));
        for round in &mut self.rounds {
            for q in &mut round.questions {
                q.answers.push(SiAnswer::Empty);
            }
        }
    }

    pub fn remove_player(&mut self, idx: usize) {
        if idx >= self.players.len() {
            return;
        }
        self.players.remove(idx);
        for round in &mut self.rounds {
            for q in &mut round.questions {
                if idx < q.answers.len() {
                    q.answers.remove(idx);
                }
            }
        }
    }

    pub fn player_has_answers(&self, idx: usize) -> bool {
        for round in &self.rounds {
            for q in &round.questions {
                if let Some(a) = q.answers.get(idx) {
                    if *a != SiAnswer::Empty {
                        return true;
                    }
                }
            }
        }
        false
    }
}