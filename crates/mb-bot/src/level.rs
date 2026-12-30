//! O que muda de um nível para outro.

use mb_physics::{Shot, Spin};
use mb_rules::Draw;

/// Nível do computador.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Level {
    /// Vê a bola mais fácil e bate; erra bastante.
    Easy,
    /// Escolhe entre algumas jogadas e pensa um pouco na próxima.
    #[default]
    Medium,
    /// Ensaia muitas jogadas, prepara a branca e se defende.
    Hard,
}

/// Jeito de bater: velocidade em relação à mínima para a bola chegar e efeito.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Stroke {
    pub pace: f64,
    pub side: f64,
    pub follow: f64,
}

const fn stroke(pace: f64, side: f64, follow: f64) -> Stroke {
    Stroke { pace, side, follow }
}

/// Mão e cabeça de um nível.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Skill {
    /// Desvio padrão da direção, em radianos.
    pub aim: f64,
    /// Desvio padrão da força, em fração dela.
    pub power: f64,
    /// Quantas bolas e caçapas chega a considerar.
    pub pots: usize,
    /// Jeitos de bater em cada uma.
    pub strokes: &'static [Stroke],
    /// Chance de encaçapar abaixo da qual também pensa em se defender.
    pub caution: f64,
    /// Bolas, pontos de contato (de -1 a 1) e velocidades da defesa, em m/s.
    pub cover: (usize, &'static [f64], &'static [f64]),
    /// Direções tentadas para sair de uma sinuca e tabelas que ele enxerga.
    pub escape: (u32, u32),
    /// Jogadas que repete com o próprio erro de mão, e quantas vezes.
    pub rehearsal: (usize, u64),
    /// Peso do que fica na mesa para a próxima tacada.
    pub foresight: f64,
    /// Posições da branca na mão que compara.
    pub stances: usize,
}

const EASY: Skill = Skill {
    aim: 0.0130,
    power: 0.12,
    pots: 3,
    strokes: &[stroke(1.8, 0.0, 0.0)],
    caution: 0.05,
    cover: (1, &[0.0], &[1.6]),
    escape: (90, 1),
    rehearsal: (0, 0),
    foresight: 0.0,
    stances: 1,
};

const MEDIUM: Skill = Skill {
    aim: 0.0030,
    power: 0.06,
    pots: 4,
    strokes: &[stroke(1.3, 0.0, 0.0), stroke(1.8, 0.0, 0.0), stroke(1.8, 0.0, 0.6), stroke(1.8, 0.0, -0.6)],
    caution: 0.25,
    cover: (2, &[-0.6, 0.0, 0.6], &[0.9, 1.8]),
    escape: (180, 2),
    rehearsal: (4, 3),
    foresight: 0.5,
    stances: 3,
};

const HARD: Skill = Skill {
    aim: 0.0008,
    power: 0.03,
    pots: 6,
    strokes: &[
        stroke(1.2, 0.0, 0.0),
        stroke(1.2, 0.0, -0.6),
        stroke(1.2, 0.0, 0.6),
        stroke(1.6, 0.0, 0.0),
        stroke(1.6, 0.0, -0.7),
        stroke(1.6, 0.0, 0.7),
        stroke(1.6, 0.6, 0.0),
        stroke(1.6, -0.6, 0.0),
        stroke(2.2, 0.0, 0.0),
        stroke(2.2, 0.0, -0.8),
        stroke(2.2, 0.0, 0.8),
        stroke(3.0, 0.0, 0.0),
    ],
    caution: 0.6,
    cover: (4, &[-0.9, -0.5, 0.0, 0.5, 0.9], &[0.6, 1.1, 1.8, 2.8]),
    escape: (360, 3),
    rehearsal: (8, 8),
    foresight: 1.0,
    stances: 6,
};

impl Level {
    /// Todos, do mais fraco ao mais forte.
    pub const ALL: [Self; 3] = [Self::Easy, Self::Medium, Self::Hard];

    /// Código do nível, para gravar ou transmitir.
    pub const fn id(self) -> &'static str {
        match self {
            Self::Easy => "facil",
            Self::Medium => "medio",
            Self::Hard => "dificil",
        }
    }

    pub(crate) const fn skill(self) -> &'static Skill {
        match self {
            Self::Easy => &EASY,
            Self::Medium => &MEDIUM,
            Self::Hard => &HARD,
        }
    }
}

/// Sorteio em torno de zero, com desvio padrão 1. A soma de doze sorteios nunca passa de 6.
fn sway(draw: &mut Draw) -> f64 {
    const PARTS: usize = 1 << 30;
    (0..12).map(|_| draw.below(PARTS) as f64 / PARTS as f64).sum::<f64>() - 6.0
}

impl Skill {
    /// A tacada como a mão a executa.
    pub fn execute(&self, shot: Shot, draw: &mut Draw) -> Shot {
        let angle = shot.direction.radians() + self.aim * sway(draw);
        let power = shot.strength() * (1.0 + self.power * sway(draw));
        let Spin { x, y } = shot.spin;
        Shot::from_parts(angle, power.max(0.02), f64::from(x) / 1000.0, f64::from(y) / 1000.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mao_firme_erra_menos() {
        let shot = Shot::from_parts(1.0, 0.5, 0.2, -0.3);
        let spread = |level: Level| {
            let mut draw = Draw::new(9);
            let miss = |_| {
                let error = level.skill().execute(shot, &mut draw).direction.radians() - 1.0;
                error * error
            };
            ((0..2000).map(miss).sum::<f64>() / 2000.0).sqrt()
        };
        let [easy, medium, hard] = Level::ALL.map(spread);
        assert!(easy > medium && medium > hard, "{easy} {medium} {hard}");
        assert!((medium / Level::Medium.skill().aim - 1.0).abs() < 0.05, "o desvio é o da tabela: {medium}");
    }

    #[test]
    fn efeito_e_forca_continuam_validos() {
        let mut draw = Draw::new(1);
        for _ in 0..500 {
            let shot = Level::Easy.skill().execute(Shot::from_parts(0.0, 1.0, 0.5, 0.5), &mut draw);
            assert!(shot.power <= Shot::FULL_POWER && shot.power > 0);
            assert_eq!((shot.spin.x, shot.spin.y), (500, 500));
        }
    }
}
