//! Mesa pronta para jogar: medidas, bordas, marcas, feltro e borracha, em metros.

use crate::{Balls, Choice, Circle, Cloth, GRAVITY, Point, Segment, Style, Table, geometry};

const MM: f64 = 0.001;
/// Bico da borracha a 63,5% do diâmetro da bola (regulamento: de 62,5% a 64,5%).
const NOSE_HEIGHT: f64 = 0.635;

/// O que o feltro faz com a bola.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Surface {
    /// Atrito de deslizamento.
    pub slide: f64,
    /// Resistência ao rolamento.
    pub roll: f64,
    /// Perda do efeito lateral, em rad/s por segundo.
    pub spin: f64,
    /// Inclinação dos pelos.
    pub nap: f64,
}

/// Como a borracha devolve a bola.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cushion {
    /// Parte da velocidade normal que volta.
    pub restitution: f64,
    /// Atrito com o pano que forra a borracha.
    pub friction: f64,
    /// Altura do bico, em diâmetros da bola.
    pub nose_height: f64,
}

/// Linha de baulk e "D": centro na linha e raio, em metros.
pub type Baulk = Circle;

/// Marcas das bolas de cor, em metros.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spots {
    /// Amarela.
    pub yellow: Point,
    /// Verde.
    pub green: Point,
    /// Marrom.
    pub brown: Point,
    /// Azul.
    pub blue: Point,
    /// Rosa.
    pub pink: Point,
    /// Preta.
    pub black: Point,
    /// Vermelha da sinuca brasileira, a meio caminho entre a rosa e a tabela.
    pub red: Point,
}

/// Marcas das mesas com "D".
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Marks {
    /// Linha de baulk e "D".
    pub baulk: Baulk,
    /// Marcas das cores.
    pub spots: Spots,
}

/// Mesa pronta para a física, as regras e o desenho.
#[derive(Clone, Debug, PartialEq)]
pub struct Setup {
    /// Estilo de jogo.
    pub style: Style,
    /// Mesa escolhida.
    pub table: Table,
    /// Bolas escolhidas.
    pub balls: Balls,
    /// Feltro escolhido.
    pub cloth: Cloth,
    /// Comprimento da área de jogo (eixo x).
    pub width: f64,
    /// Largura da área de jogo (eixo y).
    pub height: f64,
    /// Raio das bolas.
    pub ball_radius: f64,
    /// Massa de cada bola, em kg.
    pub ball_mass: f64,
    /// Restituição entre bolas.
    pub ball_restitution: f64,
    /// Atrito entre bolas.
    pub ball_friction: f64,
    /// Gravidade, em m/s².
    pub gravity: f64,
    /// Feltro.
    pub surface: Surface,
    /// Borracha.
    pub cushion: Cushion,
    /// Trechos retos de tabela e, no pool, as faces das bocas.
    pub segments: Vec<Segment>,
    /// Bicos arredondados.
    pub posts: Vec<Circle>,
    /// Buracos: canto, meio e canto de cima; depois os de baixo.
    pub pockets: Vec<Circle>,
    /// Linha de saída.
    pub head_x: f64,
    /// Marca de pé.
    pub foot_x: f64,
    /// Marcas do "D" e das cores, quando a mesa as tem.
    pub marks: Option<Marks>,
}

impl Setup {
    /// Monta a mesa de um estilo com o equipamento escolhido.
    pub fn new(style: Style, choice: Choice) -> Self {
        let (table, balls, cloth) = style.resolve(choice);
        let (size, ball, felt) = (table.profile(), balls.profile(), cloth.profile());
        let edges = geometry::build(&size);
        let (width, height) = (size.length * MM, size.width * MM);
        let marks = style.has_baulk().then(|| marks(width, height));
        let (head_x, foot_x) = match &marks {
            Some(marks) => (marks.baulk.x, width * 0.75),
            None => (width / 4.0, width * 3.0 / 4.0),
        };
        Self {
            style,
            table,
            balls,
            cloth,
            width,
            height,
            ball_radius: ball.diameter * MM / 2.0,
            ball_mass: ball.mass,
            ball_restitution: 0.95,
            ball_friction: 0.05,
            gravity: GRAVITY,
            surface: Surface { slide: felt.slide, roll: felt.roll, spin: felt.spin, nap: felt.nap },
            cushion: Cushion {
                // Arredonda para centésimos, para que a soma não carregue resto de ponto flutuante.
                restitution: ((size.rail + felt.rail) * 100.0 + 0.5).floor() / 100.0,
                friction: felt.rail_grip,
                nose_height: NOSE_HEIGHT,
            },
            segments: edges.segments,
            posts: edges.posts,
            pockets: edges.pockets,
            head_x,
            foot_x,
            marks,
        }
    }

    /// Metade da largura: a altura da linha central.
    pub fn middle(&self) -> f64 {
        self.height / 2.0
    }
}

/// No snooker, baulk a 737 mm, "D" de 292 mm e preta a 324 mm da tabela; nas outras mesas, em proporção.
fn marks(width: f64, height: f64) -> Marks {
    let y = height / 2.0;
    let x = width * 737.0 / 3569.0;
    let r = height * 292.0 / 1778.0;
    let at = |x, y| Point { x, y };
    Marks {
        baulk: Circle { x, y, r },
        spots: Spots {
            yellow: at(x, y + r),
            green: at(x, y - r),
            brown: at(x, y),
            blue: at(width / 2.0, y),
            pink: at(width * 0.75, y),
            black: at(width * (1.0 - 324.0 / 3569.0), y),
            red: at(width * 0.75, y * 1.5),
        },
    }
}
