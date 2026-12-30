//! O que toda modalidade tem em comum.

use mb_aim::AimLine;
use mb_physics::{Events, Shot};

use crate::{Brazilian, Choice, Desk, EightBall, NineBall, Outcome, Practice, Snooker};

/// Partida de qualquer modalidade.
pub trait Rules {
    /// Mesa.
    fn desk(&self) -> &Desk;
    /// Mesa.
    fn desk_mut(&mut self) -> &mut Desk;
    /// A partida, ou o frame, acabou?
    fn is_over(&self) -> bool;
    /// Bolas que podem ser tocadas primeiro; `None` quando vale qualquer uma.
    fn targets(&self) -> Option<Vec<u8>>;
    /// Aplica as regras a uma tacada que terminou.
    fn resolve(&mut self, events: &Events) -> Outcome;

    /// Escolhas abertas para quem recebeu a mesa.
    fn choices(&self) -> Vec<Choice> {
        Vec::new()
    }

    /// Bola que valerá nesta tacada, nas modalidades com nomeação.
    fn nomination_for(&self, _shot: Shot) -> Option<u8> {
        None
    }

    /// Anota o que a tacada precisa lembrar antes de a branca sair.
    fn prepare(&mut self, _shot: Shot) {}

    /// Quem está na vez pode tacar?
    fn can_shoot(&self) -> bool {
        !self.desk().is_shooting() && !self.is_over() && self.desk().hand.is_none() && self.choices().is_empty()
    }

    /// Dá a tacada.
    fn shoot(&mut self, shot: Shot) -> bool {
        let allowed = self.can_shoot();
        if allowed {
            self.prepare(shot);
            self.desk_mut().strike(shot);
        }
        allowed
    }

    /// Avança a física. Quando tudo para, aplica as regras e devolve o resultado.
    fn advance(&mut self, steps: u32) -> Option<Outcome> {
        let events = self.desk_mut().advance(steps)?;
        Some(self.resolve(&events))
    }

    /// Linha de mira desta tacada, até `bounces` tabelas.
    fn aim(&self, shot: Shot, bounces: u32) -> AimLine {
        let simulation = &self.desk().simulation;
        mb_aim::predict(&simulation.table, &simulation.balls, simulation.strongest, shot, bounces)
    }
}

/// Uma partida em andamento.
#[derive(Clone, Debug)]
pub enum Game {
    /// Bola 8.
    Eight(EightBall),
    /// Treino.
    Practice(Practice),
    /// Bola 9.
    Nine(NineBall),
    /// Sinuca brasileira.
    Brazilian(Brazilian),
    /// Snooker.
    Snooker(Snooker),
}

impl Game {
    /// Regras da modalidade.
    pub fn rules(&self) -> &dyn Rules {
        match self {
            Self::Eight(game) => game,
            Self::Practice(game) => game,
            Self::Nine(game) => game,
            Self::Brazilian(game) => game,
            Self::Snooker(game) => game,
        }
    }

    /// Regras da modalidade.
    pub fn rules_mut(&mut self) -> &mut dyn Rules {
        match self {
            Self::Eight(game) => game,
            Self::Practice(game) => game,
            Self::Nine(game) => game,
            Self::Brazilian(game) => game,
            Self::Snooker(game) => game,
        }
    }

    /// Mesa.
    pub fn desk(&self) -> &Desk {
        self.rules().desk()
    }
}
