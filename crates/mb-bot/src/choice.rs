//! Decisão de quem recebeu a mesa depois de falta, push out ou saída irregular.

use mb_rules::{Choice, Game};

use crate::{
    level::Skill,
    trial::{EVEN, opportunity},
};

/// Joga quando a mesa promete; senão, devolve do jeito que mais atrapalha o adversário.
pub(crate) fn decide(game: &Game, choices: &[Choice], skill: &Skill) -> Choice {
    let bonus = matches!(game, Game::Snooker(g) if g.choice.is_some_and(|open| open.free_ball));
    // Quem não pensa na próxima tacada sempre joga.
    if skill.foresight == 0.0 || bonus || opportunity(game, skill) >= EVEN {
        return Choice::Play;
    }
    let refusals = [Choice::Replace, Choice::Pass, Choice::Again];
    refusals.into_iter().find(|choice| choices.contains(choice)).unwrap_or(Choice::Play)
}
