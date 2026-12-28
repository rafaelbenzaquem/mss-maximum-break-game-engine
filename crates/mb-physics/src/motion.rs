//! Movimento de uma bola no pano: deslizamento, rolamento e repouso.

use crate::{Ball, Setup, length};

/// Avança a bola `h` segundos.
///
/// Enquanto o ponto de contato escorrega, o atrito freia a bola e muda a rotação. Quando ela passa a rolar, só a
/// resistência ao rolamento age, e o feltro com pelo a empurra para o topo da mesa.
#[inline]
pub fn move_ball(b: &mut Ball, h: f64, table: &Setup) {
    let r = table.ball_radius;
    let gravity = table.gravity;
    let surface = &table.surface;
    // Velocidade do ponto da bola que toca o pano: zero quando ela rola sem escorregar.
    let ux = b.vx + r * b.wy;
    let uy = b.vy - r * b.wx;
    let slip = length(ux, uy);
    let grip = surface.slide * gravity * h;
    if slip > 3.5 * grip {
        let fx = grip * ux / slip;
        let fy = grip * uy / slip;
        b.vx -= fx;
        b.vy -= fy;
        b.wx += 2.5 * fy / r;
        b.wy -= 2.5 * fx / r;
    } else {
        b.vx -= 2.0 / 7.0 * ux;
        b.vy -= 2.0 / 7.0 * uy;
        let speed = length(b.vx, b.vy);
        let loss = surface.roll * gravity * h;
        if speed <= loss * (1.0 + surface.nap) {
            b.rest();
            return;
        }
        b.vx += surface.nap * loss - loss * b.vx / speed;
        b.vy -= loss * b.vy / speed;
        b.wx = b.vy / r;
        b.wy = -b.vx / r;
    }
    let fade = surface.spin * h;
    b.wz = if b.wz > fade {
        b.wz - fade
    } else if b.wz < -fade {
        b.wz + fade
    } else {
        0.0
    };
    b.x += b.vx * h;
    b.y += b.vy * h;
}
