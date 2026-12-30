//! Arrumação das bolas em cada modalidade.

use mb_physics::{Ball, Point, Setup};

use crate::Draw;

/// Folga entre bolas na arrumação: juntas, mas sem começar sobrepostas.
const GAP: f64 = 0.05 * 0.001;

fn spacing(table: &Setup) -> f64 {
    2.0 * table.ball_radius + GAP
}

/// Quinze posições do triângulo; 0 no ápice, 4 no centro, 10 e 14 nos cantos do fundo.
fn triangle(table: &Setup, apex: f64) -> Vec<Point> {
    let (gap, middle) = (spacing(table), table.height / 2.0);
    let row = |row: u8| {
        (0..=row).map(move |k| Point {
            x: apex + f64::from(row) * gap * 3.0_f64.sqrt() / 2.0,
            y: middle + (f64::from(k) - f64::from(row) / 2.0) * gap,
        })
    };
    (0..5).flat_map(row).collect()
}

/// Bolas de 0 a `count`, com a branca em `cue` e as outras ainda sem lugar.
fn loose(count: u8, cue: Point) -> Vec<Ball> {
    (0..=count).map(|id| Ball::new(id, cue.x, cue.y)).collect()
}

fn head(table: &Setup) -> Point {
    Point { x: table.head_x, y: table.height / 2.0 }
}

/// Bola 8: a 1 no ápice, a 8 no centro e uma bola de cada grupo nos cantos do fundo.
pub(crate) fn eight(table: &Setup, draw: &mut Draw) -> Vec<Ball> {
    let (mut solids, mut stripes) = ([2, 3, 4, 5, 6, 7].to_vec(), [9, 10, 11, 12, 13, 14, 15].to_vec());
    draw.shuffle(&mut solids);
    draw.shuffle(&mut stripes);
    let mut corners = [solids.pop(), stripes.pop()];
    if draw.coin() {
        corners.swap(0, 1);
    }
    let mut rest = [solids, stripes].concat();
    draw.shuffle(&mut rest);
    let mut order = Vec::new();
    for place in 0..15 {
        let id = match place {
            0 => Some(1),
            4 => Some(8),
            10 => corners[0],
            14 => corners[1],
            _ => rest.pop(),
        };
        order.extend(id);
    }
    place(table, &order)
}

/// Treino: a 1 no ápice e as outras em qualquer ordem.
pub(crate) fn practice(table: &Setup, draw: &mut Draw) -> Vec<Ball> {
    let mut order: Vec<u8> = (1..=15).collect();
    draw.shuffle(&mut order[1..]);
    place(table, &order)
}

fn place(table: &Setup, order: &[u8]) -> Vec<Ball> {
    let mut balls = loose(15, head(table));
    for (&id, at) in order.iter().zip(triangle(table, table.foot_x)) {
        balls[usize::from(id)].place(at.x, at.y);
    }
    balls
}

/// Bola 9, em losango: a 1 no ápice, voltada para a saída, e a 9 no centro, sobre a marca de pé.
pub(crate) fn nine(table: &Setup, draw: &mut Draw) -> Vec<Ball> {
    let (gap, middle) = (spacing(table), table.height / 2.0);
    let mut balls = loose(9, Point { x: table.head_x - 0.08, y: middle });
    let mut rest = [2, 3, 4, 5, 6, 7, 8];
    draw.shuffle(&mut rest);
    let order = [1, rest[0], rest[1], rest[2], 9, rest[3], rest[4], rest[5], rest[6]];
    let mut next = order.into_iter();
    for (row, count) in [1_u8, 2, 3, 2, 1].into_iter().enumerate() {
        for (k, id) in (0..count).zip(next.by_ref()) {
            balls[usize::from(id)].place(
                table.foot_x + (row as f64 - 2.0) * gap * 3.0_f64.sqrt() / 2.0,
                middle + (f64::from(k) - f64::from(count - 1) / 2.0) * gap,
            );
        }
    }
    balls
}

/// Snooker: vermelhas logo atrás da rosa e cores nas marcas.
pub(crate) fn snooker(table: &Setup, cue: Point, spots: &[(u8, Point)]) -> Vec<Ball> {
    let mut balls = loose(21, cue);
    let pink = table.marks.map_or(table.foot_x, |marks| marks.spots.pink.x);
    for (id, at) in (1_u8..).zip(triangle(table, pink + 2.0 * table.ball_radius + 0.001)) {
        balls[usize::from(id)].place(at.x, at.y);
    }
    on_spots(balls, spots)
}

/// Sinuca brasileira: cada bola na própria marca.
pub(crate) fn brazilian(cue: Point, spots: &[(u8, Point)]) -> Vec<Ball> {
    on_spots(loose(7, cue), spots)
}

fn on_spots(mut balls: Vec<Ball>, spots: &[(u8, Point)]) -> Vec<Ball> {
    for &(id, at) in spots {
        balls[usize::from(id)].place(at.x, at.y);
    }
    balls
}
