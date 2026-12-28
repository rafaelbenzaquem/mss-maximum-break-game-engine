//! O porte dá os mesmos bits do protótipo em JavaScript. Sem tolerância: um bit de diferença reprova.
//!
//! Os arquivos em `tests/vetores/` são gerados por `tools/vetores/gerar.cjs`.

use mb_physics::{
    Ball, Balls, Choice, Cloth, Events, Setup, Shot, Simulation, Spin, Style, Table, Turn, ball_speed, hit_balls,
    hit_cushion, move_ball,
};

const STEP: f64 = mb_physics::STEP;

type Words<'a> = Vec<&'a str>;

fn lines(text: &str) -> impl Iterator<Item = Words<'_>> {
    text.lines().filter(|l| !l.starts_with('#') && !l.is_empty()).map(|l| l.split(' ').collect())
}

fn number(word: &str) -> f64 {
    f64::from_bits(u64::from_str_radix(word, 16).expect("bits em hexadecimal"))
}

fn numbers(words: &[&str]) -> Vec<f64> {
    words.iter().map(|w| number(w)).collect()
}

fn list(word: &str) -> Vec<u8> {
    if word == "-" { vec![] } else { word.split(',').map(|id| id.parse().unwrap()).collect() }
}

/// Compara os bits, para que nem um zero negativo passe despercebido.
fn same(actual: &[f64], expected: &[f64], what: &str) {
    let hex = |values: &[f64]| values.iter().map(|v| format!("{:016x}", v.to_bits())).collect::<Vec<_>>();
    assert_eq!(hex(actual), hex(expected), "{what}: {actual:?} deveria ser {expected:?}");
}

fn setup(words: &[&str]) -> Setup {
    let style = Style::ALL.into_iter().find(|v| v.id() == words[0]).unwrap();
    let choice = Choice {
        table: Table::ALL.into_iter().find(|v| v.id() == words[1]),
        balls: Balls::ALL.into_iter().find(|v| v.id() == words[2]),
        cloth: Cloth::ALL.into_iter().find(|v| v.id() == words[3]),
    };
    let setup = Setup::new(style, choice);
    assert_eq!([setup.table.id(), setup.balls.id(), setup.cloth.id()], words[1..4], "combinação aceita");
    setup
}

fn ball(id: u8, v: &[f64]) -> Ball {
    Ball { vx: v[2], vy: v[3], wx: v[4], wy: v[5], wz: v[6], ..Ball::new(id, v[0], v[1]) }
}

fn state(b: &Ball) -> [f64; 7] {
    [b.x, b.y, b.vx, b.vy, b.wx, b.wy, b.wz]
}

#[test]
fn perfis_e_geometria() {
    let (mut table, mut combos) = (None, 0);
    let (mut segments, mut posts, mut pockets) = (0, 0, 0);
    for words in lines(include_str!("vetores/perfis.txt")) {
        if words[0] == "mesa" {
            table = Some(setup(&words[1..]));
            combos += 1;
            (segments, posts, pockets) = (0, 0, 0);
            continue;
        }
        let s = table.as_ref().unwrap();
        let context = format!("{} {} {}", s.style.id(), s.table.id(), words[0]);
        match words[0] {
            "medidas" => same(
                &[
                    s.width,
                    s.height,
                    s.ball_radius,
                    s.ball_mass,
                    s.ball_restitution,
                    s.ball_friction,
                    s.gravity,
                    s.head_x,
                    s.foot_x,
                ],
                &numbers(&words[1..]),
                &context,
            ),
            "feltro" => {
                let (f, c) = (&s.surface, &s.cushion);
                let actual = [f.slide, f.roll, f.spin, f.nap, c.restitution, c.friction, c.nose_height];
                same(&actual, &numbers(&words[1..]), &context);
            }
            "trecho" => {
                let g = s.segments[segments];
                same(&[g.x1, g.y1, g.x2, g.y2], &numbers(&words[1..5]), &context);
                assert_eq!(g.jaw, words[5] == "1");
                segments += 1;
            }
            "bico" => {
                let p = s.posts[posts];
                same(&[p.x, p.y, p.r], &numbers(&words[1..]), &context);
                posts += 1;
            }
            "buraco" => {
                let p = s.pockets[pockets];
                same(&[p.x, p.y, p.r], &numbers(&words[1..]), &context);
                pockets += 1;
                assert!(
                    pockets < 6 || (segments, posts) == (s.segments.len(), s.posts.len()),
                    "{context}: sobra borda"
                );
            }
            other => panic!("linha desconhecida: {other}"),
        }
    }
    assert_eq!(combos, 75);
}

