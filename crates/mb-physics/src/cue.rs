//! Taco e tacada.
//!
//! A tacada chega em números inteiros: assim, servidor, aplicativos e arquivos de partida falam exatamente da
//! mesma tacada, sem arredondar no caminho.

use core::f64::consts::TAU;

use crate::{Ball, Setup, clamp, length, trig};

/// Taco. Tem massa própria: uma bola mais leve sai um pouco mais rápida com a mesma tacada.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cue {
    /// Massa, em kg.
    pub mass: f64,
    /// Restituição da sola.
    pub restitution: f64,
    /// Velocidade do taco com força 0, em m/s.
    pub softest: f64,
    /// Velocidade do taco com força total, em m/s.
    pub strongest: f64,
    /// Velocidade máxima na saída da Bola 8 e da Bola 9, em m/s.
    pub break_strongest: f64,
    /// Contato mais afastado do centro sem a sola espirrar, em raios da bola.
    pub max_offset: f64,
}

/// O taco usado em todas as mesas.
pub const CUE: Cue =
    Cue { mass: 0.54, restitution: 0.75, softest: 0.18, strongest: 4.6, break_strongest: 7.4, max_offset: 0.5 };

/// Direção como fração da volta: 2³² é uma volta inteira, no sentido horário a partir do eixo `x`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Turn(pub u32);

impl Turn {
    /// A direção mais próxima de um ângulo em radianos.
    pub fn from_radians(angle: f64) -> Self {
        let turns = angle / TAU;
        let part = turns - turns.floor();
        // Uma volta inteira volta a zero.
        Self((part * 4_294_967_296.0 + 0.5) as u64 as u32)
    }

    /// Ângulo em radianos, de 0 a 2π.
    pub fn radians(self) -> f64 {
        f64::from(self.0) / 4_294_967_296.0 * TAU
    }

    /// Vetor unitário `(x, y)`.
    pub fn direction(self) -> (f64, f64) {
        trig::direction(self.0)
    }
}

/// Ponto da branca que o taco toca, em milésimos do limite sem espirrar. `y` positivo segue; negativo puxa;
/// `x` positivo é efeito à direita.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Spin {
    /// Para a direita.
    pub x: i16,
    /// Para cima.
    pub y: i16,
}

impl Spin {
    /// Valores de −1 a 1. Além do círculo, volta para a borda dele, porque a sola espirraria.
    pub fn clean(self) -> (f64, f64) {
        let x = clamp(f64::from(self.x) / 1000.0, -1.0, 1.0);
        let y = clamp(f64::from(self.y) / 1000.0, -1.0, 1.0);
        let k = length(x, y);
        if k > 1.0 { (x / k, y / k) } else { (x, y) }
    }
}

/// Uma tacada.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Shot {
    /// Direção.
    pub direction: Turn,
    /// Força, de 0 a 10 000.
    pub power: u16,
    /// Efeito.
    pub spin: Spin,
}

impl Shot {
    /// Força total.
    pub const FULL_POWER: u16 = 10_000;

    /// Arredonda para inteiros uma tacada em números comuns: ângulo em radianos, força de 0 a 1 e efeito de −1 a 1.
    pub fn from_parts(angle: f64, power: f64, spin_x: f64, spin_y: f64) -> Self {
        let thousandths = |v: f64| (clamp(v, -1.0, 1.0) * 1000.0).round() as i16;
        Self {
            direction: Turn::from_radians(angle),
            power: (clamp(power, 0.0, 1.0) * f64::from(Self::FULL_POWER)).round() as u16,
            spin: Spin { x: thousandths(spin_x), y: thousandths(spin_y) },
        }
    }

    /// Força, de 0 a 1.
    pub fn strength(self) -> f64 {
        clamp(f64::from(self.power) / f64::from(Self::FULL_POWER), 0.0, 1.0)
    }
}

/// Velocidade com que a branca sai, em m/s. `strongest` é a velocidade do taco com força total.
///
/// A velocidade do taco cresce com o quadrado da força, para dosar bem as tacadas fracas. A massa da bola e o
/// contato fora do centro tiram parte dela.
pub fn ball_speed(shot: Shot, table: &Setup, strongest: f64) -> f64 {
    let (x, y) = shot.spin.clean();
    let p = shot.strength();
    let cue_speed = CUE.softest + p * p * (strongest - CUE.softest);
    let off = CUE.max_offset * CUE.max_offset * (x * x + y * y);
    cue_speed * (1.0 + CUE.restitution) / (1.0 + table.ball_mass / CUE.mass + 2.5 * off)
}

/// Bate na bola com o taco na horizontal, a `speed` m/s.
pub fn strike_ball(ball: &mut Ball, shot: Shot, speed: f64, table: &Setup) {
    let (dx, dy) = shot.direction.direction();
    let (x, y) = shot.spin.clean();
    let turn = 2.5 * speed * CUE.max_offset / table.ball_radius;
    ball.rest();
    ball.vx = dx * speed;
    ball.vy = dy * speed;
    ball.wx = turn * y * dy;
    ball.wy = -turn * y * dx;
    ball.wz = -turn * x;
}
