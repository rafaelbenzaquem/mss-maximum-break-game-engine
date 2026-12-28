//! O que tem de valer em qualquer tacada, mesmo com a física mudada: energia, limites da mesa e repetição.

use mb_physics::{Ball, Choice, Cloth, Setup, Shot, Simulation, Spin, Style, Turn, hit_balls, hit_cushion, length};

/// Sorteio reproduzível (SplitMix64), para as falhas se repetirem.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1_u64 << 53) as f64
    }

    fn around(&mut self, scale: f64) -> f64 {
        (self.unit() * 2.0 - 1.0) * scale
    }
}

fn setups() -> Vec<Setup> {
    let mut all = Vec::new();
    for style in Style::ALL {
        for &table in style.tables() {
            for balls in style.balls_for(table) {
                for cloth in Cloth::ALL {
                    let choice = Choice { table: Some(table), balls: Some(balls), cloth: Some(cloth) };
                    all.push(Setup::new(style, choice));
                }
            }
        }
    }
    all
}

/// Energia de movimento e de rotação por quilo. O momento de inércia da esfera é 2/5·m·r².
fn energy(balls: &[Ball], r: f64) -> f64 {
    balls
        .iter()
        .map(|b| {
            let spin = b.wx * b.wx + b.wy * b.wy + b.wz * b.wz;
            0.5 * (b.vx * b.vx + b.vy * b.vy) + 0.2 * r * r * spin
        })
        .sum()
}

fn loose(random: &mut Random, id: u8) -> Ball {
    Ball {
        vx: random.around(6.0),
        vy: random.around(6.0),
        wx: random.around(200.0),
        wy: random.around(200.0),
        wz: random.around(200.0),
        ..Ball::new(id, 1.0, 0.5)
    }
}

fn scattered(setup: &Setup, random: &mut Random, count: u8) -> Vec<Ball> {
    let (r, mut balls) = (setup.ball_radius, Vec::<Ball>::new());
    while balls.len() < usize::from(count) {
        let x = r + random.unit() * (setup.width - 2.0 * r);
        let y = r + random.unit() * (setup.height - 2.0 * r);
        if balls.iter().all(|b| b.distance_to(x, y) > 2.0 * r) {
            balls.push(Ball::new(balls.len() as u8, x, y));
        }
    }
    balls
}

fn any_shot(random: &mut Random) -> Shot {
    Shot {
        direction: Turn(random.next() as u32),
        power: (random.next() % 10_001) as u16,
        spin: Spin { x: random.around(1000.0) as i16, y: random.around(1000.0) as i16 },
    }
}

#[test]
fn sao_75_combinacoes() {
    assert_eq!(setups().len(), 75);
}

#[test]
fn choque_nao_cria_energia_e_conserva_o_movimento() {
    let (setup, mut random) = (Setup::new(Style::EightBall, Choice::default()), Random(1));
    for _ in 0..200_000 {
        let (nx, ny) = Turn(random.next() as u32).direction();
        let mut pair = [loose(&mut random, 0), loose(&mut random, 1)];
        let closing = (pair[0].vx - pair[1].vx) * nx + (pair[0].vy - pair[1].vy) * ny;
        if closing <= 0.0 {
            continue;
        }
        let before = (energy(&pair, setup.ball_radius), pair[0].vx + pair[1].vx, pair[0].vy + pair[1].vy);
        let [a, b] = &mut pair;
        hit_balls(a, b, nx, ny, &setup);
        assert!(energy(&pair, setup.ball_radius) <= before.0 * (1.0 + 1e-12), "o choque criou energia");
        assert!((pair[0].vx + pair[1].vx - before.1).abs() < 1e-12, "movimento em x");
        assert!((pair[0].vy + pair[1].vy - before.2).abs() < 1e-12, "movimento em y");
        let leaving = (pair[1].vx - pair[0].vx) * nx + (pair[1].vy - pair[0].vy) * ny;
        assert!((leaving - 0.95 * closing).abs() < 1e-12, "restituição entre bolas");
    }
}

