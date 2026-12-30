//! Partidas inteiras do computador contra ele mesmo.

use std::time::{Duration, Instant};

use mb_bot::{Decision, Level, actor, think};
use mb_physics::{Choice, Setup, Style};
use mb_rules::{Brazilian, Draw, EightBall, Game, NineBall, Outcome, Snooker};

/// Mais tacadas do que uma partida normal.
const LONGEST: usize = 400;

/// O que um nível fez em todas as partidas.
#[derive(Clone, Copy, Default)]
pub struct Tally {
    pub wins: u32,
    pub shots: u32,
    pub potted: u32,
    pub fouls: u32,
    pub best: u32,
    pub thought: Duration,
    pub longest: Duration,
}

/// Partida nova, na mesa de fábrica da modalidade.
pub fn start(style: Style, seed: u64) -> Game {
    let (table, draw) = (Setup::new(style, Choice::default()), Draw::new(seed));
    match style {
        Style::EightBall => Game::Eight(EightBall::new(table, draw)),
        Style::NineBall => Game::Nine(NineBall::new(table, draw, 1)),
        Style::Brazilian => Game::Brazilian(Brazilian::new(table, draw, 1)),
        Style::Snooker => Game::Snooker(Snooker::new(table, draw, 1)),
    }
}

/// Uma decisão do computador, já aplicada. Devolve o resultado, se foi uma tacada, e quanto ele pensou.
pub fn act(game: &mut Game, level: Level, seed: u64) -> (Option<Outcome>, Duration) {
    let clock = Instant::now();
    let decision = think(game, level, seed);
    let spent = clock.elapsed();
    let plan = match decision {
        Decision::Play(plan) => plan,
        Decision::Choose(choice) => {
            match game {
                Game::Nine(g) => assert!(g.choose(choice)),
                Game::Snooker(g) => assert!(g.choose(choice)),
                _ => unreachable!("só essas modalidades têm escolha"),
            }
            return (None, spent);
        }
    };
    assert!(plan.set_up(game), "plano aceito: {plan:?}");
    assert!(game.rules_mut().shoot(plan.shot), "tacada aceita");
    (Some(game.rules_mut().advance(u32::MAX).expect("a tacada termina")), spent)
}

/// Joga uma partida; `first` diz qual dos dois níveis é o jogador 0. Devolve se ela terminou.
pub fn play(style: Style, seed: u64, levels: [Level; 2], first: usize, tallies: &mut [Tally; 2]) -> bool {
    let mut game = start(style, seed);
    for turn in 0..LONGEST {
        let side = actor(&game) ^ first;
        let (outcome, spent) = act(&mut game, levels[side], seed * 1000 + turn as u64);
        let tally = &mut tallies[side];
        tally.thought += spent;
        tally.longest = tally.longest.max(spent);
        let Some(outcome) = outcome else { continue };
        tally.shots += 1;
        tally.potted += u32::from(outcome.turn_kept);
        tally.fouls += u32::from(outcome.is_foul());
        if let Game::Snooker(Snooker { best, .. }) | Game::Brazilian(Brazilian { best, .. }) = &game {
            tallies[0].best = tallies[0].best.max(best[first]);
            tallies[1].best = tallies[1].best.max(best[1 - first]);
        }
        if let Some(winner) = outcome.winner {
            tallies[winner ^ first].wins += 1;
            return true;
        }
    }
    false
}
