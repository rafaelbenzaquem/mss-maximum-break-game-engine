//! As regras em Rust chegam ao mesmo estado do protótipo em cada passo de partidas inteiras.

mod comum;

use comum::{Done, ids, matches, replay};
use mb_rules::{Detail, Game, Group, On, Outcome, Phase};
use serde_json::{Value, json};

fn player(value: Option<usize>) -> Value {
    value.map_or(Value::Null, |p| json!(p))
}

/// Estado no formato do protótipo, com os campos que cada modalidade tem.
fn state(game: &Game) -> Value {
    let group = |g: Option<Group>| g.map(|g| if g == Group::Solids { "solids" } else { "stripes" });
    match game {
        Game::Eight(g) => json!({
            "turn": g.turn, "broken": g.broken, "winner": player(g.winner), "groups": g.groups.map(group),
        }),
        Game::Practice(g) => json!({
            "score": g.score, "combo": g.combo, "lives": g.lives, "next": g.next, "best": g.best,
        }),
        Game::Nine(g) => json!({
            "turn": g.turn, "broken": g.broken, "winner": player(g.winner), "fouls": g.fouls, "canPush": g.can_push,
            "pushing": g.pushing, "score": g.score, "matchOver": g.is_match_over() && g.winner.is_some(),
        }),
        Game::Brazilian(g) => json!({
            "turn": g.turn, "winner": player(g.winner), "scores": g.scores, "best": g.best, "run": g.run,
            "phase": match g.phase { Phase::Start => "start", Phase::Must => "must", Phase::Free => "free" },
            "opening": g.opening, "nominated": g.nominated, "freeBall": g.free_ball, "respotted": g.respotted,
            "frames": g.frames, "on": g.on, "left": g.points_left(),
            "matchOver": g.is_match_over() && g.winner.is_some(),
        }),
        Game::Snooker(g) => json!({
            "turn": g.turn, "winner": player(g.winner), "scores": g.scores, "best": g.best, "run": g.run,
            "nominated": g.nominated, "freeBall": g.free_ball, "misses": g.misses, "respotted": g.respotted,
            "frames": g.frames, "left": g.points_left(),
            "on": match g.on { On::Red => json!("red"), On::Colour => json!("colour"), On::Ball(id) => json!(id) },
            "choice": g.choice.map(|c| json!({"player": c.player, "freeBall": c.free_ball, "miss": c.miss})),
            "matchOver": g.is_match_over() && g.winner.is_some(),
        }),
    }
}

fn check_state(game: &Game, step: &Value, context: &str) {
    let expected = &step["state"];
    let over = expected["over"] == true;
    assert_eq!(game.rules().is_over(), over, "{context}: fim");
    assert_eq!(game.desk().hand.is_some(), expected["ballInHand"] == true, "{context}: bola na mão");
    for (key, value) in state(game).as_object().unwrap() {
        // Com a partida encerrada, estes campos não têm mais uso.
        if over && ["on", "left", "misses", "phase", "freeBall", "nominated", "turn"].contains(&key.as_str()) {
            continue;
        }
        assert_eq!(value, &expected[key], "{context}: {key}");
    }
    if let Some(targets) = expected.get("targets").filter(|_| !over) {
        let actual = game.rules().targets();
        let sorted = |mut list: Vec<u8>| {
            list.sort_unstable();
            list
        };
        assert_eq!(actual.map(sorted), (!targets.is_null()).then(|| sorted(ids(targets))), "{context}: alvos");
    }
}

fn check_balls(game: &Game, step: &Value, context: &str) {
    let Some(expected) = step["balls"].as_array() else { return };
    for (ball, value) in game.desk().balls().iter().zip(expected) {
        let place = match ball.pocket {
            Some(pocket) => vec![f64::from(pocket)],
            None => vec![ball.x, ball.y],
        };
        let numbers: Vec<f64> = value.as_array().unwrap()[1..].iter().map(|v| v.as_f64().unwrap()).collect();
        assert_eq!(place, numbers, "{context}: bola {}", ball.id);
    }
}

fn check_outcome(outcome: &Outcome, step: &Value, context: &str) {
    let expected = &step["outcome"];
    assert_eq!(outcome.is_foul(), !expected["foul"].is_null(), "{context}: falta");
    if !matches!(outcome.detail, Detail::Practice { .. }) {
        assert_eq!(player(outcome.winner), step["state"]["winner"], "{context}: vencedor");
    }
    let (castigo, miss, bad_break) = match outcome.detail {
        Detail::Brazilian { castigo, .. } => (castigo, false, false),
        Detail::Snooker { miss, .. } => (false, miss, false),
        Detail::Nine { bad_break, .. } => (false, false, bad_break),
        _ => (false, false, false),
    };
    let flags = [
        ("scratch", outcome.scratch),
        ("freeBall", outcome.free_ball),
        ("castigo", castigo),
        ("miss", miss),
        ("badBreak", bad_break),
    ];
    for (key, value) in flags {
        assert_eq!(value, expected[key] == true, "{context}: {key}");
    }
    for (key, value) in [("points", outcome.points), ("penalty", outcome.penalty)] {
        assert_eq!(u64::from(value), expected[key].as_u64().unwrap_or(0), "{context}: {key}");
    }
    if let Some(kept) = expected["turnKept"].as_bool() {
        assert_eq!(outcome.turn_kept, kept, "{context}: continua");
    }
}

#[test]
fn mesmas_partidas_do_prototipo() {
    let mut checked = 0;
    for (m, steps) in matches().iter().enumerate() {
        let mut index = 0;
        replay(steps, |game, step, done| {
            let context = format!("partida {m}, passo {index}, {}", step["do"]);
            if let Done::Shot(outcome) = done {
                check_outcome(outcome, step, &context);
            }
            check_state(game, step, &context);
            check_balls(game, step, &context);
            (index, checked) = (index + 1, checked + 1);
        });
    }
    assert!(checked > 1000);
}
