//! Sinuca brasileira, com sete bolas de cor e a branca.
//!
//! Base: resumos das regras da CBBS (consolidação de 2012). A conferência com o texto oficial é a decisão D11 do
//! plano geral.

use mb_physics::{Events, Setup, Shot};

use crate::{Desk, Detail, Draw, Foul, Outcome, Player, Replay, Rules, Wanted, Zone, colours::Colours, other, rack};

const RED: u8 = 1;
const BLUE: u8 = 5;
const BLACK: u8 = 7;
const BALLS: [u8; 7] = [1, 2, 3, 4, 5, 6, 7];
/// Falta e castigo custam o mesmo.
const PENALTY: u32 = 7;

/// O que quem está na tacada pode jogar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// Bola da vez, livre de castigo, ou uma numerada, com castigo de 7 se não cair.
    Start,
    /// Só a bola da vez, depois de encaçapar uma numerada com castigo.
    Must,
    /// Depois da bola da vez, uma numerada sem castigo.
    Free,
}

/// O que uma bola vale agora.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stake {
    /// Pontos se cair.
    pub points: u32,
    /// Castigo se não cair.
    pub risk: u32,
}

#[derive(Clone, Copy, Debug)]
struct Played {
    on: u8,
    phase: Phase,
    opening: bool,
    target: u8,
    free: bool,
    risk: u32,
}

/// Disputa de sinuca brasileira.
#[derive(Clone, Debug)]
pub struct Brazilian {
    /// Mesa.
    pub desk: Desk,
    /// Partidas para vencer a disputa.
    pub race: u32,
    /// Partidas vencidas.
    pub frames: [u32; 2],
    /// Quem abre esta partida.
    pub breaker: Player,
    /// Quem está na vez.
    pub turn: Player,
    /// Pontos.
    pub scores: [u32; 2],
    /// Maior tacada de cada um.
    pub best: [u32; 2],
    /// Pontos seguidos de quem está na vez.
    pub run: u32,
    /// Bola da vez.
    pub on: u8,
    /// Fase da jogada.
    pub phase: Phase,
    /// É a saída?
    pub opening: bool,
    /// Bola nomeada por botão; `None` deixa a mira escolher.
    pub nominated: Option<u8>,
    /// Há bola livre?
    pub free_ball: bool,
    /// A preta voltou à marca para desempatar?
    pub respotted: bool,
    /// Vencedor da partida.
    pub winner: Option<Player>,
    colours: Colours,
    played: Option<Played>,
    draw: Draw,
}

impl Brazilian {
    /// Disputa nova.
    pub fn new(table: Setup, draw: Draw, race: u32) -> Self {
        Self::rack(table, draw, race, [0, 0], 0)
    }

    fn rack(table: Setup, draw: Draw, race: u32, frames: [u32; 2], breaker: Player) -> Self {
        let spots = table.marks.map(|marks| marks.spots);
        let spots = spots.map_or(Vec::new(), |s| {
            BALLS.into_iter().zip([s.red, s.yellow, s.green, s.brown, s.blue, s.pink, s.black]).collect()
        });
        let colours = Colours::new(&table, spots);
        let balls = rack::brazilian(colours.start, &colours.spots);
        Self {
            desk: Desk::new(table, balls, Zone::InsideD),
            race,
            frames,
            breaker,
            turn: breaker,
            scores: [0, 0],
            best: [0, 0],
            run: 0,
            on: RED,
            phase: Phase::Start,
            opening: true,
            nominated: None,
            free_ball: false,
            respotted: false,
            winner: None,
            colours,
            played: None,
            draw,
        }
    }

    /// Disputa nova na mesma mesa.
    pub fn restart(&mut self) {
        *self = Self::new(self.desk.table().clone(), self.draw.clone(), self.race);
    }

    /// Próxima partida, com a saída alternada. Com a disputa encerrada, começa outra.
    pub fn next_frame(&mut self) {
        if self.is_match_over() {
            return self.restart();
        }
        let breaker = other(self.breaker);
        *self = Self::rack(self.desk.table().clone(), self.draw.clone(), self.race, self.frames, breaker);
    }

    /// A disputa acabou?
    pub fn is_match_over(&self) -> bool {
        self.frames.iter().any(|&wins| wins >= self.race)
    }

    /// Quem está na vez desiste.
    pub fn concede(&mut self) -> bool {
        let allowed = !self.is_over() && !self.desk.is_shooting();
        if allowed {
            self.end(other(self.turn));
        }
        allowed
    }

