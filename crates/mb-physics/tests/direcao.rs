//! Direção e ângulos próprios: precisão, simetria e bits fixos.
#![allow(clippy::disallowed_methods, reason = "compara com a biblioteca padrão")]

use mb_physics::{Turn, trig};

/// Direções espalhadas por toda a volta, com os limites de cada oitavo.
fn turns() -> impl Iterator<Item = u32> {
    let edges = (0..8_u32).flat_map(|i| (-2..=2).map(move |d| (i << 29).wrapping_add_signed(d)));
    edges.chain((0..200_000_u32).map(|i| i.wrapping_mul(2_654_435_761)))
}

#[test]
fn direcao_e_unitaria_e_acompanha_a_biblioteca_padrao() {
    for turn in turns() {
        let (x, y) = trig::direction(turn);
        let (sin, cos) = Turn(turn).radians().sin_cos();
        assert!((x - cos).abs() < 1e-15 && (y - sin).abs() < 1e-15, "{turn}: ({x}, {y}) e ({cos}, {sin})");
        assert!((x * x + y * y - 1.0).abs() < 5e-16, "{turn}: comprimento");
    }
}

#[test]
fn eixos_sao_exatos_e_as_simetrias_tambem() {
    let quarter = 1_u32 << 30;
    let exact: Vec<_> = (0..4).map(|i| trig::direction(i * quarter)).collect();
    assert_eq!(exact, [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)]);
    for turn in turns() {
        let (x, y) = trig::direction(turn);
        assert_eq!(trig::direction(turn.wrapping_add(quarter)), (-y, x), "{turn}: um quarto de volta");
        assert_eq!(trig::direction(turn.wrapping_neg()), (x, -y), "{turn}: espelho");
    }
}

#[test]
fn angulos_inversos() {
    for turn in turns() {
        let angle = Turn(turn).radians() - core::f64::consts::PI;
        let (sin, cos) = trig::sin_cos(angle);
        assert!((sin - angle.sin()).abs() < 1e-15 && (cos - angle.cos()).abs() < 1e-15, "seno e cosseno de {angle}");
        assert!((trig::atan2(sin, cos) - angle.sin().atan2(angle.cos())).abs() < 2e-15, "atan2 de {angle}");
        assert!((trig::asin(sin) - sin.asin()).abs() < 1e-7, "asin de {sin}");
    }
    assert_eq!(trig::atan2(0.0, 0.0), 0.0);
}

#[test]
fn ida_e_volta_de_radianos_nao_muda_a_direcao() {
    for turn in turns() {
        let back = Turn::from_radians(Turn(turn).radians());
        assert!(back.0.wrapping_sub(turn).wrapping_add(1) <= 2, "{turn} voltou como {}", back.0);
    }
    assert_eq!(Turn::from_radians(-core::f64::consts::FRAC_PI_2), Turn(3 << 30));
    assert_eq!(Turn::from_radians(core::f64::consts::TAU), Turn(0));
}

/// Se estes bits mudarem, toda tacada muda: é preciso aumentar `PHYSICS_VERSION`.
#[test]
fn bits_fixos() {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for turn in turns() {
        let (x, y) = trig::direction(turn);
        for bits in [x.to_bits(), y.to_bits()] {
            hash = (hash ^ bits).wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    assert_eq!(hash, 0xdcc4_170b_f6f9_83e1, "{hash:#018x}");
}
