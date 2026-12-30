//! O computador joga partidas inteiras, dentro das regras, e o nível de cima vence.

mod comum;

use comum::{Tally, act, play, start};
use mb_bot::Level;
use mb_physics::Style;

/// Cada partida tem de acabar, e `better` tem de ganhar a maioria.
fn beats(style: Style, worse: Level, better: Level, games: u64) {
    let mut tallies = [Tally::default(); 2];
    for i in 0..games {
        assert!(play(style, i + 1, [worse, better], (i % 2) as usize, &mut tallies), "{style:?}: partida {i} sem fim");
    }
    let [lost, won] = tallies.map(|tally| tally.wins);
    assert!(won > lost, "{style:?}: {better:?} {won} × {lost} {worse:?}");
}

/// As mesmas quinze jogadas em toda plataforma, bit a bit. Mudar a física, as regras ou o computador muda estes números:
/// confira se era a intenção antes de trocá-los.
#[test]
fn mesmas_jogadas_em_toda_plataforma() {
    let expected = [
        (Style::EightBall, 11_824_691_338_825_982_693),
        (Style::NineBall, 10_548_603_251_952_333_843),
        (Style::Brazilian, 14_108_080_892_088_255_488),
        (Style::Snooker, 18_392_950_120_713_950_647),
    ];
    let played = expected.map(|(style, _)| {
        let mut game = start(style, 5);
        for turn in 0..15 {
            if game.rules().is_over() {
                break;
            }
            act(&mut game, Level::ALL[turn % 3], turn as u64);
        }
        (style, game.desk().simulation.state_hash())
    });
    assert_eq!(played, expected);
}

#[test]
fn medio_vence_facil_na_bola_8() {
    beats(Style::EightBall, Level::Easy, Level::Medium, 5);
}

#[test]
fn medio_vence_facil_na_bola_9() {
    beats(Style::NineBall, Level::Easy, Level::Medium, 5);
}

#[test]
fn medio_vence_facil_na_sinuca_brasileira() {
    beats(Style::Brazilian, Level::Easy, Level::Medium, 3);
}

#[test]
fn medio_vence_facil_no_snooker() {
    beats(Style::Snooker, Level::Easy, Level::Medium, 1);
}

#[test]
fn dificil_vence_medio_na_bola_8() {
    beats(Style::EightBall, Level::Medium, Level::Hard, 5);
}

#[test]
fn dificil_vence_medio_na_bola_9() {
    beats(Style::NineBall, Level::Medium, Level::Hard, 5);
}

#[test]
fn dificil_vence_medio_na_sinuca_brasileira() {
    beats(Style::Brazilian, Level::Medium, Level::Hard, 3);
}

#[test]
fn dificil_vence_medio_no_snooker() {
    beats(Style::Snooker, Level::Medium, Level::Hard, 1);
}
