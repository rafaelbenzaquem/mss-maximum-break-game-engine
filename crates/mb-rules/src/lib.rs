//! Regras das modalidades: Bola 8, Treino, Bola 9, sinuca brasileira e snooker.
//!
//! As regras não conhecem tela nem idioma: recebem tacadas e devolvem códigos ([`Outcome`]). Quem transforma código
//! em frase é o aplicativo.
//!
//! Cada modalidade é um tipo próprio, e [`Game`] reúne todas. O que elas têm em comum está em [`Rules`]:
//!
//! ```
//! use mb_physics::{Choice, Setup, Shot, Style};
//! use mb_rules::{Draw, EightBall, Game};
//!
//! // O número do sorteio vem de quem chama: com ele, a partida pode ser refeita.
//! let mut game = Game::Eight(EightBall::new(Setup::new(Style::EightBall, Choice::default()), Draw::new(7)));
//! let head = mb_physics::Point { x: game.desk().table().head_x, y: game.desk().table().middle() };
//! assert!(game.rules_mut().desk_mut().place_cue(head)); // saída com a branca na mão
//! assert!(game.rules_mut().shoot(Shot::from_parts(0.0, 1.0, 0.0, 0.0)));
//! let outcome = game.rules_mut().advance(u32::MAX).expect("a tacada termina");
//! println!("encaçapadas: {:?}, falta: {}", outcome.potted, outcome.is_foul());
//! ```

mod brazilian;
mod colours;
mod desk;
mod draw;
mod eight;
mod game;
mod nine;
mod outcome;
mod practice;
mod rack;
mod snooker;

pub use brazilian::{Brazilian, Phase, Stake};
pub use desk::{Desk, Zone};
pub use draw::Draw;
pub use eight::{EightBall, Group};
pub use game::{Game, Rules};
pub use nine::{BreakChoice, ChoiceKind, NineBall};
pub use outcome::{Detail, Foul, Outcome, Replay, Wanted};
pub use practice::Practice;
pub use snooker::{FoulChoice, On, Snooker, is_red, value_of};

/// Quem joga: 0 ou 1.
pub type Player = usize;

/// O adversário.
pub const fn other(player: Player) -> Player {
    1 - player
}

/// Escolha de quem recebeu a mesa depois de uma falta, push out ou saída irregular.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    /// Joga da posição atual.
    Play,
    /// Devolve a vez, na Bola 9.
    Pass,
    /// Manda o adversário jogar de novo, no snooker.
    Again,
    /// Repõe as bolas para o adversário repetir a tacada, no snooker.
    Replace,
}
