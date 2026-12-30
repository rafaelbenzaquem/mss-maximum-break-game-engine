//! Refaz em Rust, passo a passo, as partidas gravadas do protótipo.
//!
//! A posição final das bolas e o relatório da física vêm do arquivo: aqui só as regras estão em teste.

use mb_physics::{Ball, Choice as Equipment, Events, Point, Setup, Shot, Spin, Style, Table, Turn};
use mb_rules::{Brazilian, Choice, Draw, EightBall, Game, NineBall, Outcome, Practice, Snooker};
use serde_json::Value;

/// O que aconteceu num passo.
pub enum Done {
    Started,
    Placed,
    Shot(Outcome),
    Chose,
    Pushed,
    Conceded,
    Other,
}

pub fn matches() -> Vec<Vec<Value>> {
    let file: Value = serde_json::from_str(include_str!("../vetores/partidas.json")).unwrap();
    file["partidas"].as_array().unwrap().iter().map(|m| m.as_array().unwrap().clone()).collect()
}

fn small(value: &Value) -> u8 {
    value.as_u64().unwrap() as u8
}

pub fn ids(value: &Value) -> Vec<u8> {
    value.as_array().map_or(Vec::new(), |list| list.iter().map(small).collect())
}

fn balls(value: &Value) -> Vec<Ball> {
    let ball = |entry: &Value| {
        let id = small(&entry[0]);
        match entry[2].as_f64() {
            Some(y) => Ball::new(id, entry[1].as_f64().unwrap(), y),
            None => Ball { pocket: Some(small(&entry[1])), ..Ball::new(id, 0.0, 0.0) },
        }
    };
    value.as_array().unwrap().iter().map(ball).collect()
}

fn start(step: &Value) -> Game {
    let kind = step["game"].as_str().unwrap();
    let style = match kind {
        "nine" => Style::NineBall,
        "snooker" => Style::Snooker,
        "brazilian" => Style::Brazilian,
        _ => Style::EightBall,
    };
    let table = Table::ALL.into_iter().find(|t| t.id() == step["table"]);
    let (setup, draw) = (Setup::new(style, Equipment { table, ..Equipment::default() }), Draw::new(7));
    match kind {
        "eight" => Game::Eight(EightBall::new(setup, draw)),
        "practice" => Game::Practice(Practice::new(setup, draw, 0)),
        "nine" => Game::Nine(NineBall::new(setup, draw, 2)),
        "snooker" => Game::Snooker(Snooker::new(setup, draw, 2)),
        _ => Game::Brazilian(Brazilian::new(setup, draw, 2)),
    }
}

fn next(game: &mut Game) {
    match game {
        Game::Eight(g) => g.restart(),
        Game::Practice(g) => g.restart(),
        Game::Nine(g) => g.next_rack(),
        Game::Snooker(g) => g.next_frame(),
        Game::Brazilian(g) => g.next_frame(),
    }
}

fn shoot(game: &mut Game, step: &Value) -> Outcome {
    let (shot, seen) = (&step["shot"], &step["events"]);
    let int = |key: &str| shot[key].as_i64().unwrap();
    let shot = Shot {
        direction: Turn(int("turn") as u32),
        power: int("power") as u16,
        spin: Spin { x: int("x") as i16, y: int("y") as i16 },
    };
    let events = Events {
        first_hit: seen["firstHit"].as_u64().map(|id| id as u8),
        pocketed: ids(&seen["pocketed"]),
        rails: seen["rails"].as_u64().unwrap() as u32,
        rail_after_contact: seen["railAfterContact"].as_bool().unwrap(),
        ball_hits: 0,
        railed: ids(&seen["railed"]),
        crossed: ids(&seen["crossed"]),
    };
    let rules = game.rules_mut();
    assert!(rules.can_shoot(), "a tacada deveria ser permitida");
    rules.prepare(shot);
    rules.desk_mut().simulation.balls = balls(&step["end"]);
    rules.resolve(&events)
}

fn choose(game: &mut Game, id: &str) -> bool {
    let choice = match id {
        "play" => Choice::Play,
        "pass" => Choice::Pass,
        "again" => Choice::Again,
        _ => Choice::Replace,
    };
    match game {
        Game::Nine(g) => g.choose(choice),
        Game::Snooker(g) => g.choose(choice),
        _ => false,
    }
}

fn simple(game: &mut Game, step: &Value) -> (bool, Done) {
    match (step["do"].as_str().unwrap(), game) {
        ("push", Game::Nine(g)) => (g.set_push_out(true), Done::Pushed),
        ("choose", g) => (choose(g, step["id"].as_str().unwrap()), Done::Chose),
        ("nominate", Game::Snooker(g)) => (g.nominate(Some(small(&step["id"]))), Done::Other),
        ("nominate", Game::Brazilian(g)) => (g.nominate(Some(small(&step["id"]))), Done::Other),
        ("concede", Game::Snooker(g)) => (g.concede(), Done::Conceded),
        ("concede", Game::Brazilian(g)) => (g.concede(), Done::Conceded),
        ("scores", Game::Snooker(Snooker { scores, .. }) | Game::Brazilian(Brazilian { scores, .. })) => {
            *scores = [0, 1].map(|i| step["scores"][i].as_u64().unwrap() as u32);
            (true, Done::Other)
        }
        (other, _) => panic!("passo desconhecido: {other}"),
    }
}

/// O sorteio do desempate é de cada lado: copia o do protótipo.
fn copy_coin(game: &mut Game, step: &Value) {
    if step["outcome"]["respotted"] == true
        && let Game::Snooker(Snooker { turn, .. }) | Game::Brazilian(Brazilian { turn, .. }) = game
    {
        *turn = step["state"]["turn"].as_u64().unwrap() as usize;
    }
}

/// Refaz a partida e chama `check` depois de cada passo.
pub fn replay(steps: &[Value], mut check: impl FnMut(&Game, &Value, &Done)) {
    let mut game = start(&steps[0]);
    for step in steps {
        let done = match step["do"].as_str().unwrap() {
            "start" | "next" => {
                if step["do"] == "next" {
                    next(&mut game);
                }
                game.rules_mut().desk_mut().simulation.balls = balls(&step["balls"]);
                Done::Started
            }
            "place" => {
                let at = Point { x: step["x"].as_f64().unwrap(), y: step["y"].as_f64().unwrap() };
                assert!(game.rules_mut().desk_mut().place_cue(at), "a branca deveria caber em {at:?}");
                Done::Placed
            }
            "shoot" => {
                let outcome = shoot(&mut game, step);
                copy_coin(&mut game, step);
                Done::Shot(outcome)
            }
            _ => {
                let (allowed, done) = simple(&mut game, step);
                assert!(allowed, "passo recusado: {}", step["do"]);
                done
            }
        };
        check(&game, step, &done);
    }
}
