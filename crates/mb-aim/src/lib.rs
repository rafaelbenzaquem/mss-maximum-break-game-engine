//! Linha de mira: para onde a branca vai, com a mesma física da tacada.
//!
//! A branca anda reto até a tabela, rebate com o efeito e a força escolhidos e segue por alguns rebotes. A linha
//! termina na bola fantasma do primeiro contato, numa caçapa ou no último ponto de tabela.
//!
//! A mira é uma ajuda para o jogador. Quem decide o resultado é [`mb_physics::Simulation`].

mod cast;
mod path;

pub use cast::{Hit, Obstacle, Ray, cast};
use mb_physics::{Ball, Point, STEP, Setup, Shot, Simulation, ball_speed, hit_balls, hit_cushion, length, strike_ball};

/// Encontro da branca com a primeira bola.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Contact {
    /// Bola tocada.
    pub target: u8,
    /// Direção da bola tocada, com o desvio do atrito entre as bolas.
    pub object: Point,
    /// Direção da branca no instante do choque; zero no choque de cheio.
    pub cue: Point,
    /// Finura do corte: 0 de cheio, perto de 1 de raspão.
    pub cut: f64,
}

/// Linha de mira.
#[derive(Clone, Debug, PartialEq)]
pub struct AimLine {
    /// Um trecho por rebote, com os pontos da curva depois da tabela.
    pub paths: Vec<Vec<Point>>,
    /// Onde a linha termina: centro da branca no contato, na tabela ou na caçapa.
    pub end: Point,
    /// Primeira bola tocada, se houver.
    pub contact: Option<Contact>,
    /// A branca cai numa caçapa?
    pub falls: bool,
    /// Comprimento da linha, em metros.
    pub distance: f64,
    /// Tabelas tocadas antes do fim.
    pub bounces: u32,
}

/// Prevê o caminho da branca, que é a primeira bola da lista, por até `bounces` rebotes.
///
/// `strongest` é a velocidade máxima do taco, a mesma de [`Simulation::strongest`].
pub fn predict(table: &Setup, balls: &[Ball], strongest: f64, shot: Shot, bounces: u32) -> AimLine {
    let others: Vec<Ball> = balls.iter().filter(|b| b.id != 0 && !b.is_pocketed()).copied().collect();
    let mut ball = Ball::new(0, balls[0].x, balls[0].y);
    strike_ball(&mut ball, shot, ball_speed(shot, table, strongest), table);

    let mut line = AimLine {
        paths: Vec::new(),
        end: Point { x: ball.x, y: ball.y },
        contact: None,
        falls: false,
        distance: 0.0,
        bounces: 0,
    };
    loop {
        let from = Point { x: ball.x, y: ball.y };
        let mut path = vec![from];
        if line.bounces > 0 {
            path.extend(path::curve(&mut ball, &others, table));
        }
        let ray = Ray::along(&ball);
        let hit = cast(ray, &others, table);
        let to = ray.at(hit.distance);
        path.push(to);
        line.paths.push(path);
        line.end = to;
        line.distance += length(to.x - from.x, to.y - from.y);
        path::roll(&mut ball, hit.distance, table);
        match hit.obstacle {
            Obstacle::Ball(index) => line.contact = Some(contact(ball, others[index], ray, table)),
            Obstacle::Pocket => line.falls = true,
            Obstacle::Jaw { .. } => line.falls = drops(ball, table),
            Obstacle::Rail { nx, ny } if line.bounces < bounces => {
                hit_cushion(&mut ball, nx, ny, table);
                line.bounces += 1;
                continue;
            }
            Obstacle::Rail { .. } | Obstacle::Nothing => {}
        }
        return line;
    }
}

/// No bico, só a simulação diz se a branca cai ou volta.
fn drops(ball: Ball, table: &Setup) -> bool {
    let mut alone = Simulation::new(table.clone(), vec![ball]);
    alone.advance((0.5 / STEP) as u32);
    alone.balls[0].is_pocketed()
}

fn contact(ball: Ball, target: Ball, ray: Ray, table: &Setup) -> Contact {
    let d = length(target.x - ball.x, target.y - ball.y);
    let (nx, ny) = ((target.x - ball.x) / d, (target.y - ball.y) / d);
    let along = ray.dx * nx + ray.dy * ny;
    let (mut cue, mut object) = (ball, Ball::new(target.id, target.x, target.y));
    hit_balls(&mut cue, &mut object, nx, ny, table);
    let speed = object.speed();
    let speed = if speed == 0.0 { 1.0 } else { speed };
    let (cx, cy) = (ray.dx - along * nx, ray.dy - along * ny);
    let across = length(cx, cy);
    let cue = if across > 1e-3 { Point { x: cx / across, y: cy / across } } else { Point::default() };
    Contact { target: target.id, object: Point { x: object.vx / speed, y: object.vy / speed }, cue, cut: 1.0 - along }
}
