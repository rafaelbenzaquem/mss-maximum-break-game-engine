//! Física de bilhar determinística, em metros, quilos e segundos.
//!
//! A mesma tacada dá o mesmo resultado, bit a bit, em toda plataforma aceita. Para isso, o caminho que decide o
//! resultado só usa `+ − × ÷` e raiz quadrada, em `f64`, com passo fixo de 1/2000 s (ADR-0001 do repositório).
//! A biblioteca não tem dependências, não usa `unsafe` e não lê relógio nem sorteia nada por conta própria.
//!
//! Eixos: `x` segue o comprimento da mesa, `y` desce na tela e `z` entra na mesa. Rotação `wz` positiva é horária
//! para quem olha de cima.
//!
//! ```
//! use mb_physics::{Ball, Choice, Setup, Shot, Simulation, Style};
//!
//! let table = Setup::new(Style::EightBall, Choice::default());
//! let balls = vec![Ball::new(0, table.head_x, table.height / 2.0), Ball::new(1, table.foot_x, table.height / 2.0)];
//! let mut simulation = Simulation::new(table, balls);
//! simulation.strike(Shot::from_parts(0.0, 0.5, 0.0, 0.0));
//! simulation.settle();
//! assert_eq!(simulation.events.first_hit, Some(1));
//! ```

mod ball;
mod collision;
mod cue;
mod events;
mod geometry;
mod motion;
mod profile;
mod setup;
mod simulation;
pub mod trig;

pub use ball::{Ball, is_free};
pub use collision::{hit_balls, hit_cushion};
pub use cue::{CUE, Cue, Shot, Spin, Turn, ball_speed, strike_ball};
pub use events::Events;
pub use geometry::{Circle, Point, Segment};
pub use motion::move_ball;
pub use profile::{Balls, BallsProfile, Choice, Cloth, ClothProfile, Style, Table, TableProfile};
pub use setup::{Baulk, Cushion, Marks, Setup, Spots, Surface};
pub use simulation::Simulation;

/// Versão da física. Muda sempre que uma tacada possa terminar em outro lugar.
pub const PHYSICS_VERSION: u32 = 1;

/// Duração de um passo da simulação, em segundos.
pub const STEP: f64 = 1.0 / 2000.0;

/// Aceleração da gravidade, em m/s².
pub const GRAVITY: f64 = 9.80665;

/// Comprimento de um vetor, só com operações de resultado garantido.
#[inline]
pub fn length(x: f64, y: f64) -> f64 {
    (x * x + y * y).sqrt()
}

/// Limita `v` à faixa de `lo` a `hi`.
#[inline]
pub fn clamp(v: f64, lo: f64, hi: f64) -> f64 {
    if v < lo {
        lo
    } else if v > hi {
        hi
    } else {
        v
    }
}