    /* ---------- Nomeação ---------- */

    /// Esta bola pode ser a visada agora?
    pub fn can_nominate(&self, id: u8) -> bool {
        let playable = BALLS.contains(&id) && !self.desk.ball(id).is_pocketed();
        if !playable || self.is_over() || self.desk.is_shooting() {
            return false;
        }
        let only_on = self.opening || self.respotted || (self.phase == Phase::Must && !self.free_ball);
        id == self.on || !only_on
    }

    /// Nomeia a bola da tacada; `None` volta à nomeação pela mira.
    pub fn nominate(&mut self, id: Option<u8>) -> bool {
        let allowed = id.is_none_or(|id| self.can_nominate(id));
        if allowed {
            self.nominated = id;
        }
        allowed
    }

    /// Pontos e castigo desta bola agora.
    pub fn stake(&self, id: u8) -> Stake {
        if self.free_ball && id != self.on {
            return Stake { points: u32::from(self.on), risk: 0 };
        }
        let risky = id != self.on && self.phase == Phase::Start;
        Stake { points: u32::from(id), risk: if risky { PENALTY } else { 0 } }
    }

    /// Máximo que ainda dá para fazer: cada bola, mais uma preta com castigo antes dela e uma livre depois.
    pub fn points_left(&self) -> u32 {
        let live = self.desk.live(&BALLS);
        let others = (live.len() as u32).saturating_sub(1);
        let base = live.iter().map(|&id| u32::from(id)).sum::<u32>() + 2 * PENALTY * others;
        match self.phase {
            Phase::Free => base + PENALTY,
            Phase::Must if live.len() > 1 => base - PENALTY,
            _ => base,
        }
    }

    /* ---------- Depois da tacada ---------- */

    fn find_fouls(&self, events: &Events, target: u8, potted: &[u8]) -> Vec<Foul> {
        let mut fouls = Vec::new();
        if events.pocketed.contains(&0) {
            fouls.push(Foul::Scratch);
        }
        match events.first_hit {
            None => fouls.push(Foul::NoContact),
            Some(first) if first != target => fouls.push(Foul::WrongFirst(Wanted::Ball(target))),
            Some(_) => {}
        }
        let wrong: Vec<u8> = potted.iter().copied().filter(|&id| id != target).collect();
        if !wrong.is_empty() {
            fouls.push(Foul::WrongPotted(wrong));
        }
        fouls
    }

    /// Tudo o que cai em falta volta, inclusive a bola da vez.
    fn punish(&mut self, outcome: &mut Outcome, played: Played) {
        let rival = other(outcome.player);
        self.scores[rival] += PENALTY;
        outcome.penalty = PENALTY;
        if self.respotted {
            return self.end(rival);
        }
        self.colours.respot(&mut self.desk, &outcome.potted);
        if outcome.scratch {
            self.colours.return_cue(&mut self.desk);
            self.desk.hand = Some(Zone::InsideD);
        }
        (self.turn, self.run, self.phase, self.on) = (rival, 0, Phase::Start, played.on);
        self.free_ball = self.colours.is_snookered(&self.desk, &[self.on], None);
        outcome.free_ball = self.free_ball;
    }

    /// Nada caiu: passa a vez. Só vale a sinuca que nasce de jogada limpa na bola da vez; em outra, há bola livre.
    fn pass(&mut self, outcome: &mut Outcome, played: Played) {
        (self.turn, self.run, self.phase) = (other(outcome.player), 0, Phase::Start);
        let doubtful = played.target != played.on && !played.free;
        self.free_ball = doubtful && self.colours.is_snookered(&self.desk, &[self.on], None);
        outcome.free_ball = self.free_ball;
        if played.risk > 0 {
            self.scores[self.turn] += PENALTY;
            outcome.penalty = PENALTY;
        }
    }

    /// Caiu a bola visada. Só a bola da vez sai de vez; depois da rosa, a primeira preta ainda é a livre e volta.
    fn score(&mut self, outcome: &mut Outcome, played: Played) -> bool {
        let player = outcome.player;
        let value = u32::from(if played.free { played.on } else { played.target });
        let leaves = played.target == played.on && !(played.phase == Phase::Free && played.on == BLACK);
        self.scores[player] += value;
        self.run += value;
        self.best[player] = self.best[player].max(self.run);
        outcome.points = value;
        outcome.turn_kept = true;
        if leaves && played.on == BLACK {
            return self.end_on_black();
        }
        if !leaves {
            self.colours.respot(&mut self.desk, &[played.target]);
        }
        self.on = self.desk.lowest().unwrap_or(BLACK);
        self.phase = if leaves || played.free {
            Phase::Free
        } else if played.phase == Phase::Free && self.on != BLACK {
            Phase::Start
        } else {
            Phase::Must
        };
        false
    }

