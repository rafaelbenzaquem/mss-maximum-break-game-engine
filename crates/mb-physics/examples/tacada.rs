//! Uma tacada de saída na Bola 9. Uso: `cargo run -p mb-physics --example tacada`

use mb_physics::{Ball, Choice, Cloth, Setup, Shot, Simulation, Style};

fn main() {
    let choice = Choice { cloth: Some(Cloth::Tournament), ..Choice::default() };
    let table = Setup::new(Style::NineBall, choice);
    let (head, foot, middle) = (table.head_x, table.foot_x, table.middle());
    let balls = vec![Ball::new(0, head, middle), Ball::new(1, foot, middle + 0.01)];

    let mut simulation = Simulation::new(table, balls);
    // Direção em radianos, força de 0 a 1 e o ponto de contato na branca: aqui, um pouco acima do centro.
    simulation.strike(Shot::from_parts(0.0, 0.6, 0.0, 0.3));
    let steps = simulation.settle();

    println!("{:.2} s até parar", f64::from(steps) * mb_physics::STEP);
    for ball in &simulation.balls {
        println!("bola {}: x = {:.4} m, y = {:.4} m, caçapa {:?}", ball.id, ball.x, ball.y, ball.pocket);
    }
    println!("primeira bola tocada: {:?}; tabelas: {}", simulation.events.first_hit, simulation.events.rails);
}
