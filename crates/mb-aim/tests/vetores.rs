//! A mira em Rust aponta para o mesmo lugar que a do protótipo em JavaScript.
//!
//! Ela não decide resultado, e o protótipo usa funções sem bits garantidos: aqui a tolerância é de 0,001 mm.

use mb_aim::predict;
use mb_physics::{Ball, Balls, CUE, Choice, Cloth, Setup, Shot, Spin, Style, Table, Turn};

fn number(word: &str) -> f64 {
    f64::from_bits(u64::from_str_radix(word, 16).unwrap())
}

fn setup(words: &[&str]) -> Setup {
    let style = Style::ALL.into_iter().find(|v| v.id() == words[0]).unwrap();
    let table = Table::ALL.into_iter().find(|v| v.id() == words[1]);
    let balls = Balls::ALL.into_iter().find(|v| v.id() == words[2]);
    let cloth = Cloth::ALL.into_iter().find(|v| v.id() == words[3]);
    Setup::new(style, Choice { table, balls, cloth })
}

#[test]
fn mesma_mira_do_prototipo() {
    let (mut table, mut balls, mut checked) = (None, Vec::new(), 0);
    for line in include_str!("vetores/mira.txt").lines().filter(|l| !l.starts_with('#') && !l.is_empty()) {
        let words: Vec<_> = line.split(' ').collect();
        match words[0] {
            "mesa" => {
                table = Some(setup(&words[1..]));
                balls.clear();
            }
            "bola" => balls.push(Ball::new(words[1].parse().unwrap(), number(words[2]), number(words[3]))),
            _ => {
                let int = |i: usize| words[i].parse::<i64>().unwrap();
                let shot = Shot {
                    direction: Turn(int(1) as u32),
                    power: int(2) as u16,
                    spin: Spin { x: int(3) as i16, y: int(4) as i16 },
                };
                let aim = predict(table.as_ref().unwrap(), &balls, CUE.strongest, shot, 1);
                let target = aim.contact.map_or("-".to_string(), |c| c.target.to_string());
                assert_eq!((target.as_str(), aim.falls, i64::from(aim.bounces)), (words[5], words[6] == "1", int(7)));
                let contact = aim.contact.map_or([0.0; 5], |c| [c.object.x, c.object.y, c.cue.x, c.cue.y, c.cut]);
                let actual = [&[aim.distance, aim.end.x, aim.end.y][..], &contact].concat();
                for (value, word) in actual.iter().zip(&words[8..]) {
                    assert!((value - number(word)).abs() < 1e-6, "{line}\n{aim:?}");
                }
                checked += 1;
            }
        }
    }
    assert_eq!(checked, 75 * 6);
}
