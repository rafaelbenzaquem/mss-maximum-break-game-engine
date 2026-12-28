//! Simulação de todas as bolas de uma mesa, em passos fixos de [`STEP`].

use crate::{
    Ball, CUE, Events, PHYSICS_VERSION, STEP, Setup, Shot, ball_speed,
    collision::{hit_balls, hit_cushion, smaller},
    events::note,
    length, move_ball, strike_ball,
};

/// Mesa em movimento.
///
/// A ordem de tudo é fixa: bolas por número, tabelas e bicos na ordem da mesa. Ela faz parte do resultado.
#[derive(Clone, Debug)]
pub struct Simulation {
    /// Mesa.
    pub table: Setup,
    /// Bolas; a primeira é a branca.
    pub balls: Vec<Ball>,
    /// Velocidade máxima do taco, em m/s. As regras a aumentam na saída.
    pub strongest: f64,
    /// O que aconteceu desde a última tacada.
    pub events: Events,
}

impl Simulation {
    /// Mais passos do que qualquer tacada precisa: 90 segundos de mesa.
    const LONGEST: u32 = 180_000;

    /// Mesa com as bolas paradas.
    pub fn new(table: Setup, balls: Vec<Ball>) -> Self {
        Self { table, balls, strongest: CUE.strongest, events: Events::default() }
    }

    /// Alguma bola ainda anda?
    pub fn is_moving(&self) -> bool {
        self.balls.iter().any(Ball::is_moving)
    }

    /// Bate na branca e começa um relatório novo.
    pub fn strike(&mut self, shot: Shot) {
        let speed = ball_speed(shot, &self.table, self.strongest);
        strike_ball(&mut self.balls[0], shot, speed, &self.table);
        self.events = Events::default();
    }

    /// Avança até `steps` passos; devolve `false` quando tudo parou.
    pub fn advance(&mut self, steps: u32) -> bool {
        for _ in 0..steps {
            self.step();
            if !self.is_moving() {
                return false;
            }
        }
        self.is_moving()
    }

    /// Avança até tudo parar e devolve quantos passos foram.
    pub fn settle(&mut self) -> u32 {
        let mut steps = 0;
        while self.is_moving() && steps < Self::LONGEST {
            self.step();
            steps += 1;
        }
        steps
    }

    /// Avança um passo de [`STEP`] segundos.
    pub fn step(&mut self) {
        let Self { table, balls, events, .. } = self;
        for ball in balls.iter_mut().filter(|b| b.is_moving()) {
            move_ball(ball, STEP, table);
        }
        for i in 0..balls.len() {
            if balls[i].is_pocketed() {
                continue;
            }
            let (first, rest) = balls.split_at_mut(i + 1);
            let a = &mut first[i];
            for b in rest.iter_mut().filter(|b| !b.is_pocketed()) {
                touch_balls(a, b, table, events);
            }
        }
        let (w, h, r) = (table.width, table.height, table.ball_radius);
        for ball in balls.iter_mut().filter(|b| !b.is_pocketed()) {
            if ball.x < r || ball.x > w - r || ball.y < r || ball.y > h - r {
                touch_edge(ball, table, events);
            }
            if ball.x < table.head_x {
                note(&mut events.crossed, ball.id);
            }
        }
    }

    /// Resumo do estado em 64 bits (FNV-1a), com os bits exatos das posições, as caçapas e a ordem de queda.
    ///
    /// Serve para achar divergência entre quem simulou a mesma tacada. Não é prova contra fraude.
    pub fn state_hash(&self) -> u64 {
        let mut hash = 0xcbf2_9ce4_8422_2325_u64;
        let mut add = |bytes: &[u8]| {
            for &byte in bytes {
                hash = (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3);
            }
        };
        add(&PHYSICS_VERSION.to_le_bytes());
        for ball in &self.balls {
            add(&[ball.id, ball.pocket.unwrap_or(u8::MAX)]);
            add(&ball.x.to_bits().to_le_bytes());
            add(&ball.y.to_bits().to_le_bytes());
        }
        add(&self.events.pocketed);
        hash
    }
}