    /// Última preta: a partida acaba ou, no empate, a preta volta à marca. Devolve `true` no empate.
    fn end_on_black(&mut self) -> bool {
        let [a, b] = self.scores;
        if a != b {
            self.end(usize::from(b > a));
            return false;
        }
        self.colours.respot(&mut self.desk, &[BLACK]);
        self.colours.return_cue(&mut self.desk);
        self.desk.hand = Some(Zone::InsideD);
        (self.respotted, self.on, self.phase, self.run) = (true, BLACK, Phase::Must, 0);
        self.turn = usize::from(!self.draw.coin());
        true
    }

    /// A partir da azul, a partida acaba quando a diferença alcança o que resta na mesa.
    fn settle_lead(&mut self) -> Option<u32> {
        let lead = self.scores[0].abs_diff(self.scores[1]);
        if self.is_over() || self.respotted || self.on < BLUE || lead < self.points_left() {
            return None;
        }
        self.end(usize::from(self.scores[1] > self.scores[0]));
        Some(lead)
    }

    fn end(&mut self, winner: Player) {
        self.frames[winner] += 1;
        self.winner = Some(winner);
        self.desk.hand = None;
        self.free_ball = false;
    }

    fn replays_opening(&self, played: Played, potted: &[u8]) -> Option<Replay> {
        if !played.opening {
            None
        } else if !potted.is_empty() {
            Some(Replay::RedFell)
        } else {
            self.colours.is_snookered(&self.desk, &[RED], None).then_some(Replay::Snookered)
        }
    }
}

impl Rules for Brazilian {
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
        if let Some(id) = self.nominated {
            return Some(vec![id]);
        }
        let open = BALLS.into_iter().filter(|&id| self.can_nominate(id)).count();
        (open <= 1).then(|| vec![self.on])
    }

    /// Bola visada: a nomeada ou a que a mira alcança; sem nenhuma das duas, a da vez.
    fn nomination_for(&self, shot: Shot) -> Option<u8> {
        let aimed = || self.aim(shot, 1).contact.map(|c| c.target).filter(|&id| self.can_nominate(id));
        self.nominated.or_else(aimed).or(Some(self.on))
    }

    fn prepare(&mut self, shot: Shot) {
        let target = self.nomination_for(shot).unwrap_or(self.on);
        self.played = Some(Played {
            on: self.on,
            phase: self.phase,
            opening: self.opening,
            target,
            free: self.free_ball && target != self.on,
            risk: self.stake(target).risk,
        });
    }

    fn resolve(&mut self, events: &Events) -> Outcome {
        let player = self.turn;
        let potted: Vec<u8> = events.pocketed.iter().copied().filter(|&id| id != 0).collect();
        let scratch = events.pocketed.contains(&0);
        let played = self.played.take().unwrap_or(Played {
            on: self.on,
            phase: self.phase,
            opening: self.opening,
            target: self.on,
            free: false,
            risk: 0,
        });
        let fouls = self.find_fouls(events, played.target, &potted);
        (self.nominated, self.free_ball, self.opening) = (None, false, false);

        let replay = if fouls.is_empty() { self.replays_opening(played, &potted) } else { None };
        let detail = |castigo, lead, respotted| Detail::Brazilian {
            target: played.target,
            castigo,
            replay,
            lead,
            respotted,
            phase: played.phase,
        };
        let mut outcome = Outcome::new(player, potted, scratch, detail(false, None, false));
        if replay.is_some() {
            *self = Self::rack(self.desk.table().clone(), self.draw.clone(), self.race, self.frames, self.breaker);
            return outcome;
        }
        let mut respotted = false;
        let mut castigo = false;
        outcome.fouls = fouls;
        if outcome.is_foul() {
            self.punish(&mut outcome, played);
        } else if outcome.potted.is_empty() {
            castigo = played.risk > 0;
            self.pass(&mut outcome, played);
        } else {
            respotted = self.score(&mut outcome, played);
        }
        outcome.detail = detail(castigo, self.settle_lead(), respotted);
        outcome.winner = self.winner;
        outcome
    }
}
