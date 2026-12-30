//! Põe os níveis para jogar entre si e mede vitórias, acertos e tempo de decisão.
//!
//! `cargo run --release -p mb-bot --example niveis -- [partidas]`

use std::{
    sync::{
        Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    thread,
};

#[path = "../tests/comum/mod.rs"]
mod comum;

use comum::{Tally, play};
use mb_bot::Level;
use mb_physics::Style;

/// Um confronto: modalidade e os dois níveis.
type Duel = (Style, [Level; 2]);

/// Soma as partidas de um nível.
fn join(one: Tally, other: Tally) -> Tally {
    Tally {
        wins: one.wins + other.wins,
        shots: one.shots + other.shots,
        potted: one.potted + other.potted,
        fouls: one.fouls + other.fouls,
        best: one.best.max(other.best),
        thought: one.thought + other.thought,
        longest: one.longest.max(other.longest),
    }
}

fn report((style, levels): Duel, results: &[([Tally; 2], bool)]) {
    let finished = results.iter().filter(|(_, ended)| *ended).count();
    println!("{style:?}, {finished} de {} partidas terminadas", results.len());
    for (side, level) in levels.into_iter().enumerate() {
        let t = results.iter().fold(Tally::default(), |sum, (tallies, _)| join(sum, tallies[side]));
        let share = |part: u32| f64::from(part) / f64::from(t.shots.max(1)) * 100.0;
        println!(
            "  {level:?}: {} vitórias, {:.0}% encaçapa, {:.0}% falta, maior tacada {}, pensa {:.0} ms (máx. {:.0})",
            t.wins,
            share(t.potted),
            share(t.fouls),
            t.best,
            t.thought.as_secs_f64() * 1000.0 / f64::from(t.shots.max(1)),
            t.longest.as_secs_f64() * 1000.0,
        );
    }
}

fn main() {
    let games = std::env::args().nth(1).and_then(|value| value.parse().ok()).unwrap_or(20);
    let styles = [Style::EightBall, Style::NineBall, Style::Brazilian, Style::Snooker];
    let pairs = [[Level::Easy, Level::Medium], [Level::Medium, Level::Hard]];
    let duels: Vec<Duel> = styles.into_iter().flat_map(|style| pairs.map(|levels| (style, levels))).collect();
    // As partidas mais longas primeiro, e dois núcleos livres para o resto do computador.
    let jobs: Vec<(usize, u64)> = (0..duels.len()).rev().flat_map(|duel| (0..games).map(move |i| (duel, i))).collect();
    let workers = thread::available_parallelism().map_or(1, |cores| cores.get().saturating_sub(2).max(1));
    let (next, results) = (AtomicUsize::new(0), Mutex::new(vec![Vec::new(); duels.len()]));
    thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                while let Some(&(duel, i)) = jobs.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let ((style, levels), mut tallies) = (duels[duel], [Tally::default(); 2]);
                    let ended = play(style, i + 1, levels, (i % 2) as usize, &mut tallies);
                    results.lock().expect("resultados")[duel].push((tallies, ended));
                }
            });
        }
    });
    for (duel, results) in duels.into_iter().zip(results.into_inner().expect("resultados")) {
        report(duel, &results);
    }
}
