//! Tempo de cálculo de tacadas inteiras. Uso: `cargo run --release -p mb-physics --example desempenho`

use std::time::Instant;

use mb_physics::{Ball, Choice, Setup, Shot, Simulation, Style, Turn};

fn main() {
    for (style, count) in
        [(Style::EightBall, 16_u8), (Style::NineBall, 10), (Style::Brazilian, 8), (Style::Snooker, 22)]
    {
        let setup = Setup::new(style, Choice::default());
        let mut times = Vec::new();
        let mut table_seconds = 0.0;
        for i in 0..200_u32 {
            // Bolas em grade, sem encostar, e uma tacada forte em direções diferentes.
            let place = |n: u8| {
                let (column, row) = (f64::from(n / 4), f64::from(n % 4));
                (setup.width * (0.12 + 0.13 * column), setup.height * (0.17 + 0.21 * row + 0.01 * column))
            };
            let balls = (0..count).map(|n| Ball::new(n, place(n).0, place(n).1)).collect();
            let mut simulation = Simulation::new(setup.clone(), balls);
            let shot = Shot { direction: Turn(i * 21_474_836), power: 9_000, ..Shot::default() };
            let start = Instant::now();
            simulation.strike(shot);
            let steps = simulation.settle();
            times.push(start.elapsed().as_secs_f64() * 1000.0);
            table_seconds += f64::from(steps) * mb_physics::STEP / 200.0;
        }
        times.sort_by(f64::total_cmp);
        println!(
            "{:8} {count:2} bolas: mediana {:.2} ms, 95% abaixo de {:.2} ms, {table_seconds:.1} s de mesa por tacada",
            style.id(),
            times[100],
            times[190]
        );
    }
}
