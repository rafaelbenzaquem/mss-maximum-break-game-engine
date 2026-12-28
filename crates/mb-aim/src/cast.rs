//! Primeira coisa que uma bola encontra andando em linha reta.

use mb_physics::{Ball, Point, Segment, Setup, length};

/// Ponto e direção, com comprimento 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ray {
    /// Partida.
    pub x: f64,
    /// Partida.
    pub y: f64,
    /// Direção.
    pub dx: f64,
    /// Direção.
    pub dy: f64,
}

impl Ray {
    /// Caminho reto de uma bola que anda.
    pub fn along(ball: &Ball) -> Self {
        let speed = ball.speed();
        Self { x: ball.x, y: ball.y, dx: ball.vx / speed, dy: ball.vy / speed }
    }

    /// Ponto a `t` metros da partida.
    pub fn at(self, t: f64) -> Point {
        Point { x: self.x + self.dx * t, y: self.y + self.dy * t }
    }

    /// Distância até entrar num círculo, ou infinito.
    fn to_circle(self, cx: f64, cy: f64, r: f64) -> f64 {
        let (fx, fy) = (self.x - cx, self.y - cy);
        let b = fx * self.dx + fy * self.dy;
        let disc = b * b - (fx * fx + fy * fy - r * r);
        if b >= 0.0 || disc < 0.0 { f64::INFINITY } else { (-b - disc.sqrt()).max(0.0) }
    }
}

/// O que a bola encontrou.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Obstacle {
    /// Uma bola, pela posição na lista.
    Ball(usize),
    /// Tabela, com a direção que aponta para a mesa.
    Rail {
        /// Direção.
        nx: f64,
        /// Direção.
        ny: f64,
    },
    /// Bico ou face de caçapa.
    Jaw {
        /// Direção.
        nx: f64,
        /// Direção.
        ny: f64,
    },
    /// Buraco de caçapa.
    Pocket,
    /// Nada: só acontece numa mesa sem bordas.
    Nothing,
}

/// Primeiro encontro de uma bola que anda reto.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    /// Distância percorrida pelo centro da bola.
    pub distance: f64,
    /// O que ela encontrou.
    pub obstacle: Obstacle,
}

impl Hit {
    fn keep(&mut self, distance: f64, obstacle: Obstacle) {
        if distance < self.distance {
            *self = Self { distance, obstacle };
        }
    }
}

/// Acha o primeiro encontro entre a bola que segue `ray` e as bolas, tabelas, bicos e caçapas.
pub fn cast(ray: Ray, others: &[Ball], table: &Setup) -> Hit {
    let r = table.ball_radius;
    let mut best = Hit { distance: f64::INFINITY, obstacle: Obstacle::Nothing };
    for (index, ball) in others.iter().enumerate() {
        best.keep(ray.to_circle(ball.x, ball.y, 2.0 * r), Obstacle::Ball(index));
    }
    for pocket in &table.pockets {
        best.keep(ray.to_circle(pocket.x, pocket.y, pocket.r), Obstacle::Pocket);
    }
    for post in &table.posts {
        touch_round(&mut best, ray, post.x, post.y, r + post.r);
    }
    for segment in &table.segments {
        touch_segment(&mut best, ray, segment, r);
        if segment.jaw {
            touch_round(&mut best, ray, segment.x1, segment.y1, r);
            touch_round(&mut best, ray, segment.x2, segment.y2, r);
        }
    }
    best
}

fn touch_round(best: &mut Hit, ray: Ray, x: f64, y: f64, reach: f64) {
    let t = ray.to_circle(x, y, reach);
    if t < best.distance {
        let at = ray.at(t);
        best.keep(t, Obstacle::Jaw { nx: (at.x - x) / reach, ny: (at.y - y) / reach });
    }
}

fn touch_segment(best: &mut Hit, ray: Ray, s: &Segment, r: f64) {
    let (ex, ey) = (s.x2 - s.x1, s.y2 - s.y1);
    let len = length(ex, ey);
    let (mut nx, mut ny) = (-ey / len, ex / len);
    let mut gap = (ray.x - s.x1) * nx + (ray.y - s.y1) * ny;
    if gap < 0.0 {
        (nx, ny, gap) = (-nx, -ny, -gap);
    }
    let closing = -(ray.dx * nx + ray.dy * ny);
    if closing <= 1e-12 {
        return;
    }
    let t = ((gap - r) / closing).max(0.0);
    let at = ray.at(t);
    let along = ((at.x - s.x1) * ex + (at.y - s.y1) * ey) / (len * len);
    if (0.0..=1.0).contains(&along) {
        best.keep(t, if s.jaw { Obstacle::Jaw { nx, ny } } else { Obstacle::Rail { nx, ny } });
    }
}
