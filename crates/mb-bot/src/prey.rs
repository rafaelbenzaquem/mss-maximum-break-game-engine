//! O que vale jogar agora, em qualquer modalidade.

use mb_physics::Point;
use mb_rules::{Brazilian, Game, Snooker, value_of};

use crate::layout::Layout;

/// Valor de uma bola nas mesas de pool, em que o que conta é continuar na mesa.
const POOL: f64 = 3.0;
/// Valor da bola que decide a partida.
const DECISIVE: f64 = 20.0;
const EIGHT: u8 = 8;
const NINE: u8 = 9;

/// Bola que pode ser tocada primeiro.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Prey {
    pub id: u8,
    /// Quanto rende se cair.
    pub gain: f64,
    /// Quanto custa se não cair.
    pub risk: f64,
    /// Precisa ser nomeada antes da tacada?
    pub nominate: bool,
}

impl Prey {
    const fn plain(id: u8, gain: f64) -> Self {
        Self { id, gain, risk: 0.0, nominate: false }
    }

    /// Quanto se espera dela com esta chance de encaçapar.
    pub fn worth(&self, odds: f64) -> f64 {
        odds * (self.gain + 1.0) - (1.0 - odds) * self.risk
    }
}

/// Bolas permitidas para quem está na vez.
pub(crate) fn preys(game: &Game) -> Vec<Prey> {
    let desk = game.desk();
    let all = || desk.balls()[1..].iter().map(|ball| ball.id).collect();
    let ids = desk.live(&game.rules().targets().unwrap_or_else(all));
    match game {
        Game::Eight(_) => ids.into_iter().map(|id| Prey::plain(id, decisive(id, EIGHT))).collect(),
        Game::Nine(_) => ids.into_iter().map(|id| Prey::plain(id, decisive(id, NINE))).collect(),
        Game::Practice(_) => ids.into_iter().map(|id| Prey::plain(id, POOL)).collect(),
        Game::Brazilian(g) => ids.into_iter().filter(|&id| g.can_nominate(id)).map(|id| numbered(g, id)).collect(),
        Game::Snooker(g) => ids.into_iter().map(|id| coloured(g, id)).collect(),
    }
}

/// Melhor jogada com a branca neste ponto, para uma mão com este desvio na direção.
pub(crate) fn promise(layout: &Layout, cue: Point, preys: &[Prey], aim: f64) -> f64 {
    let pots = preys.iter().flat_map(|prey| layout.pots(cue, prey.id).into_iter().map(move |pot| (prey, pot)));
    pots.map(|(prey, pot)| prey.worth(pot.odds(aim))).fold(0.0, f64::max)
}

fn decisive(id: u8, last: u8) -> f64 {
    if id == last { DECISIVE } else { POOL }
}

fn numbered(game: &Brazilian, id: u8) -> Prey {
    let stake = game.stake(id);
    Prey { id, gain: stake.points.into(), risk: stake.risk.into(), nominate: true }
}

fn coloured(game: &Snooker, id: u8) -> Prey {
    // A bola livre vale o mesmo que a bola da vez; 1 é o menor valor possível.
    let gain = if game.free_ball { 1.0 } else { value_of(id).into() };
    Prey { id, gain, risk: 0.0, nominate: game.can_nominate(id) }
}
