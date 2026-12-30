//! Do estado da partida à decisão.

use mb_physics::Point;
use mb_rules::{Choice, Draw, Game};

use crate::{
    choice, hand,
    idea::{Idea, Plan, Striker},
    layout::{Layout, Pot},
    level::{Level, Skill},
    prey::{Prey, preys},
    trial,
};

/// O que o computador faz agora.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Decision {
    /// Responde à escolha aberta.
    Choose(Choice),
    /// Joga.
    Play(Plan),
}

/// Decide a vez do computador. `seed` sorteia o erro da mão.
///
/// No nível difícil pode levar perto de um segundo: chame fora da linha que desenha.
pub fn think(game: &Game, level: Level, seed: u64) -> Decision {
    let skill = level.skill();
    let choices = game.rules().choices();
    if !choices.is_empty() {
        return Decision::Choose(choice::decide(game, &choices, skill));
    }
    let mut plan = plan(game, skill);
    plan.shot = skill.execute(plan.shot, &mut Draw::new(seed));
    Decision::Play(plan)
}

/// Mesa com a branca já posta num lugar.
struct Stance {
    place: Option<Point>,
    game: Game,
}

fn stances(game: &Game, skill: &Skill) -> Vec<Stance> {
    if game.desk().hand.is_none() {
        return vec![Stance { place: None, game: game.clone() }];
    }
    let put = |at: Point| {
        let mut game = game.clone();
        game.rules_mut().desk_mut().place_cue(at).then_some(Stance { place: Some(at), game })
    };
    hand::stances(game, skill).into_iter().filter_map(put).collect()
}

fn plan(game: &Game, skill: &Skill) -> Plan {
    let ideas = ideas(game, skill);
    let fallback = ideas.first().map_or_else(Plan::default, |idea| idea.plan);
    let (plan, value) = trial::best(game, ideas, skill).unwrap_or((fallback, 0.0));
    push_out(game, skill).filter(|push| push.1 > value).map_or(plan, |push| push.0)
}

/// Na Bola 9, com a mesa ruim depois da saída, o push out pode ser melhor.
fn push_out(game: &Game, skill: &Skill) -> Option<(Plan, f64)> {
    let mut pushed = game.clone();
    let Game::Nine(nine) = &mut pushed else { return None };
    if skill.foresight == 0.0 || !nine.set_push_out(true) {
        return None;
    }
    let preys = preys(&pushed);
    let striker = Striker::new(pushed.desk(), None, &preys);
    let (plan, value) = trial::best(&pushed, striker.covers(&Layout::new(pushed.desk()), skill), skill)?;
    Some((Plan { push_out: true, ..plan }, value))
}

fn ideas(game: &Game, skill: &Skill) -> Vec<Idea> {
    let (stances, preys) = (stances(game, skill), preys(game));
    let strikers: Vec<Striker> = stances.iter().map(|s| Striker::new(s.game.desk(), s.place, &preys)).collect();
    if is_break(game) {
        return strikers.iter().flat_map(Striker::breaks).collect();
    }
    let layout = Layout::new(game.desk());
    let chances = chances(&strikers, &layout, &preys, skill);
    let mut ideas: Vec<Idea> =
        chances.iter().flat_map(|chance| chance.striker.pot(chance.prey, &chance.pot, skill)).collect();
    let safest = chances.iter().map(|chance| chance.pot.odds(skill.aim)).fold(0.0, f64::max);
    if ideas.is_empty() || safest < skill.caution {
        ideas.extend(strikers.iter().flat_map(|striker| striker.covers(&layout, skill)));
    }
    if ideas.is_empty() {
        ideas.extend(strikers.iter().flat_map(|striker| striker.escapes(skill)));
    }
    if ideas.is_empty() {
        ideas.extend(strikers.iter().filter_map(Striker::straight));
    }
    ideas
}

/// Na Bola 8, no treino e na Bola 9 a partida começa abrindo o triângulo; nas mesas de cores, com um toque.
fn is_break(game: &Game) -> bool {
    game.desk().shots == 0 && !matches!(game, Game::Brazilian(_) | Game::Snooker(_))
}

/// Jogada de encaçapar de um dos lugares da branca.
struct Chance<'a> {
    striker: &'a Striker<'a>,
    prey: &'a Prey,
    pot: Pot,
}

/// As jogadas que mais prometem, até o limite do nível.
fn chances<'a>(strikers: &'a [Striker], layout: &Layout, preys: &'a [Prey], skill: &Skill) -> Vec<Chance<'a>> {
    let mut all = Vec::new();
    for striker in strikers {
        for prey in preys {
            let pots = layout.pots(striker.cue(), prey.id);
            all.extend(pots.into_iter().map(|pot| Chance { striker, prey, pot }));
        }
    }
    let worth = |chance: &Chance| chance.prey.worth(chance.pot.odds(skill.aim));
    all.sort_by(|a, b| worth(b).total_cmp(&worth(a)));
    all.truncate(skill.pots);
    all
}
