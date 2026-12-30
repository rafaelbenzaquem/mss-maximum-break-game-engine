//! Treino para um jogador: limpar a mesa com três vidas, sempre tocando primeiro na bola de menor número.

use mb_physics::{Events, Setup};

use crate::{Desk, Detail, Draw, Foul, Outcome, Rules, Wanted, Zone, rack};

const LIVES: u32 = 3;
const BALL: u32 = 100;
const LIFE_BONUS: u32 = 500;

/// Treino.
#[derive(Clone, Debug)]
pub struct Practice {
    /// Mesa.
    pub desk: Desk,
    /// Pontos.
    pub score: u32,
    /// Tacadas seguidas com bola encaçapada.
    pub combo: u32,
    /// Vidas.
    pub lives: u32,
    /// Bola que é preciso tocar primeiro; `None` com a mesa limpa.
    pub next: Option<u8>,
    /// Recorde.
    pub best: u32,
    draw: Draw,
}

impl Practice {
    /// Treino novo, com o recorde anterior.
    pub fn new(table: Setup, mut draw: Draw, best: u32) -> Self {
        let balls = rack::practice(&table, &mut draw);
        let mut desk = Desk::new(table, balls, Zone::BehindLine);
        desk.set_break_shot(true);
        Self { desk, score: 0, combo: 0, lives: LIVES, next: Some(1), best, draw }
    }

    /// Outro treino na mesma mesa.
    pub fn restart(&mut self) {
        *self = Self::new(self.desk.table().clone(), self.draw.clone(), self.best);
    }

    fn find_fouls(&self, events: &Events) -> Vec<Foul> {
        let scratch = events.pocketed.contains(&0).then_some(Foul::Scratch);
        let contact = match (events.first_hit, self.next) {
            (None, _) => Some(Foul::NoContact),
            (first, Some(next)) if first != self.next => Some(Foul::WrongFirst(Wanted::Ball(next))),
            _ => None,
        };
        scratch.into_iter().chain(contact).collect()
    }

    /// Mesa limpa: cada vida que sobrou vale um bônus.
    fn finish_bonus(&mut self) -> Option<u32> {
        self.next = self.desk.lowest();
        if self.next.is_some() {
            return None;
        }
        let bonus = self.lives * LIFE_BONUS;
        self.score += bonus;
        Some(bonus)
    }
}

impl Rules for Practice {
    fn desk(&self) -> &Desk {
        &self.desk
    }

    fn desk_mut(&mut self) -> &mut Desk {
        &mut self.desk
    }

    fn is_over(&self) -> bool {
        self.next.is_none() || self.lives == 0
    }

    fn targets(&self) -> Option<Vec<u8>> {
        self.next.map(|id| vec![id])
    }

    fn resolve(&mut self, events: &Events) -> Outcome {
        let potted: Vec<u8> = events.pocketed.iter().copied().filter(|&id| id != 0).collect();
        let scratch = events.pocketed.contains(&0);
        let fouls = self.find_fouls(events);
        self.desk.set_break_shot(false);

        let mut points = 0;
        if !fouls.is_empty() {
            self.lives -= 1;
            self.combo = 0;
        } else if potted.is_empty() {
            self.combo = 0;
        } else {
            self.combo += 1;
            points = BALL * potted.len() as u32 * self.combo;
            self.score += points;
        }
        if scratch {
            self.desk.return_cue();
        }
        let bonus = self.finish_bonus();
        self.desk.hand = (scratch && !self.is_over()).then_some(Zone::Anywhere);

        let mut outcome = Outcome::new(0, potted, scratch, Detail::Practice { bonus });
        outcome.fouls = fouls;
        outcome.points = points;
        outcome.turn_kept = true;
        if self.is_over() {
            self.best = self.best.max(self.score);
            outcome.winner = Some(0);
        }
        outcome
    }
}