#[test]
fn contas_isoladas() {
    let (mut table, mut checked) = (None, 0);
    for words in lines(include_str!("vetores/contas.txt")) {
        if words[0] == "mesa" {
            table = Some(setup(&words[1..]));
            continue;
        }
        let s = table.as_ref().unwrap();
        match words[0] {
            "anda" => {
                let v = numbers(&words[1..]);
                let mut b = ball(0, &v[..7]);
                (0..50).for_each(|_| move_ball(&mut b, STEP, s));
                same(&state(&b), &v[7..], "anda");
            }
            "choque" => {
                let v = numbers(&words[1..]);
                let (mut a, mut b) = (ball(0, &v[2..9]), ball(1, &v[9..16]));
                hit_balls(&mut a, &mut b, v[0], v[1], s);
                same(&[state(&a), state(&b)].concat(), &v[16..], "choque");
            }
            "tabela" => {
                let v = numbers(&words[1..]);
                let mut b = ball(0, &v[2..9]);
                hit_cushion(&mut b, v[0], v[1], s);
                same(&state(&b), &v[9..], "tabela");
            }
            "forca" => {
                let shot = shot(&words[1..4]);
                same(&[ball_speed(shot, s, mb_physics::CUE.strongest)], &[number(words[4])], "força");
            }
            other => panic!("linha desconhecida: {other}"),
        }
        checked += 1;
    }
    assert_eq!(checked, 75 * 4 * 4);
}

fn shot(words: &[&str]) -> Shot {
    let int = |w: &str| w.parse::<i16>().unwrap();
    Shot { direction: Turn(0), power: words[0].parse().unwrap(), spin: Spin { x: int(words[1]), y: int(words[2]) } }
}

/// Resumo de 32 bits do estado de todas as bolas a cada 64 passos, igual ao do gerador.
fn follow(simulation: &mut Simulation) -> (u32, u32) {
    let (mut hash, mut steps) = (0x811c_9dc5_u32, 0);
    while simulation.is_moving() && steps < 180_000 {
        simulation.step();
        steps += 1;
        if steps % 64 != 0 {
            continue;
        }
        for value in simulation.balls.iter().flat_map(state) {
            let bits = value.to_bits();
            for half in [(bits >> 32) as u32, bits as u32] {
                hash = (hash ^ half).wrapping_mul(0x0100_0193);
            }
        }
    }
    (steps, hash)
}

#[test]
fn tacadas_inteiras() {
    let mut table = None;
    let mut balls = Vec::new();
    let mut simulation: Option<Simulation> = None;
    let (mut name, mut index, mut checked) = (String::new(), 0, 0);
    for words in lines(include_str!("vetores/tacadas.txt")) {
        match words[0] {
            "tacada" => {
                name = words[1..].join(" ");
                table = Some(setup(&words[2..]));
                (balls, index) = (Vec::new(), 0);
            }
            "bola" => balls.push(Ball::new(words[1].parse().unwrap(), number(words[2]), number(words[3]))),
            "sai" => {
                let s = table.take().unwrap();
                let v = numbers(&words[4..]);
                // A direção do protótipo vem de seno e cosseno da plataforma; aqui entram a velocidade e a rotação
                // já calculadas por ele. A direção própria do porte tem os próprios testes.
                let speed = ball_speed(shot(&words[1..4]), &s, v[0]);
                assert!((speed - mb_physics::length(v[1], v[2])).abs() < 1e-12, "{name}: velocidade de saída");
                let cue = &mut balls[0];
                (cue.vx, cue.vy, cue.wx, cue.wy, cue.wz) = (v[1], v[2], v[3], v[4], v[5]);
                simulation = Some(Simulation::new(s, std::mem::take(&mut balls)));
            }
            "passos" => {
                let (steps, hash) = follow(simulation.as_mut().unwrap());
                assert_eq!((steps.to_string(), format!("{hash:08x}")), (words[1].into(), words[2].into()), "{name}");
            }
            "fim" => {
                let b = &simulation.as_ref().unwrap().balls[index];
                assert_eq!(b.pocket.map_or("-".into(), |p| p.to_string()), words[2], "{name}: caçapa da {}", b.id);
                same(&[b.x, b.y], &numbers(&words[3..]), &format!("{name}: bola {}", b.id));
                index += 1;
            }
            "relato" => {
                let expected = Events {
                    first_hit: words[1].parse().ok(),
                    pocketed: list(words[2]),
                    rails: words[3].parse().unwrap(),
                    rail_after_contact: words[4] == "1",
                    ball_hits: words[5].parse().unwrap(),
                    railed: list(words[6]),
                    crossed: list(words[7]),
                };
                assert_eq!(simulation.as_ref().unwrap().events, expected, "{name}");
                checked += 1;
            }
            other => panic!("linha desconhecida: {other}"),
        }
    }
    assert_eq!(checked, 75 * 3);
}
