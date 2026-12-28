//! O que o pano faz com a branca no caminho até o próximo encontro.

use mb_physics::{Ball, Point, STEP, Setup, length, move_ball};

use crate::cast::{Ray, cast};

/// Passo da mira: quatro vezes o da simulação, para a linha acompanhar o ponteiro sem atraso.
const AIM_STEP: f64 = 4.0 * STEP;

/// Leva a bola `distance` metros adiante, em linha reta, com o que o pano faz no caminho.
///
/// Se ela parasse antes, chega rolando devagar: a mira mostra a direção, não onde a tacada morre.
pub(crate) fn roll(ball: &mut Ball, distance: f64, table: &Setup) {
    let (ray, r) = (Ray::along(ball), table.ball_radius);
    let mut gone = 0.0;
    while gone < distance {
        let (x, y) = (ball.x, ball.y);
        move_ball(ball, AIM_STEP, table);
        if !ball.is_moving() {
            (ball.vx, ball.vy, ball.wx, ball.wy) = (ray.dx, ray.dy, ray.dy / r, -ray.dx / r);
            break;
        }
        gone += ball.distance_to(x, y);
    }
    let at = ray.at(distance);
    (ball.x, ball.y) = (at.x, at.y);
}

/// Depois da tabela a bola escorrega e o caminho faz curva: segue passo a passo até ela rolar ou encontrar algo.
pub(crate) fn curve(ball: &mut Ball, others: &[Ball], table: &Setup) -> Vec<Point> {
    let r = table.ball_radius;
    let mut points = Vec::new();
    for i in 0..400 {
        let slip = length(ball.vx + r * ball.wy, ball.vy - r * ball.wx);
        let speed = ball.speed();
        if slip <= 0.01 || speed <= 0.02 || cast(Ray::along(ball), others, table).distance <= speed * 8.0 * STEP {
            break;
        }
        move_ball(ball, AIM_STEP, table);
        if i % 8 == 7 {
            points.push(Point { x: ball.x, y: ball.y });
        }
    }
    points
}