fn touch_balls(a: &mut Ball, b: &mut Ball, table: &Setup, events: &mut Events) {
    let min = 2.0 * table.ball_radius;
    let dx = b.x - a.x;
    let dy = b.y - a.y;
    let d2 = dx * dx + dy * dy;
    if d2 >= min * min {
        return;
    }
    let rx = b.vx - a.vx;
    let ry = b.vy - a.vy;
    let along = dx * rx + dy * ry;
    if along >= 0.0 {
        // Já se afastam: só desfaz a sobreposição.
        let d = if d2 == 0.0 { 1.0 } else { d2.sqrt() };
        let push = (min - d) / 2.0 / d;
        a.x -= dx * push;
        a.y -= dy * push;
        b.x += dx * push;
        b.y += dy * push;
        return;
    }
    // Volta ao instante exato do toque, para a direção do choque não depender do passo.
    let speed2 = rx * rx + ry * ry;
    let back = smaller(2.0 * STEP, ((along * along - speed2 * (d2 - min * min)).sqrt() + along) / speed2);
    a.x -= a.vx * back;
    a.y -= a.vy * back;
    b.x -= b.vx * back;
    b.y -= b.vy * back;
    let d = length(b.x - a.x, b.y - a.y);
    let nx = (b.x - a.x) / d;
    let ny = (b.y - a.y) / d;
    hit_balls(a, b, nx, ny, table);
    a.x += a.vx * back;
    a.y += a.vy * back;
    b.x += b.vx * back;
    b.y += b.vy * back;
    events.ball_hits += 1;
    if events.first_hit.is_none() && (a.id == 0 || b.id == 0) {
        events.first_hit = Some(if a.id == 0 { b.id } else { a.id });
    }
}

fn touch_edge(ball: &mut Ball, table: &Setup, events: &mut Events) {
    if fall(ball, table, events) {
        return;
    }
    let r = table.ball_radius;
    for s in &table.segments {
        let ex = s.x2 - s.x1;
        let ey = s.y2 - s.y1;
        let t = crate::clamp(((ball.x - s.x1) * ex + (ball.y - s.y1) * ey) / (ex * ex + ey * ey), 0.0, 1.0);
        touch_point(ball, s.x1 + t * ex, s.y1 + t * ey, r, table, events);
    }
    for post in &table.posts {
        touch_point(ball, post.x, post.y, r + post.r, table, events);
    }
}

/// Encosta a bola num ponto da borracha, a `reach` do centro dela.
fn touch_point(ball: &mut Ball, px: f64, py: f64, reach: f64, table: &Setup, events: &mut Events) {
    let dx = ball.x - px;
    let dy = ball.y - py;
    let d = length(dx, dy);
    if d >= reach || d == 0.0 {
        return;
    }
    let nx = dx / d;
    let ny = dy / d;
    let vn = ball.vx * nx + ball.vy * ny;
    ball.x = px + nx * reach;
    ball.y = py + ny * reach;
    if vn >= 0.0 {
        return;
    }
    hit_cushion(ball, nx, ny, table);
    events.rails += 1;
    note(&mut events.railed, ball.id);
    if events.first_hit.is_some() {
        events.rail_after_contact = true;
    }
}

/// A bola cai quando o centro dela passa da borda do buraco. Fora da mesa, cai na caçapa mais próxima.
fn fall(ball: &mut Ball, table: &Setup, events: &mut Events) -> bool {
    let (w, h, r) = (table.width, table.height, table.ball_radius);
    let outside = ball.x < -r || ball.x > w + r || ball.y < -r || ball.y > h + r;
    let mut nearest = None;
    let mut best = f64::INFINITY;
    for (index, pocket) in (0_u8..).zip(&table.pockets) {
        let d = length(ball.x - pocket.x, ball.y - pocket.y);
        if (d < pocket.r || outside) && d < best {
            best = d;
            nearest = Some(index);
        }
    }
    if nearest.is_none() {
        return false;
    }
    ball.rest();
    ball.pocket = nearest;
    events.pocketed.push(ball.id);
    true
}
