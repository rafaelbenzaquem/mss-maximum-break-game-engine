//! Decisões do computador em posições montadas.

use mb_bot::{Decision, Level, Plan, think};
use mb_physics::{Ball, Choice as Equipment, Setup, Style};
use mb_rules::{Choice, Draw, EightBall, Game, Group, NineBall, Outcome, Rules, Snooker};

const POOL: (f64, f64) = (2.54, 1.27);

/// Deixa na mesa só estas bolas. A primeira posição é a da branca.
fn arrange(game: &mut dyn Rules, cue: (f64, f64), balls: &[(u8, f64, f64)]) {
    let desk = game.desk_mut();
    for ball in &mut desk.simulation.balls {
        ball.pocket = Some(0);
    }
    let mut put = |id: u8, x: f64, y: f64| desk.simulation.balls[usize::from(id)] = Ball::new(id, x, y);
    put(0, cue.0, cue.1);
    for &(id, x, y) in balls {
        put(id, x, y);
    }
    (desk.hand, desk.shots) = (None, 1);
}

fn eight(cue: (f64, f64), balls: &[(u8, f64, f64)]) -> Game {
    let mut game = EightBall::new(Setup::new(Style::EightBall, Equipment::default()), Draw::new(1));
    (game.broken, game.groups) = (true, [Some(Group::Solids), Some(Group::Stripes)]);
    arrange(&mut game, cue, balls);
    Game::Eight(game)
}

fn nine(cue: (f64, f64), balls: &[(u8, f64, f64)]) -> NineBall {
    let mut game = NineBall::new(Setup::new(Style::NineBall, Equipment::default()), Draw::new(1), 1);
    game.broken = true;
    arrange(&mut game, cue, balls);
    game
}

fn plan(game: &Game, level: Level, seed: u64) -> Plan {
    match think(game, level, seed) {
        Decision::Play(plan) => plan,
        Decision::Choose(choice) => panic!("não havia escolha: {choice:?}"),
    }
}

fn shoot(game: &Game, plan: &Plan) -> Outcome {
    let mut game = game.clone();
    assert!(plan.set_up(&mut game) && game.rules_mut().shoot(plan.shot));
    game.rules_mut().advance(u32::MAX).expect("a tacada termina")
}

/// Quantas vezes, em dez, o resultado serve.
fn times(game: &Game, level: Level, good: impl Fn(&Outcome) -> bool) -> usize {
    (0..10).filter(|&seed| good(&shoot(game, &plan(game, level, seed)))).count()
}

#[test]
fn mesma_semente_mesma_decisao() {
    let game = eight((0.6, 0.6), &[(3, 1.6, 0.4), (8, 2.0, 0.9), (12, 1.2, 0.8)]);
    for level in Level::ALL {
        assert_eq!(think(&game, level, 5), think(&game, level, 5));
    }
}

#[test]
fn encacapa_a_bola_facil() {
    // Bola 3 perto do canto de cima, com a branca atrás dela.
    let game = eight((1.9, 0.62), &[(3, 2.3, 0.23), (8, 0.7, 0.9), (12, 0.6, 0.3)]);
    assert!(times(&game, Level::Hard, |outcome| outcome.potted == [3]) >= 9);
    assert!(times(&game, Level::Medium, |outcome| outcome.potted == [3]) >= 8);
}

#[test]
fn nivel_facil_erra_a_bola_longa() {
    let game = eight((0.4, 0.4), &[(3, 1.7, 0.8), (8, 0.7, 1.0), (12, 2.2, 0.3)]);
    let potted = |level| times(&game, level, |outcome| outcome.potted.contains(&3));
    let (easy, hard) = (potted(Level::Easy), potted(Level::Hard));
    assert!(easy <= 5 && hard >= 7, "fácil {easy}, difícil {hard}");
}

#[test]
fn so_toca_primeiro_o_que_pode() {
    // A listrada está mais fácil do que qualquer lisa.
    let game = eight((1.9, 0.62), &[(12, 2.3, 0.23), (3, 1.0, 1.0), (5, 0.5, 0.3), (8, 1.27, 0.2)]);
    assert!(times(&game, Level::Medium, |outcome| !outcome.is_foul()) >= 9);
}

#[test]
fn sai_da_sinuca_pela_tabela() {
    // A bola 1 está atrás de uma parede: não há caminho direto.
    let wall: Vec<(u8, f64, f64)> = (2..=7).map(|id| (id, 1.27, 0.635 + (f64::from(id) - 4.5) * 0.06)).collect();
    let balls: Vec<_> = wall.into_iter().chain([(1, 1.6, 0.635)]).collect();
    let game = Game::Nine(nine((0.8, 0.635), &balls));
    assert!(times(&game, Level::Hard, |outcome| !outcome.is_foul()) >= 7);
}

#[test]
fn bola_na_mao_vai_para_lugar_permitido() {
    let mut game = eight((0.6, 0.6), &[(3, 1.6, 0.4), (8, 2.0, 0.9), (12, 1.2, 0.8)]);
    game.rules_mut().desk_mut().hand = Some(mb_rules::Zone::Anywhere);
    for level in Level::ALL {
        let plan = plan(&game, level, 3);
        let at = plan.place.expect("a branca está na mão");
        assert!(game.desk().can_place_cue(at) && at.x < POOL.0 && at.y < POOL.1);
    }
    assert!(times(&game, Level::Hard, |outcome| outcome.potted.contains(&3)) >= 9);
}

#[test]
fn escolhe_conforme_a_mesa_depois_do_push_out() {
    let after_push = |cue, balls: &[(u8, f64, f64)]| {
        let mut game = nine(cue, balls);
        game.choice = Some(mb_rules::BreakChoice { player: 1, kind: mb_rules::ChoiceKind::Push });
        think(&Game::Nine(game), Level::Hard, 1)
    };
    let easy = after_push((1.9, 0.62), &[(1, 2.3, 0.23), (9, 0.7, 0.9)]);
    assert_eq!(easy, Decision::Choose(Choice::Play));
    // Bola 1 escondida atrás da 9: melhor devolver.
    let hidden = after_push((0.5, 0.635), &[(1, 1.7, 0.635), (9, 0.62, 0.635)]);
    assert_eq!(hidden, Decision::Choose(Choice::Pass));
}

#[test]
fn nomeia_a_cor_no_snooker() {
    let mut game = Snooker::new(Setup::new(Style::Snooker, Equipment::default()), Draw::new(1), 1);
    let black = (game.desk.ball(21).x, game.desk.ball(21).y);
    let colours: Vec<_> = (16..=21).map(|id| (id, game.desk.ball(id).x, game.desk.ball(id).y)).collect();
    arrange(&mut game, (black.0 - 0.5, black.1 - 0.35), &colours);
    game.on = mb_rules::On::Colour;
    let plan = plan(&Game::Snooker(game), Level::Hard, 1);
    assert!(plan.nominate.is_some_and(|id| id >= 16), "{plan:?}");
}
