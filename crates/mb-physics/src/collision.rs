//! Choques de bola com bola e de bola com tabela.

use crate::{Ball, Setup};

/// Choque entre bolas de mesma massa. `(nx, ny)` é a direção de `a` para `b`, com comprimento 1.
///
/// Na normal vale a restituição. Na tangente, o atrito passa efeito e desvia um pouco a bola tocada.
#[inline]
pub fn hit_balls(a: &mut Ball, b: &mut Ball, nx: f64, ny: f64, table: &Setup) {
    let r = table.ball_radius;
    let rx = a.vx - b.vx;
    let ry = a.vy - b.vy;
    let closing = rx * nx + ry * ny;
    let wx = a.wx + b.wx;
    let wy = a.wy + b.wy;
    let wz = a.wz + b.wz;
    let sx = rx - closing * nx - r * wz * ny;
    let sy = ry - closing * ny + r * wz * nx;
    let sz = r * (wx * ny - wy * nx);
    let slip = (sx * sx + sy * sy + sz * sz).sqrt();
    let normal = (1.0 + table.ball_restitution) * closing / 2.0;
    a.vx -= normal * nx;
    a.vy -= normal * ny;
    b.vx += normal * nx;
    b.vy += normal * ny;
    if slip == 0.0 {
        return;
    }
    let k = smaller(table.ball_friction * normal, slip / 7.0) / slip;
    let fx = k * sx;
    let fy = k * sy;
    let fz = k * sz;
    let turn = 2.5 / r;
    a.vx -= fx;
    a.vy -= fy;
    b.vx += fx;
    b.vy += fy;
    let tx = turn * ny * fz;
    let ty = turn * -nx * fz;
    let tz = turn * (nx * fy - ny * fx);
    a.wx -= tx;
    a.wy -= ty;
    a.wz -= tz;
    b.wx -= tx;
    b.wy -= ty;
    b.wz -= tz;
}

/// Rebate na borracha. `(nx, ny)` aponta da tabela para a mesa, com comprimento 1.
///
/// O bico toca acima do centro da bola, e o atrito com o pano que o forra troca rotação por velocidade.
#[inline]
pub fn hit_cushion(b: &mut Ball, nx: f64, ny: f64, table: &Setup) {
    let r = table.ball_radius;
    let cushion = &table.cushion;
    let vn = b.vx * nx + b.vy * ny;
    let up = 2.0 * cushion.nose_height - 1.0;
    let flat = (1.0 - up * up).sqrt();
    let cx = -nx * flat;
    let cy = -ny * flat;
    let cz = -up;
    let out = (1.0 + cushion.restitution) * -vn;
    // No meio do choque, a velocidade normal é a média entre a de entrada e a de saída.
    let mid = vn + out / 2.0;
    let tx = b.vx - vn * nx + mid * nx;
    let ty = b.vy - vn * ny + mid * ny;
    let mut sx = tx + r * (b.wy * cz - b.wz * cy);
    let mut sy = ty + r * (b.wz * cx - b.wx * cz);
    let mut sz = r * (b.wx * cy - b.wy * cx);
    let along = sx * cx + sy * cy + sz * cz;
    sx -= along * cx;
    sy -= along * cy;
    sz -= along * cz;
    let slip = (sx * sx + sy * sy + sz * sz).sqrt();
    b.vx += out * nx;
    b.vy += out * ny;
    if slip == 0.0 {
        return;
    }
    let k = -smaller(cushion.friction * out / flat, 2.0 / 7.0 * slip) / slip;
    let fx = k * sx;
    let fy = k * sy;
    let fz = k * sz;
    let turn = 2.5 / r;
    b.vx += fx;
    b.vy += fy;
    b.wx += turn * (cy * fz - cz * fy);
    b.wy += turn * (cz * fx - cx * fz);
    b.wz += turn * (cx * fy - cy * fx);
}

/// O menor dos dois. Escrito à mão porque `f64::min` não garante o sinal do zero.
#[inline]
pub(crate) fn smaller(a: f64, b: f64) -> f64 {
    if a < b { a } else { b }
}