#[test]
fn tabela_nao_cria_energia() {
    let mut random = Random(2);
    for setup in setups() {
        for _ in 0..4_000 {
            let (nx, ny) = Turn(random.next() as u32).direction();
            let mut ball = [loose(&mut random, 0)];
            if ball[0].vx * nx + ball[0].vy * ny >= 0.0 {
                continue;
            }
            let before = energy(&ball, setup.ball_radius);
            hit_cushion(&mut ball[0], nx, ny, &setup);
            assert!(energy(&ball, setup.ball_radius) <= before * (1.0 + 1e-12), "a tabela criou energia");
        }
    }
}

/// Toda bola termina parada na mesa ou numa caçapa, sem sobreposição e sem números inválidos.
#[test]
fn nenhuma_bola_sai_da_mesa() {
    let mut random = Random(3);
    for setup in setups() {
        for _ in 0..12 {
            let balls = scattered(&setup, &mut random, 9);
            let mut simulation = Simulation::new(setup.clone(), balls);
            let shot = any_shot(&mut random);
            simulation.strike(shot);
            let steps = simulation.settle();
            let context = format!("{} {} {} {shot:?}", setup.table.id(), setup.balls.id(), setup.cloth.id());
            assert!(!simulation.is_moving() && steps < 120_000, "{context}: não parou em 60 s");
            let (r, slack) = (setup.ball_radius, 0.06);
            for b in simulation.balls.iter().filter(|b| !b.is_pocketed()) {
                assert!(b.x.is_finite() && b.y.is_finite(), "{context}: {b:?}");
                let inside = b.x > r - slack && b.x < setup.width - r + slack;
                assert!(inside && b.y > r - slack && b.y < setup.height - r + slack, "{context}: {b:?}");
            }
            for (i, a) in simulation.balls.iter().enumerate().filter(|(_, b)| !b.is_pocketed()) {
                for b in simulation.balls[i + 1..].iter().filter(|b| !b.is_pocketed()) {
                    assert!(length(a.x - b.x, a.y - b.y) > 2.0 * r - 1e-4, "{context}: {a:?} dentro de {b:?}");
                }
            }
        }
    }
}

#[test]
fn a_energia_da_mesa_so_diminui() {
    let mut random = Random(4);
    // Sem o feltro com pelo: ele empurra a bola que rola, então o modelo pode devolver energia a ela.
    for setup in setups().into_iter().filter(|s| s.surface.nap == 0.0) {
        let balls = scattered(&setup, &mut random, 9);
        let mut simulation = Simulation::new(setup, balls);
        simulation.strike(any_shot(&mut random));
        let r = simulation.table.ball_radius;
        let mut last = energy(&simulation.balls, r);
        while simulation.advance(1) {
            let now = energy(&simulation.balls, r);
            assert!(now <= last * (1.0 + 1e-12), "{now} depois de {last}");
            last = now;
        }
    }
}

#[test]
fn a_mesma_tacada_da_o_mesmo_resumo() {
    let mut random = Random(5);
    for setup in setups() {
        let balls = scattered(&setup, &mut random, 9);
        let shot = any_shot(&mut random);
        let play = |pause: u32| {
            let mut simulation = Simulation::new(setup.clone(), balls.clone());
            simulation.strike(shot);
            while simulation.advance(pause) {}
            simulation.state_hash()
        };
        // Avançar aos poucos, como numa tela, ou de uma vez dá o mesmo resultado.
        assert_eq!(play(33), play(u32::MAX));
    }
}

/// Resumo de tacadas feitas do começo ao fim pela biblioteca. Se mudar, a física mudou: aumente `PHYSICS_VERSION`.
#[test]
fn resumo_fixo_da_versao() {
    let (mut random, mut total) = (Random(6), 0_u64);
    for setup in setups() {
        let balls = scattered(&setup, &mut random, 9);
        let mut simulation = Simulation::new(setup, balls);
        simulation.strike(any_shot(&mut random));
        simulation.settle();
        total = total.rotate_left(7) ^ simulation.state_hash();
    }
    assert_eq!(total, 0xeb66_bd06_f573_0a77, "{total:#018x}");
}
