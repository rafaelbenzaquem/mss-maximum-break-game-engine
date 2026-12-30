//! Bola 9, pelas regras da WPA de 15/09/2025. Ficam de fora as faltas de corpo e de taco, que a mesa 2D não tem.

use mb_physics::{Events, Point, Setup};

use crate::{Choice, Desk, Detail, Draw, Foul, Outcome, Player, Rules, Wanted, Zone, other, rack};

const NINE: u8 = 9;
const MIN_RAILS: usize = 4;
const MIN_ADVANCED: usize = 3;
const MAX_FOULS: u8 = 3;

/// Motivo da escolha aberta.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChoiceKind {
    /// O adversário usou o push out.
    Push,
    /// A saída foi irregular.
    Break,
}

/// Escolha de quem joga.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BreakChoice {
    /// Quem escolhe.
    pub player: Player,
    /// Por quê.
    pub kind: ChoiceKind,
}

/// Disputa de Bola 9.
#[derive(Clone, Debug)]
pub struct NineBall {
    /// Mesa.
    pub desk: Desk,
    /// Partidas para vencer a disputa.
    pub race: u32,
    /// Partidas vencidas.
    pub score: [u32; 2],
    /// Quem abre esta partida.
    pub breaker: Player,
    /// Quem está na vez.
    pub turn: Player,
    /// A saída já foi dada?
    pub broken: bool,
    /// Vencedor da partida.
    pub winner: Option<Player>,
    /// Faltas seguidas.
    pub fouls: [u8; 2],
    /// O push out está disponível?
    pub can_push: bool,
    /// O push out foi anunciado?
    pub pushing: bool,
    /// Escolha aberta.
    pub choice: Option<BreakChoice>,
    draw: Draw,
}

impl NineBall {
    /// Disputa nova.
    pub fn new(table: Setup, draw: Draw, race: u32) -> Self {
        Self::rack(table, draw, race, [0, 0], 0)
    }

    fn rack(table: Setup, mut draw: Draw, race: u32, score: [u32; 2], breaker: Player) -> Self {
        let balls = rack::nine(&table, &mut draw);
        let mut desk = Desk::new(table, balls, Zone::StrictlyBehindLine);
        desk.set_break_shot(true);
        Self {
            desk,
            race,
            score,
            breaker,
            turn: breaker,
            broken: false,
            winner: None,
            fouls: [0, 0],
            can_push: false,
            pushing: false,
            choice: None,
            draw,
        }
    }

    /// Disputa nova na mesma mesa.
    pub fn restart(&mut self) {
        *self = Self::new(self.desk.table().clone(), self.draw.clone(), self.race);
    }

    /// Próxima partida: a saída alterna. Com a disputa encerrada, começa outra.
    pub fn next_rack(&mut self) {
        if self.is_match_over() {
            return self.restart();
        }
        let breaker = other(self.breaker);
        *self = Self::rack(self.desk.table().clone(), self.draw.clone(), self.race, self.score, breaker);
    }

    /// A disputa acabou?
    pub fn is_match_over(&self) -> bool {
        self.score.iter().any(|&wins| wins >= self.race)
    }

    /// Falta mais uma para quem está na vez perder a partida?
    pub fn is_on_last_foul(&self) -> bool {
        self.fouls[self.turn] == MAX_FOULS - 1
    }

    /// Anuncia ou desfaz o push out; só vale na tacada seguinte à saída.
    pub fn set_push_out(&mut self, on: bool) -> bool {
        let allowed = self.can_push && self.choice.is_none() && !self.desk.is_shooting();
        if allowed {
            self.pushing = on;
        }
        allowed
    }

    /// Resolve a escolha aberta.
    pub fn choose(&mut self, choice: Choice) -> bool {
        let Some(open) = self.choice.filter(|_| self.choices().contains(&choice)) else { return false };
        self.choice = None;
        self.turn = if choice == Choice::Play { open.player } else { other(open.player) };
        self.can_push = open.kind == ChoiceKind::Break && choice == Choice::Pass;
        true
    }

