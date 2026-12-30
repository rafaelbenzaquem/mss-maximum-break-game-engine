//! O que o snooker e a sinuca brasileira têm em comum: marcas das cores, branca no "D", sinuca e bola encostada.

use mb_physics::{Ball, Point, Setup, Shot, clamp, is_free, length, trig};

use crate::{Desk, Zone};

const MM: f64 = 0.001;
/// Folga para considerar duas bolas encostadas.
const TOUCH: f64 = 0.5 * MM;

/// Marcas das cores e pontos do "D".
#[derive(Clone, Debug)]
pub(crate) struct Colours {
    /// Cores em ordem de valor, com a marca de cada uma.
    pub spots: Vec<(u8, Point)>,
    /// Posição inicial da branca.
    pub start: Point,
    hand: Vec<Point>,
}

impl Colours {
    pub fn new(table: &Setup, spots: Vec<(u8, Point)>) -> Self {
        let Some(marks) = table.marks else { return Self { spots, start: Point::default(), hand: Vec::new() } };
        let (d, step) = (marks.baulk, marks.baulk.r / 8.0);
        let mut hand = Vec::new();
        for i in 0..=8 {
            for k in -8..=8 {
                let (back, side) = (f64::from(i) * step, f64::from(k) * step);
                if length(back, side) <= d.r + 1e-9 {
                    hand.push(Point { x: d.x - back, y: d.y + side });
                }
            }
        }
        Self { spots, start: Point { x: d.x - d.r * 0.25, y: d.y + d.r * 0.5 }, hand }
    }

    fn spot(&self, id: u8) -> Point {
        self.spots.iter().find(|(spot, _)| *spot == id).map_or(self.start, |(_, at)| *at)
    }

    /// Devolve a branca ao "D", num ponto livre.
    pub fn return_cue(&self, desk: &mut Desk) {
        let r = desk.table().ball_radius;
        let free = |p: &&Point| is_free(desk.balls(), p.x, p.y, 0, r);
        let at = [&self.start].into_iter().chain(&self.hand).find(free).unwrap_or(&self.start);
        desk.put(0, *at);
    }

    /// Repõe cores: na própria marca; senão, na marca livre de maior valor; senão, junto da sua, rumo ao topo.
    pub fn respot(&self, desk: &mut Desk, ids: &[u8]) {
        let reach = desk.table().ball_radius + 0.05 * MM;
        let is_open = |desk: &Desk, at: Point, id: u8| is_free(desk.balls(), at.x, at.y, id, reach);
        let mut pending = ids.to_vec();
        pending.sort_unstable_by(|a, b| b.cmp(a));
        pending.retain(|&id| {
            let at = self.spot(id);
            let open = is_open(desk, at, id);
            if open {
                desk.put(id, at);
            }
            !open
        });
        for id in pending {
            match self.spots.iter().rev().find(|(_, at)| is_open(desk, *at, id)) {
                Some(&(_, at)) => desk.put(id, at),
                None => desk.spot_on_line(id, self.spot(id)),
            }
        }
    }

    /// Está em sinuca? Nenhuma bola da vez pode ser tocada nas duas bordas sem outra bola no caminho.
    pub fn is_snookered(&self, desk: &Desk, on: &[u8], ignore: Option<u8>) -> bool {
        let sight = Sight::new(desk, |b| Some(b.id) != ignore && !on.contains(&b.id));
        let r = desk.table().ball_radius;
        let cue = Point { x: desk.cue().x, y: desk.cue().y };
        let sees = |from: &Point| on.iter().any(|&id| sight.both_edges(*from, desk.ball(id)));
        if desk.hand == Some(Zone::InsideD) {
            !self.hand.iter().filter(|p| is_free(desk.balls(), p.x, p.y, 0, r)).any(sees)
        } else {
            !sees(&cue)
        }
    }
}

/// Bolas encostadas na branca.
pub(crate) fn touching(desk: &Desk) -> Vec<u8> {
    let reach = 2.0 * desk.table().ball_radius + TOUCH;
    let cue = desk.cue();
    desk.balls()[1..]
        .iter()
        .filter(|b| !b.is_pocketed() && b.distance_to(cue.x, cue.y) <= reach)
        .map(|b| b.id)
        .collect()
}

/// A tacada empurra a bola encostada?
pub(crate) fn pushes(desk: &Desk, id: u8, shot: Shot) -> bool {
    let ((dx, dy), b, cue) = (shot.direction.direction(), desk.ball(id), desk.cue());
    dx * (b.x - cue.x) + dy * (b.y - cue.y) > 1e-9
}

/// O que a branca alcança em linha reta, com as bolas que atrapalham.
pub(crate) struct Sight {
    blockers: Vec<Ball>,
    diameter: f64,
}

impl Sight {
    /// `blocks` diz quais bolas da mesa atrapalham.
    pub fn new(desk: &Desk, blocks: impl Fn(&Ball) -> bool) -> Self {
        let blockers = desk.balls()[1..].iter().filter(|b| !b.is_pocketed() && blocks(b)).copied().collect();
        Self { blockers, diameter: 2.0 * desk.table().ball_radius }
    }

    /// Chega à bola? `offset` vai de -1 (uma borda) a 1 (a outra); 0 é o centro.
    pub fn reaches(&self, from: Point, ball: &Ball, offset: f64) -> bool {
        let size = self.diameter;
        let (dx, dy) = (ball.x - from.x, ball.y - from.y);
        let d = length(dx, dy);
        if d <= size + TOUCH {
            return true;
        }
        // Raspa a borda da bola: gira a direção pelo ângulo que ela ocupa.
        let edge = trig::asin(size / d) * 0.999 * offset;
        let (sin, cos) = trig::sin_cos(edge);
        let across = d * sin;
        let travel = d * cos - (size * size - across * across).max(0.0).sqrt();
        let to =
            Point { x: from.x + (dx * cos - dy * sin) / d * travel, y: from.y + (dy * cos + dx * sin) / d * travel };
        self.blockers.iter().all(|b| distance_to_path(b, from, to) >= size - 0.02 * MM)
    }

    fn both_edges(&self, from: Point, ball: &Ball) -> bool {
        self.reaches(from, ball, -1.0) && self.reaches(from, ball, 1.0)
    }

    /// Alcança alguma parte da bola?
    pub fn any_part(&self, from: Point, ball: &Ball) -> bool {
        (-20..=20).any(|i| self.reaches(from, ball, f64::from(i) / 20.0))
    }
}

fn distance_to_path(ball: &Ball, from: Point, to: Point) -> f64 {
    let (dx, dy) = (to.x - from.x, to.y - from.y);
    let len2 = dx * dx + dy * dy;
    let len2 = if len2 == 0.0 { 1.0 } else { len2 };
    let t = clamp(((ball.x - from.x) * dx + (ball.y - from.y) * dy) / len2, 0.0, 1.0);
    ball.distance_to(from.x + t * dx, from.y + t * dy)
}
