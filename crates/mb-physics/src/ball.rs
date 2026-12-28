//! Estado de uma bola.

use crate::length;

/// Uma bola na mesa. A 0 é a branca.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ball {
    /// Número da bola; também define a ordem em que os choques são resolvidos.
    pub id: u8,
    /// Posição ao longo da mesa, em metros.
    pub x: f64,
    /// Posição ao longo da largura, em metros.
    pub y: f64,
    /// Velocidade em `x`, em m/s.
    pub vx: f64,
    /// Velocidade em `y`, em m/s.
    pub vy: f64,
    /// Rotação em torno de `x`, em rad/s.
    pub wx: f64,
    /// Rotação em torno de `y`, em rad/s.
    pub wy: f64,
    /// Rotação em torno do eixo vertical (efeito lateral), em rad/s.
    pub wz: f64,
    /// Caçapa em que caiu, na ordem de `Setup::pockets`; `None` com a bola em jogo.
    pub pocket: Option<u8>,
}

impl Ball {
    /// Bola parada num ponto da mesa.
    pub const fn new(id: u8, x: f64, y: f64) -> Self {
        Self { id, x, y, vx: 0.0, vy: 0.0, wx: 0.0, wy: 0.0, wz: 0.0, pocket: None }
    }

    /// Põe a bola num ponto da mesa, parada e de volta ao jogo.
    pub fn place(&mut self, x: f64, y: f64) {
        *self = Self::new(self.id, x, y);
    }

    /// Zera velocidade e rotação.
    #[inline]
    pub fn rest(&mut self) {
        self.vx = 0.0;
        self.vy = 0.0;
        self.wx = 0.0;
        self.wy = 0.0;
        self.wz = 0.0;
    }

    /// Está numa caçapa?
    #[inline]
    pub const fn is_pocketed(&self) -> bool {
        self.pocket.is_some()
    }

    /// Ainda anda ou rola? O giro lateral sozinho não conta: ele não tira a bola do lugar.
    #[inline]
    pub fn is_moving(&self) -> bool {
        !self.is_pocketed() && (self.vx != 0.0 || self.vy != 0.0 || self.wx != 0.0 || self.wy != 0.0)
    }

    /// Velocidade, em m/s.
    #[inline]
    pub fn speed(&self) -> f64 {
        length(self.vx, self.vy)
    }

    /// Distância entre o centro da bola e um ponto.
    #[inline]
    pub fn distance_to(&self, x: f64, y: f64) -> f64 {
        length(self.x - x, self.y - y)
    }
}

/// Uma bola de raio `radius` cabe no ponto sem encostar nas outras? `ignore` é a bola que será posta ali.
pub fn is_free(balls: &[Ball], x: f64, y: f64, ignore: u8, radius: f64) -> bool {
    balls.iter().all(|b| b.id == ignore || b.is_pocketed() || b.distance_to(x, y) >= 2.0 * radius)
}
