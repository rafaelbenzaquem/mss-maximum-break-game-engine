//! Mesa em jogo, sem regras: tacada, bola na mão e reposição de bolas.

use mb_physics::{Ball, CUE, Events, Point, Setup, Shot, Simulation, clamp, is_free, length};

const MM: f64 = 0.001;

/// Onde a branca pode ser posta com a mão.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Zone {
    /// Em toda a mesa.
    Anywhere,
    /// Atrás da linha de saída, podendo encostar nela (Bola 8).
    BehindLine,
    /// Atrás da linha de saída, sem encostar nela (Bola 9).
    StrictlyBehindLine,
    /// Dentro do "D".
    InsideD,
}

/// Mesa, bolas e branca na mão.
#[derive(Clone, Debug)]
pub struct Desk {
    /// Física.
    pub simulation: Simulation,
    /// Área da branca na mão; `None` com ela na mesa.
    pub hand: Option<Zone>,
    /// Tacadas desde a arrumação.
    pub shots: u32,
    shooting: bool,
}

impl Desk {
    /// Mesa arrumada, com a branca na mão.
    pub fn new(table: Setup, balls: Vec<Ball>, zone: Zone) -> Self {
        Self { simulation: Simulation::new(table, balls), hand: Some(zone), shots: 0, shooting: false }
    }

    /// Mesa.
    pub fn table(&self) -> &Setup {
        &self.simulation.table
    }

    /// Bolas; a primeira é a branca, e a posição na lista é o número.
    pub fn balls(&self) -> &[Ball] {
        &self.simulation.balls
    }

    /// Bola pelo número.
    pub fn ball(&self, id: u8) -> &Ball {
        &self.simulation.balls[usize::from(id)]
    }

    /// Branca.
    pub fn cue(&self) -> &Ball {
        &self.simulation.balls[0]
    }

    /// Há uma tacada em andamento?
    pub fn is_shooting(&self) -> bool {
        self.shooting
    }

    /// Números das bolas da lista que ainda estão na mesa.
    pub fn live(&self, ids: &[u8]) -> Vec<u8> {
        ids.iter().copied().filter(|&id| !self.ball(id).is_pocketed()).collect()
    }

    /// Menor bola na mesa, sem contar a branca.
    pub fn lowest(&self) -> Option<u8> {
        self.balls()[1..].iter().find(|b| !b.is_pocketed()).map(|b| b.id)
    }

    /// Saída com o taco mais rápido, como nas aberturas de Bola 8 e Bola 9.
    pub fn set_break_shot(&mut self, on: bool) {
        self.simulation.strongest = if on { CUE.break_strongest } else { CUE.strongest };
    }

    /* ---------- Tacada ---------- */

    pub(crate) fn strike(&mut self, shot: Shot) {
        self.simulation.strike(shot);
        self.shooting = true;
        self.shots += 1;
    }

    /// Avança a física; devolve o relatório quando tudo para.
    pub(crate) fn advance(&mut self, steps: u32) -> Option<Events> {
        if !self.shooting || self.simulation.advance(steps) {
            return None;
        }
        self.shooting = false;
        Some(self.simulation.events.clone())
    }

    /// Repõe todas as bolas como estavam antes da tacada.
    pub(crate) fn restore(&mut self, balls: Vec<Ball>) {
        self.simulation.balls = balls;
        self.hand = None;
    }

    /* ---------- Branca na mão ---------- */

    /// O ponto está na área permitida?
    fn allows(&self, zone: Zone, x: f64, y: f64) -> bool {
        match (zone, &self.table().marks) {
            (Zone::Anywhere, _) => true,
            (Zone::InsideD, Some(marks)) => {
                let d = marks.baulk;
                x <= d.x + 1e-9 && length(x - d.x, y - d.y) <= d.r + 1e-9
            }
            (Zone::StrictlyBehindLine, _) => x < self.table().head_x,
            _ => x <= self.table().head_x,
        }
    }

    /// Ponto permitido mais próximo do ponteiro.
    pub fn clamp_hand(&self, at: Point) -> Point {
        let (table, r) = (self.table(), self.table().ball_radius);
        let limit = match (self.hand, &table.marks) {
            (Some(Zone::InsideD), Some(marks)) => {
                let d = marks.baulk;
                let (dx, dy) = (at.x.min(d.x) - d.x, at.y - d.y);
                let far = length(dx, dy);
                let k = if far > d.r { d.r / far } else { 1.0 };
                return Point { x: d.x + dx * k, y: d.y + dy * k };
            }
            (Some(Zone::BehindLine), _) => table.head_x,
            (Some(Zone::StrictlyBehindLine), _) => table.head_x - MM,
            _ => table.width - r,
        };
        Point { x: clamp(at.x, r, limit), y: clamp(at.y, r, table.height - r) }
    }

    /// A branca pode ser posta neste ponto?
    pub fn can_place_cue(&self, at: Point) -> bool {
        let (table, r) = (self.table(), self.table().ball_radius);
        let inside = at.x >= r && at.x <= table.width - r && at.y >= r && at.y <= table.height - r;
        !self.shooting
            && inside
            && self.hand.is_some_and(|zone| self.allows(zone, at.x, at.y))
            && is_free(self.balls(), at.x, at.y, 0, r)
    }

    /// Posiciona a branca.
    pub fn place_cue(&mut self, at: Point) -> bool {
        let placed = self.can_place_cue(at);
        if placed {
            self.put(0, at);
            self.hand = None;
        }
        placed
    }

    /* ---------- Reposição ---------- */

    pub(crate) fn put(&mut self, id: u8, at: Point) {
        self.simulation.balls[usize::from(id)].place(at.x, at.y);
    }

    /// Devolve a branca à linha de saída, no ponto livre mais perto do centro.
    pub(crate) fn return_cue(&mut self) {
        let (r, x, middle) = (self.table().ball_radius, self.table().head_x, self.table().middle());
        let mut dy = 0.0;
        while dy < middle - r {
            for y in [middle - dy, middle + dy] {
                if is_free(self.balls(), x, y, 0, r) {
                    return self.put(0, Point { x, y });
                }
            }
            dy += 5.0 * MM;
        }
        self.put(0, Point { x: r, y: middle });
    }

    /// Põe a bola no primeiro ponto livre da linha a partir de `from`: primeiro rumo ao topo, depois para trás.
    pub(crate) fn spot_on_line(&mut self, id: u8, from: Point) {
        let (r, width) = (self.table().ball_radius, self.table().width);
        let free = |x: f64| is_free(self.balls(), x, from.y, id, r);
        let mut spot = None;
        let mut x = from.x;
        while spot.is_none() && x <= width - r {
            spot = free(x).then_some(x);
            x += MM;
        }
        x = from.x;
        while spot.is_none() && x >= r {
            spot = free(x).then_some(x);
            x -= MM;
        }
        if let Some(x) = spot {
            self.put(id, Point { x, y: from.y });
        }
    }
}
