//! Geometria da mesa: bocas das caçapas, caminhos livres e chance de encaçapar. Não simula nada.

use std::f64::consts::FRAC_1_SQRT_2;

use mb_physics::{Ball, Circle, Point, Setup, length, trig};
use mb_rules::Desk;

/// Corte mais fino que vale tentar: cosseno do ângulo entre a branca e a bola.
const THINNEST: f64 = 0.17;
/// Maior folga angular da bola visada, em radianos: bola na boca não é infalível.
const WIDEST: f64 = 0.6;
/// Parte do raio que precisa caber na boca: raspar no bico ainda pode cair.
const SNUG: f64 = 0.9;

/// Direção e distância de um ponto a outro.
pub(crate) fn toward(from: Point, to: Point) -> (Point, f64) {
    let (dx, dy) = (to.x - from.x, to.y - from.y);
    let distance = length(dx, dy).max(1e-9);
    (Point { x: dx / distance, y: dy / distance }, distance)
}

/// Ponto a `distance` metros de outro.
pub(crate) fn ahead(from: Point, heading: Point, distance: f64) -> Point {
    Point { x: from.x + heading.x * distance, y: from.y + heading.y * distance }
}

/// Ângulo de uma direção, em radianos.
pub(crate) fn angle_of(heading: Point) -> f64 {
    trig::atan2(heading.y, heading.x)
}

/// Direção de um ângulo em radianos.
pub(crate) fn heading_of(angle: f64) -> Point {
    let (y, x) = trig::sin_cos(angle);
    Point { x, y }
}

/// Chance de um erro normal ficar a menos de `deviations` desvios padrão de zero, com erro abaixo de 10⁻⁶.
///
/// Função erro de Abramowitz e Stegun, 7.1.28: só usa as operações que dão os mesmos bits em toda plataforma.
fn within(deviations: f64) -> f64 {
    const TERMS: [f64; 6] =
        [0.000_043_063_8, 0.000_276_567_2, 0.000_152_014_3, 0.009_270_527_2, 0.042_282_012_3, 0.070_523_078_4];
    let x = deviations * FRAC_1_SQRT_2;
    let sum = 1.0 + x * TERMS.iter().fold(0.0, |sum, term| sum * x + term);
    // Potência 16.
    let power = (0..4).fold(sum, |value, _| value * value);
    1.0 - 1.0 / power
}

fn dot(a: Point, b: Point) -> f64 {
    a.x * b.x + a.y * b.y
}

pub(crate) const fn spot(ball: &Ball) -> Point {
    Point { x: ball.x, y: ball.y }
}

/// Boca de uma caçapa.
#[derive(Clone, Copy, Debug)]
struct Mouth {
    at: Point,
    /// Metade da abertura.
    half: f64,
    /// De fora para dentro da mesa.
    axis: Point,
    /// A tabela ajuda a bola que vem rente a ela? Só nos cantos.
    corner: bool,
}

/// Jogada de encaçapar vista de cima.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Pot {
    pub target: u8,
    /// Direção em que a bola precisa sair.
    pub heading: Point,
    /// Distância da branca até o contato.
    pub cue_run: f64,
    /// Distância da bola até a boca.
    pub run: f64,
    /// Cosseno do corte: 1 de cheio, perto de 0 de raspão.
    pub cut: f64,
    /// Erro de direção que ainda encaçapa, em radianos.
    pub slack: f64,
}

impl Pot {
    /// Chance de encaçapar com este desvio padrão na direção.
    pub fn odds(&self, aim: f64) -> f64 {
        within(self.slack / aim)
    }
}

/// Mesa com as bolas em jogo, sem a branca.
pub(crate) struct Layout {
    balls: Vec<Ball>,
    mouths: Vec<Mouth>,
    size: Point,
    radius: f64,
}

impl Layout {
    pub fn new(desk: &Desk) -> Self {
        let table = desk.table();
        Self {
            balls: desk.balls()[1..].iter().filter(|ball| !ball.is_pocketed()).copied().collect(),
            mouths: mouths(table),
            size: Point { x: table.width, y: table.height },
            radius: table.ball_radius,
        }
    }

    pub fn ball(&self, id: u8) -> Option<Point> {
        self.balls.iter().find(|ball| ball.id == id).map(spot)
    }

    /// Bola passa de um ponto a outro sem encostar nas demais?
    pub fn is_clear(&self, from: Point, to: Point, ignore: u8) -> bool {
        let (heading, distance) = toward(from, to);
        let reach = 2.0 * self.radius;
        self.balls.iter().filter(|ball| ball.id != ignore).all(|ball| {
            let offset = Point { x: ball.x - from.x, y: ball.y - from.y };
            let along = dot(offset, heading).clamp(0.0, distance);
            let near = ahead(from, heading, along);
            ball.distance_to(near.x, near.y) >= reach
        })
    }

    fn holds(&self, at: Point) -> bool {
        // Um milímetro de folga: bola colada na tabela ainda deixa a branca encostar nela.
        let r = self.radius - 0.001;
        at.x >= r && at.x <= self.size.x - r && at.y >= r && at.y <= self.size.y - r
    }

