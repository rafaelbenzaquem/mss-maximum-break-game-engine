//! Bola 8, em versão simplificada: sem cantar caçapa nem exigir tabela.

use mb_physics::{Events, Point, Setup};

use crate::{Desk, Detail, Draw, Foul, Outcome, Player, Rules, Wanted, Zone, other, rack};

const EIGHT: u8 = 8;

/// Grupo de bolas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    /// Lisas, de 1 a 7.
    Solids,
    /// Listradas, de 9 a 15.
    Stripes,
}

impl Group {
    /// Bolas do grupo.
    pub const fn ids(self) -> &'static [u8] {
        match self {
            Self::Solids => &[1, 2, 3, 4, 5, 6, 7],
            Self::Stripes => &[9, 10, 11, 12, 13, 14, 15],
        }
    }

    /// Grupo de uma bola; a 8 não tem.
    pub fn of(id: u8) -> Option<Self> {
        [Self::Solids, Self::Stripes].into_iter().find(|group| group.ids().contains(&id))
    }

    const fn opposite(self) -> Self {
        match self {
            Self::Solids => Self::Stripes,
            Self::Stripes => Self::Solids,
        }
    }
}

/// Partida de Bola 8.
#[derive(Clone, Debug)]
pub struct EightBall {
    /// Mesa.
    pub desk: Desk,
    /// Quem está na vez.
    pub turn: Player,
    /// Grupo de cada jogador; `None` com a mesa aberta.
    pub groups: [Option<Group>; 2],
    /// A saída já foi dada?
    pub broken: bool,
    /// Vencedor.
    pub winner: Option<Player>,
    draw: Draw,
}

impl EightBall {
    /// Partida nova.
    pub fn new(table: Setup, mut draw: Draw) -> Self {
        let balls = rack::eight(&table, &mut draw);
        let mut desk = Desk::new(table, balls, Zone::BehindLine);
        desk.set_break_shot(true);
        Self { desk, turn: 0, groups: [None, None], broken: false, winner: None, draw }
    }

    /// Outra partida na mesma mesa.
    pub fn restart(&mut self) {
        *self = Self::new(self.desk.table().clone(), self.draw.clone());
    }

    /// Bolas do grupo que ainda estão na mesa.
    pub fn remaining(&self, group: Group) -> Vec<u8> {
        self.desk.live(group.ids())
    }

    /// O grupo do jogador já tinha acabado antes desta tacada?
    fn had_cleared(&self, group: Option<Group>, potted: &[u8]) -> bool {
        group.is_some_and(|g| g.ids().iter().all(|id| self.desk.ball(*id).is_pocketed() && !potted.contains(id)))
    }

    fn contact_foul(&self, first: Option<u8>, was_break: bool, cleared: bool) -> Option<Foul> {
        let Some(first) = first else { return Some(Foul::NoContact) };
        if was_break {
            return None;
        }
        match self.groups[self.turn] {
            None => (first == EIGHT).then_some(Foul::EightFirst),
            Some(_) if cleared => (first != EIGHT).then_some(Foul::WrongFirst(Wanted::Ball(EIGHT))),
            Some(group) => (Group::of(first) != Some(group)).then_some(Foul::WrongFirst(Wanted::Group(group))),
        }
    }

    /// A primeira bola encaçapada numa jogada limpa, depois da saída, define os grupos.
    fn assign(&mut self, potted: &[u8]) -> Option<Group> {
        let first = potted.iter().find_map(|&id| Group::of(id))?;
        self.groups[self.turn] = Some(first);
        self.groups[other(self.turn)] = Some(first.opposite());
        Some(first)
    }
}

impl Rules for EightBall {
    fn desk(&self) -> &Desk {
        &self.desk
    }

    fn desk_mut(&mut self) -> &mut Desk {
        &mut self.desk
    }

    fn is_over(&self) -> bool {
        self.winner.is_some()
    }

    fn targets(&self) -> Option<Vec<u8>> {
        if !self.broken {
            return None;
        }
        let Some(group) = self.groups[self.turn] else {
            return Some((1..=15).filter(|&id| id != EIGHT).collect());
        };
        let left = self.remaining(group);
        Some(if left.is_empty() { vec![EIGHT] } else { left })
    }

    fn resolve(&mut self, events: &Events) -> Outcome {
        let player = self.turn;
        let mut potted: Vec<u8> = events.pocketed.iter().copied().filter(|&id| id != 0).collect();
        let scratch = events.pocketed.contains(&0);
        let was_break = !self.broken;
        let cleared = self.had_cleared(self.groups[player], &potted);
        self.desk.set_break_shot(false);
        self.broken = true;

        let mut fouls = Vec::new();
        if scratch {
            fouls.push(Foul::Scratch);
            self.desk.return_cue();
        }
        fouls.extend(self.contact_foul(events.first_hit, was_break, cleared));

        if was_break && potted.contains(&EIGHT) {
            let foot = Point { x: self.desk.table().foot_x, y: self.desk.table().middle() };
            self.desk.spot_on_line(EIGHT, foot);
            potted.retain(|&id| id != EIGHT);
        }
        let clean = fouls.is_empty();
        let mut assigned = None;
        if potted.contains(&EIGHT) {
            self.winner = Some(if cleared && clean { player } else { other(player) });
        } else if clean && !was_break && self.groups[player].is_none() {
            assigned = self.assign(&potted);
        }

        let mine = self.groups[player];
        let kept = clean && potted.iter().any(|&id| mine.is_none() || Group::of(id) == mine);
        let mut outcome = Outcome::new(player, potted, scratch, Detail::Eight { was_break, assigned });
        outcome.fouls = fouls;
        outcome.winner = self.winner;
        if self.winner.is_none() {
            outcome.turn_kept = kept;
            if !kept {
                self.turn = other(player);
            }
            self.desk.hand = (!clean).then_some(Zone::Anywhere);
        }
        outcome
    }
}
