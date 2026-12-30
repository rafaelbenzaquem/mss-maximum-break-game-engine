//! Ensaio: joga a ideia numa cópia da partida e diz quanto ela rendeu.

use mb_rules::{Detail, Draw, Game, Outcome, Player, Zone};

use crate::{
    actor, hand,
    idea::{Idea, Plan},
    layout::{Layout, spot},
    level::Skill,
    prey::{preys, promise},
};

/// Ganhar ou perder a partida.
const VICTORY: f64 = 1000.0;
/// Continuar na mesa.
const STAY: f64 = 2.0;
/// Chance de encaçapar com a branca na mão em qualquer lugar.
const FREEDOM: f64 = 0.9;
/// Mais passos do que qualquer tacada precisa.
const LONGEST: u32 = 200_000;
/// Oportunidade com que tanto faz jogar ou passar.
pub(crate) const EVEN: f64 = 1.8;

/// Joga o plano numa cópia da partida, até as regras responderem.
fn rehearse(game: &Game, plan: &Plan) -> Option<(Game, Outcome)> {
    let mut copy = game.clone();
    if !plan.set_up(&mut copy) || !copy.rules_mut().shoot(plan.shot) {
        return None;
    }
    let outcome = copy.rules_mut().advance(LONGEST)?;
    Some((copy, outcome))
}

/// O que a mesa oferece a quem vai jogar, só pela geometria.
pub(crate) fn opportunity(game: &Game, skill: &Skill) -> f64 {
    let (desk, preys) = (game.desk(), preys(game));
    if desk.hand == Some(Zone::Anywhere) {
        return preys.iter().map(|prey| prey.worth(FREEDOM)).fold(0.0, f64::max);
    }
    let layout = Layout::new(desk);
    let cues = if desk.hand.is_some() { hand::spots(desk) } else { vec![spot(desk.cue())] };
    cues.into_iter().map(|cue| promise(&layout, cue, &preys, skill.aim)).fold(0.0, f64::max)
}

/// Quanto o resultado vale para quem jogou.
fn worth(game: &Game, outcome: &Outcome, me: Player, skill: &Skill) -> f64 {
    if let Some(winner) = outcome.winner {
        return if winner == me { VICTORY } else { -VICTORY };
    }
    let score = f64::from(outcome.points) - f64::from(outcome.penalty);
    let next = if skill.foresight > 0.0 { skill.foresight * opportunity(game, skill) } else { 0.0 };
    if matches!(outcome.detail, Detail::Nine { push: true, .. }) {
        // O adversário escolhe quem joga: o melhor é uma mesa que não ajude ninguém.
        return -(next - EVEN).abs();
    }
    let foul = if outcome.is_foul() { STAY } else { 0.0 };
    if outcome.turn_kept || actor(game) == me { score + STAY + next } else { score - foul - next }
}

/// Valor de um plano sem erro de mão; `None` se as regras não o aceitam.
fn value(game: &Game, plan: &Plan, skill: &Skill) -> Option<f64> {
    let (after, outcome) = rehearse(game, plan)?;
    Some(worth(&after, &outcome, actor(game), skill))
}

/// Média de um plano com o erro de mão do nível. Todos os finalistas enfrentam os mesmos erros.
fn average(game: &Game, plan: &Plan, skill: &Skill) -> f64 {
    let times = skill.rehearsal.1;
    let slip = |i| {
        let shot = skill.execute(plan.shot, &mut Draw::new(i));
        value(game, &Plan { shot, ..*plan }, skill).unwrap_or(-VICTORY)
    };
    (0..times).map(slip).sum::<f64>() / times as f64
}

/// Escolhe a ideia que mais rende e quanto se espera dela.
pub(crate) fn best(game: &Game, ideas: Vec<Idea>, skill: &Skill) -> Option<(Plan, f64)> {
    let missed = -STAY * skill.foresight;
    let expected = |idea: Idea| {
        let value = value(game, &idea.plan, skill)?;
        Some((idea.plan, idea.odds * value + (1.0 - idea.odds) * missed))
    };
    let mut ranked: Vec<(Plan, f64)> = ideas.into_iter().filter_map(expected).collect();
    ranked.sort_by(|a, b| b.1.total_cmp(&a.1));
    let finalists = skill.rehearsal.0;
    if finalists > 0 {
        ranked.truncate(finalists);
        for (plan, value) in &mut ranked {
            *value = average(game, plan, skill);
        }
    }
    ranked.into_iter().max_by(|a, b| a.1.total_cmp(&b.1))
}