    fn contact_foul(&self, events: &Events, target: u8, was_break: bool, potted: &[u8]) -> Option<Foul> {
        let first = events.first_hit;
        if first.is_none() {
            return Some(Foul::NoContact);
        }
        if first != Some(target) {
            return Some(Foul::WrongFirst(Wanted::Ball(target)));
        }
        if !potted.is_empty() {
            return None;
        }
        if was_break {
            let railed = events.railed.iter().filter(|&&id| id != 0).count();
            return (railed < MIN_RAILS).then_some(Foul::WeakBreak(MIN_RAILS as u8));
        }
        (!events.rail_after_contact).then_some(Foul::NoRail)
    }

    fn win(&mut self, player: Player) {
        self.score[player] += 1;
        self.winner = Some(player);
        self.desk.hand = None;
    }

    /// Conta a falta de quem jogou; a terceira seguida perde a partida.
    fn punish(&mut self, player: Player) {
        self.fouls[player] += 1;
        if self.fouls[player] >= MAX_FOULS {
            return self.win(other(player));
        }
        self.turn = other(player);
        self.desk.hand = Some(Zone::Anywhere);
    }
}

/// Menor bola que estava na mesa antes da tacada.
fn target_before(desk: &Desk, potted: &[u8]) -> u8 {
    desk.lowest().into_iter().chain(potted.iter().copied()).min().unwrap_or(NINE)
}

/// Bolas que caíram ou voltaram para trás da linha de saída.
fn advanced(events: &Events, potted: &[u8]) -> usize {
    let crossed = events.crossed.iter().filter(|id| **id != 0 && !potted.contains(id)).count();
    potted.len() + crossed
}

impl Rules for NineBall {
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
        if self.pushing { None } else { self.desk.lowest().map(|id| vec![id]) }
    }

    fn choices(&self) -> Vec<Choice> {
        if self.choice.is_some() { vec![Choice::Play, Choice::Pass] } else { Vec::new() }
    }

    fn resolve(&mut self, events: &Events) -> Outcome {
        let player = self.turn;
        let potted: Vec<u8> = events.pocketed.iter().copied().filter(|&id| id != 0).collect();
        let scratch = events.pocketed.contains(&0);
        let (was_break, push) = (!self.broken, self.pushing);
        let target = target_before(&self.desk, &potted);
        self.desk.set_break_shot(false);
        (self.broken, self.can_push, self.pushing) = (true, false, false);

        let mut fouls: Vec<Foul> = scratch.then_some(Foul::Scratch).into_iter().collect();
        if !push {
            fouls.extend(self.contact_foul(events, target, was_break, &potted));
        }
        let clean = fouls.is_empty();
        let bad_break = was_break && clean && advanced(events, &potted) < MIN_ADVANCED;
        let nine = potted.contains(&NINE);
        let wins = nine && clean && !push && !bad_break;
        if nine && !wins {
            let foot = Point { x: self.desk.table().foot_x, y: self.desk.table().middle() };
            self.desk.spot_on_line(NINE, foot);
        }
        if scratch {
            self.desk.return_cue();
        }

        let kept = !potted.is_empty();
        let mut outcome = Outcome::new(player, potted, scratch, Detail::Nine { was_break, push, bad_break });
        outcome.fouls = fouls;
        if wins {
            self.win(player);
        } else if !clean {
            self.punish(player);
        } else {
            self.fouls[player] = 0;
            if push || bad_break {
                let kind = if push { ChoiceKind::Push } else { ChoiceKind::Break };
                self.choice = Some(BreakChoice { player: other(player), kind });
            } else {
                self.can_push = was_break;
                outcome.turn_kept = kept;
                self.turn = if kept { player } else { other(player) };
            }
        }
        outcome.winner = self.winner;
        outcome
    }
}