    /// Saídas livres de uma bola para as caçapas: direção, distância e folga angular.
    pub fn exits(&self, target: u8) -> Vec<(Point, f64, f64)> {
        let Some(from) = self.ball(target) else { return Vec::new() };
        let exit = |mouth: &Mouth| {
            let (heading, run) = toward(from, mouth.at);
            let facing = -dot(heading, mouth.axis);
            let open = if mouth.corner { facing.max(0.75) } else { facing };
            let room = mouth.half * open - self.radius * SNUG;
            let free = room > 0.0 && self.is_clear(from, mouth.at, target);
            free.then(|| (heading, run, (room / run).min(WIDEST)))
        };
        self.mouths.iter().filter_map(exit).collect()
    }

    /// Onde a branca encosta na bola para mandá-la nesta direção.
    pub fn ghost(&self, target: Point, heading: Point) -> Point {
        ahead(target, heading, -2.0 * self.radius)
    }

    /// Jogadas de encaçapar uma bola com a branca neste ponto.
    pub fn pots(&self, cue: Point, target: u8) -> Vec<Pot> {
        let Some(at) = self.ball(target) else { return Vec::new() };
        let pot = |(heading, run, room): (Point, f64, f64)| {
            let ghost = self.ghost(at, heading);
            let (sight, cue_run) = toward(cue, ghost);
            let cut = dot(sight, heading);
            let open = cut > THINNEST && self.holds(ghost) && self.is_clear(cue, ghost, target);
            let slack = room * 2.0 * self.radius * cut / cue_run.max(self.radius);
            open.then_some(Pot { target, heading, cue_run, run, cut, slack })
        };
        self.exits(target).into_iter().filter_map(pot).collect()
    }
}

/// Bocas na ordem das caçapas da mesa, medidas pelas pontas das tabelas e pelos bicos arredondados, quando há.
fn mouths(table: &Setup) -> Vec<Mouth> {
    let rails = table.segments.iter().filter(|segment| !segment.jaw);
    let ends: Vec<Circle> =
        rails.flat_map(|s| [Circle { x: s.x1, y: s.y1, r: 0.0 }, Circle { x: s.x2, y: s.y2, r: 0.0 }]).collect();
    let tips = if table.posts.is_empty() { &ends } else { &table.posts };
    let mouth = |pocket: &Circle| {
        let (a, b) = nearest_two(&ends, pocket);
        let (c, d) = nearest_two(tips, pocket);
        let at = Point { x: (a.x + b.x) / 2.0, y: (a.y + b.y) / 2.0 };
        let (axis, _) = toward(centre(pocket), at);
        Mouth { at, half: toward(centre(&c), centre(&d)).1 / 2.0 - c.r, axis, corner: axis.x.abs() > 0.1 }
    };
    table.pockets.iter().map(mouth).collect()
}

const fn centre(circle: &Circle) -> Point {
    Point { x: circle.x, y: circle.y }
}

fn nearest_two(circles: &[Circle], to: &Circle) -> (Circle, Circle) {
    let far = |circle: &Circle| toward(centre(circle), centre(to)).1;
    let mut sorted = circles.to_vec();
    sorted.sort_by(|a, b| far(a).total_cmp(&far(b)));
    (sorted[0], sorted[1])
}

#[cfg(test)]
mod tests {
    use mb_physics::{Choice, Style};
    use mb_rules::Zone;

    use super::*;

    fn desk(style: Style, balls: &[(f64, f64)]) -> Desk {
        let table = Setup::new(style, Choice::default());
        let balls = (0..).zip(balls).map(|(id, &(x, y))| Ball::new(id, x * table.width, y * table.height)).collect();
        Desk::new(table, balls, Zone::Anywhere)
    }

    #[test]
    fn toda_mesa_tem_seis_bocas_mais_largas_que_a_bola() {
        for style in [Style::EightBall, Style::NineBall, Style::Brazilian, Style::Snooker] {
            let table = Setup::new(style, Choice::default());
            let mouths = mouths(&table);
            assert_eq!(mouths.len(), 6);
            for mouth in mouths {
                assert!(mouth.half > table.ball_radius && mouth.half < 3.0 * table.ball_radius, "{style:?} {mouth:?}");
            }
        }
    }

    #[test]
    fn bola_no_caminho_fecha_a_jogada() {
        let open = Layout::new(&desk(Style::EightBall, &[(0.5, 0.5), (0.7, 0.3)]));
        let cue = Point { x: 0.5 * open.size.x, y: 0.5 * open.size.y };
        let pots = open.pots(cue, 1);
        assert!(!pots.is_empty());
        let shut = Layout::new(&desk(Style::EightBall, &[(0.5, 0.5), (0.7, 0.3), (0.6, 0.4)]));
        assert!(shut.pots(cue, 1).len() < pots.len());
    }

    #[test]
    fn chance_segue_a_curva_normal() {
        for (deviations, chance) in [(0.0, 0.0), (1.0, 0.682_689), (2.0, 0.954_500), (3.0, 0.997_300), (1e6, 1.0)] {
            assert!((within(deviations) - chance).abs() < 1e-6, "{deviations}: {}", within(deviations));
        }
    }

    #[test]
    fn jogada_mais_longa_tem_menos_chance() {
        let odds = |x: f64| {
            let layout = Layout::new(&desk(Style::EightBall, &[(x, 0.5), (0.8, 0.25)]));
            let cue = Point { x: x * layout.size.x, y: 0.5 * layout.size.y };
            layout.pots(cue, 1).iter().map(|pot| pot.odds(0.003)).fold(0.0, f64::max)
        };
        assert!(odds(0.65) > odds(0.3), "{} {}", odds(0.65), odds(0.3));
    }
}
