//! Trigonometria determinística: séries fixas, só com `+ − × ÷` e raiz quadrada.
//!
//! As funções da biblioteca padrão têm precisão que varia por plataforma e versão. Estas dão os mesmos bits em
//! toda parte, com erro de poucas unidades na última casa.

use core::cmp::Ordering;
use core::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2, FRAC_PI_4, PI};

/// Seno e cosseno de `x` entre 0 e π/4 (ou um pouco além), pela série de Taylor.
fn small_sin_cos(x: f64) -> (f64, f64) {
    const SIN: [f64; 8] = [
        1.0 / 355_687_428_096_000.0,
        -1.0 / 1_307_674_368_000.0,
        1.0 / 6_227_020_800.0,
        -1.0 / 39_916_800.0,
        1.0 / 362_880.0,
        -1.0 / 5_040.0,
        1.0 / 120.0,
        -1.0 / 6.0,
    ];
    const COS: [f64; 8] = [
        1.0 / 20_922_789_888_000.0,
        -1.0 / 87_178_291_200.0,
        1.0 / 479_001_600.0,
        -1.0 / 3_628_800.0,
        1.0 / 40_320.0,
        -1.0 / 720.0,
        1.0 / 24.0,
        -1.0 / 2.0,
    ];
    let z = x * x;
    let horner = |terms: &[f64; 8]| terms.iter().fold(0.0, |sum, term| sum * z + term);
    (x + x * (z * horner(&SIN)), 1.0 + z * horner(&COS))
}

/// Seno e cosseno de um ângulo no quarto de volta `quarter`, a partir dos do resto.
fn in_quarter(quarter: u32, (sin, cos): (f64, f64)) -> (f64, f64) {
    // `0.0 - v` em vez de `-v`, para não criar zero negativo.
    match quarter & 3 {
        0 => (sin, cos),
        1 => (cos, 0.0 - sin),
        2 => (0.0 - sin, 0.0 - cos),
        _ => (0.0 - cos, sin),
    }
}

/// Direção `(cos, sen)` de uma fração da volta em 32 bits: 0 aponta para `x` e 2³⁰ é um quarto de volta.
pub fn direction(turn: u32) -> (f64, f64) {
    const EIGHTH: u32 = 1 << 29;
    let unit = PI / f64::from(1_u32 << 31);
    let (quarter, rest) = (turn >> 30, turn & ((1 << 30) - 1));
    // Perto do fim do quarto, mede a partir do próximo eixo, onde a série é mais precisa.
    let (sin, cos) = match rest.cmp(&EIGHTH) {
        Ordering::Less => small_sin_cos(f64::from(rest) * unit),
        Ordering::Equal => (FRAC_1_SQRT_2, FRAC_1_SQRT_2),
        Ordering::Greater => {
            let (sin, cos) = small_sin_cos(f64::from((1 << 30) - rest) * unit);
            (cos, sin)
        }
    };
    let (sin, cos) = in_quarter(quarter, (sin, cos));
    (cos, sin)
}

/// Seno e cosseno de um ângulo em radianos. Para ângulos de poucas voltas, como os da mesa.
pub fn sin_cos(angle: f64) -> (f64, f64) {
    /// π/2 menos o `f64` mais próximo dele.
    const REST: f64 = 6.123_233_995_736_766e-17;
    let quarters = (angle / FRAC_PI_2 + 0.5).floor();
    let x = (angle - quarters * FRAC_PI_2) - quarters * REST;
    let (sin, cos) = small_sin_cos(x);
    in_quarter((quarters - (quarters / 4.0).floor() * 4.0) as u32, (sin, cos))
}

/// Arco tangente de `t` entre 0 e 1.
fn small_atan(t: f64) -> f64 {
    // Duas divisões do ângulo ao meio deixam a série com poucos termos.
    let half = |t: f64| t / (1.0 + (1.0 + t * t).sqrt());
    let t = half(half(t));
    let z = t * t;
    let sum = (0..=11).rev().fold(0.0, |sum, n| {
        let term = 1.0 / f64::from(2 * n + 1);
        term - z * sum
    });
    4.0 * t * sum
}

/// Ângulo do vetor `(x, y)`, em radianos, de −π a π.
pub fn atan2(y: f64, x: f64) -> f64 {
    let (ax, ay) = (x.abs(), y.abs());
    if ax == 0.0 && ay == 0.0 {
        return 0.0;
    }
    let first = if ay > ax {
        FRAC_PI_2 - small_atan(ax / ay)
    } else if ay == ax {
        FRAC_PI_4
    } else {
        small_atan(ay / ax)
    };
    let half = if x < 0.0 { PI - first } else { first };
    if y < 0.0 { 0.0 - half } else { half }
}

/// Arco seno, em radianos, para `v` entre −1 e 1.
pub fn asin(v: f64) -> f64 {
    atan2(v, ((1.0 - v) * (1.0 + v)).sqrt())
}
