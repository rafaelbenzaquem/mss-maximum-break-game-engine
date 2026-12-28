//! Tabelas, bicos e caçapas de uma mesa, montados a partir das medidas do perfil.
//!
//! A ordem dos elementos faz parte do resultado: os choques com a borda são resolvidos na ordem das listas.

use core::f64::consts::FRAC_1_SQRT_2 as D;

use crate::profile::{Pockets, RoundPocket, StraightPocket, TableProfile};

const MM: f64 = 0.001;

/// Um ponto da mesa, em metros.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point {
    /// Ao longo do comprimento.
    pub x: f64,
    /// Ao longo da largura.
    pub y: f64,
}

/// Um trecho reto de borracha, em metros.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Segment {
    /// Início.
    pub x1: f64,
    /// Início.
    pub y1: f64,
    /// Fim.
    pub x2: f64,
    /// Fim.
    pub y2: f64,
    /// Faz parte da boca de uma caçapa?
    pub jaw: bool,
}

/// Um círculo, em metros: bico arredondado ou buraco de caçapa.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Circle {
    /// Centro.
    pub x: f64,
    /// Centro.
    pub y: f64,
    /// Raio.
    pub r: f64,
}

pub(crate) struct Edges {
    pub segments: Vec<Segment>,
    pub posts: Vec<Circle>,
    pub pockets: Vec<Circle>,
}

type Line = [f64; 4];
type Disc = [f64; 3];

/// Caçapas do canto superior esquerdo e do meio superior, em milímetros. As outras são espelhos.
struct Shapes {
    corner_at: f64,
    middle_at: f64,
    corner: Disc,
    middle: Disc,
    corner_jaws: Vec<Line>,
    middle_jaws: Vec<Line>,
    corner_posts: Vec<Disc>,
    middle_posts: Vec<Disc>,
}

/// Buraco com a borda no ponto por onde a bola cai e o centro mais para fora.
fn pocket_at(edge: (f64, f64), out: (f64, f64), r: f64) -> Disc {
    [edge.0 + out.0 * r, edge.1 + out.1 * r, r]
}

fn straight(corner: &StraightPocket, middle: &StraightPocket, middle_x: f64) -> Shapes {
    let (long, deep) = (64.0, 62.0);
    let c = corner.mouth * D;
    let m = middle.mouth / 2.0;
    let (ux, uy) = corner.cut;
    let (vx, vy) = middle.cut;
    let edge = c / 2.0 - corner.shelf * D;
    Shapes {
        corner_at: c,
        middle_at: m,
        corner: pocket_at((edge, edge), (-D, -D), corner.hole),
        middle: pocket_at((middle_x, -middle.shelf), (0.0, -1.0), middle.hole),
        corner_jaws: vec![[c, 0.0, c + ux * long, uy * long], [0.0, c, uy * long, c + ux * long]],
        middle_jaws: vec![
            [middle_x + m, 0.0, middle_x + m + vx * deep, vy * deep],
            [middle_x - m, 0.0, middle_x - m - vx * deep, vy * deep],
        ],
        corner_posts: vec![],
        middle_posts: vec![],
    }
}

fn round(corner: &RoundPocket, middle: &RoundPocket, middle_x: f64) -> Shapes {
    let c = (corner.gap + 2.0 * corner.jaw) * D - corner.jaw;
    let m = middle.gap / 2.0 + middle.jaw;
    let edge = (c - corner.jaw) / 2.0;
    Shapes {
        corner_at: c,
        middle_at: m,
        corner: pocket_at((edge, edge), (-D, -D), corner.hole),
        middle: pocket_at((middle_x, -middle.shelf), (0.0, -1.0), middle.hole),
        corner_jaws: vec![],
        middle_jaws: vec![],
        corner_posts: vec![[c, -corner.jaw, corner.jaw], [-corner.jaw, c, corner.jaw]],
        middle_posts: vec![[middle_x + m, -middle.jaw, middle.jaw], [middle_x - m, -middle.jaw, middle.jaw]],
    }
}

pub(crate) fn build(table: &TableProfile) -> Edges {
    let (l, h) = (table.length, table.width);
    let shapes = match &table.pockets {
        Pockets::Straight { corner, middle } => straight(corner, middle, l / 2.0),
        Pockets::Round { corner, middle } => round(corner, middle, l / 2.0),
    };
    let (c, m) = (shapes.corner_at, shapes.middle_at);
    let fx = |x: f64, keep: bool| if keep { x } else { l - x };
    let fy = |y: f64, keep: bool| if keep { y } else { h - y };
    let segment = |[x1, y1, x2, y2]: Line, jaw| Segment { x1: x1 * MM, y1: y1 * MM, x2: x2 * MM, y2: y2 * MM, jaw };
    let disc = |[x, y, r]: Disc, kx, ky| Circle { x: fx(x, kx) * MM, y: fy(y, ky) * MM, r: r * MM };

    let half = l / 2.0;
    let mut segments: Vec<Segment> = [
        [c, 0.0, half - m, 0.0],
        [half + m, 0.0, l - c, 0.0],
        [c, h, half - m, h],
        [half + m, h, l - c, h],
        [0.0, c, 0.0, h - c],
        [l, c, l, h - c],
    ]
    .map(|line| segment(line, false))
    .to_vec();
    let mut posts = Vec::new();
    for (kx, ky) in [(true, true), (false, true), (true, false), (false, false)] {
        for &[x1, y1, x2, y2] in &shapes.corner_jaws {
            segments.push(segment([fx(x1, kx), fy(y1, ky), fx(x2, kx), fy(y2, ky)], true));
        }
        posts.extend(shapes.corner_posts.iter().map(|&post| disc(post, kx, ky)));
    }
    for ky in [true, false] {
        for &[x1, y1, x2, y2] in &shapes.middle_jaws {
            segments.push(segment([x1, fy(y1, ky), x2, fy(y2, ky)], true));
        }
        posts.extend(shapes.middle_posts.iter().map(|&post| disc(post, true, ky)));
    }
    let pockets = vec![
        disc(shapes.corner, true, true),
        disc(shapes.middle, true, true),
        disc(shapes.corner, false, true),
        disc(shapes.corner, true, false),
        disc(shapes.middle, true, false),
        disc(shapes.corner, false, false),
    ];
    Edges { segments, posts, pockets }
}
