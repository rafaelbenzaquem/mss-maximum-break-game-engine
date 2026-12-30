//! Onde pôr a branca que está na mão.

use mb_physics::{Point, trig};
use mb_rules::{Desk, Game, Zone};

use crate::{
    layout::{Layout, ahead, spot},
    level::Skill,
    prey::{Prey, preys, promise},
};

/// Distâncias da branca à bola, em metros, e cortes, em radianos, com a mesa toda livre.
const RUNS: [f64; 3] = [0.35, 0.6, 0.2];
const CUTS: [f64; 5] = [0.3, -0.3, 0.0, 0.7, -0.7];
/// Pontos da área de saída: recuo e lado, em frações dela. Os primeiros são bem diferentes entre si.
const BACKS: [f64; 3] = [0.0, 0.3, 0.7];
const SIDES: [f64; 7] = [0.6, -0.6, 0.0, 0.9, -0.9, 0.3, -0.3];

/// Pontos permitidos da área de saída.
pub(crate) fn spots(desk: &Desk) -> Vec<Point> {
    let table = desk.table();
    let area = match (desk.hand, &table.marks) {
        (Some(Zone::InsideD), Some(marks)) => (marks.baulk.x, marks.baulk.r, marks.baulk.r),
        (Some(Zone::Anywhere), _) => (table.width * 0.75, table.width * 0.6, table.middle()),
        _ => (table.head_x, table.head_x * 0.8, table.middle()),
    };
    let (front, depth, side) = area;
    let at = |(back, across): (f64, f64)| {
        desk.clamp_hand(Point { x: front - back * depth, y: table.middle() + across * side * 0.98 })
    };
    let pairs = BACKS.into_iter().flat_map(|back| SIDES.into_iter().map(move |across| (back, across)));
    // Onde as regras deixaram a branca sempre vale: garante um lugar mesmo com a área cheia.
    pairs.map(at).chain([spot(desk.cue())]).filter(|&at| desk.can_place_cue(at)).collect()
}

/// Pontos atrás de cada bola que ainda tem caçapa livre.
fn behind(desk: &Desk, layout: &Layout, preys: &[Prey]) -> Vec<Point> {
    let mut spots = Vec::new();
    for prey in preys {
        let Some(ball) = layout.ball(prey.id) else { continue };
        for (heading, ..) in layout.exits(prey.id) {
            let ghost = layout.ghost(ball, heading);
            for (cut, run) in CUTS.into_iter().flat_map(|cut| RUNS.map(|run| (cut, run))) {
                let (sin, cos) = trig::sin_cos(cut);
                let back = Point { x: heading.x * cos - heading.y * sin, y: heading.y * cos + heading.x * sin };
                spots.push(ahead(ghost, back, -run));
            }
        }
    }
    spots.retain(|&spot| desk.can_place_cue(spot));
    spots
}

/// Lugares para comparar, dos que mais prometem aos que menos prometem.
pub(crate) fn stances(game: &Game, skill: &Skill) -> Vec<Point> {
    let (desk, preys) = (game.desk(), preys(game));
    let layout = Layout::new(desk);
    let mut all = if desk.hand == Some(Zone::Anywhere) { behind(desk, &layout, &preys) } else { Vec::new() };
    if all.is_empty() {
        all = spots(desk);
    }
    let promise = |at| (at, promise(&layout, at, &preys, skill.aim));
    let mut ranked: Vec<(Point, f64)> = all.into_iter().map(promise).collect();
    ranked.sort_by(|a, b| b.1.total_cmp(&a.1));
    ranked.truncate(skill.stances);
    ranked.into_iter().map(|(at, _)| at).collect()
}
