//! Adversário do computador, para todas as modalidades, em três níveis.
//!
//! O computador joga pelas mesmas regras e com a mesma física de quem está na mesa. Ele lista tacadas possíveis pela
//! geometria, ensaia as melhores numa cópia da partida e escolhe a que rende mais. Na hora de tacar, a mão erra um
//! pouco: o tamanho desse erro, e o quanto ele pensa antes, é o que separa os níveis ([`Level`]).
//!
//! O pacote não conhece tela, relógio nem linhas de execução. A mesma partida, com o mesmo nível e a mesma semente,
//! dá sempre a mesma decisão, em qualquer plataforma: as contas seguem a mesma restrição da física.
//!
//! ```
//! use mb_bot::{Decision, Level, think};
//! use mb_physics::{Choice, Setup, Style};
//! use mb_rules::{Draw, EightBall, Game};
//!
//! let mut game = Game::Eight(EightBall::new(Setup::new(Style::EightBall, Choice::default()), Draw::new(7)));
//! if let Decision::Play(plan) = think(&game, Level::Medium, 1) {
//!     assert!(plan.set_up(&mut game)); // põe a branca e nomeia a bola, se for o caso
//!     assert!(game.rules_mut().shoot(plan.shot));
//! }
//! ```

mod choice;
mod hand;
mod idea;
mod layout;
mod level;
mod prey;
mod think;
mod trial;

pub use idea::Plan;
pub use level::Level;
pub use think::{Decision, think};

use mb_rules::{Game, Player};

/// Quem precisa agir agora: quem está na vez ou, com uma escolha aberta, quem decide.
pub fn actor(game: &Game) -> Player {
    match game {
        Game::Eight(g) => g.turn,
        Game::Practice(_) => 0,
        Game::Nine(g) => g.choice.map_or(g.turn, |choice| choice.player),
        Game::Brazilian(g) => g.turn,
        Game::Snooker(g) => g.choice.map_or(g.turn, |choice| choice.player),
    }
}
