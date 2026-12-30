//! Snooker, pelas regras da WPBSA com as mudanças de agosto de 2024.

use mb_physics::{Ball, Events, Point, Setup, Shot};

use crate::{
    Choice, Desk, Detail, Draw, Foul, Outcome, Player, Rules, Wanted, Zone,
    colours::{Colours, Sight, pushes, touching},
    other, rack,
};

const REDS: [u8; 15] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];
const COLOURS: [u8; 6] = [16, 17, 18, 19, 20, 21];
const BLACK: u8 = 21;
const MIN_PENALTY: u32 = 4;
const MAX_PENALTY: u32 = 7;
const MAX_MISSES: u8 = 3;

/// É uma vermelha?
pub fn is_red(id: u8) -> bool {
    REDS.contains(&id)
}

/// Pontos de uma bola.
pub fn value_of(id: u8) -> u32 {
    if is_red(id) { 1 } else { u32::from(id) - 14 }
}

/// Bola da vez.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum On {
    /// Uma vermelha.
    Red,
    /// Uma cor à escolha.
    Colour,
    /// Esta cor, na sequência final.
    Ball(u8),
}

/// Escolha de quem recebeu uma falta.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FoulChoice {
    /// Quem escolhe.
    pub player: Player,
    /// Pode jogar com bola livre?
    pub free_ball: bool,
    /// Pode repor as bolas?
    pub miss: bool,
}

/// O que é preciso lembrar da tacada para julgá-la.
#[derive(Clone, Debug)]
struct Played {
    on: On,
    nominated: Option<u8>,
    free: Option<u8>,
    free_ball: bool,
    touching: Option<u8>,
    pushed: bool,
    only_black: bool,
    /// Havia caminho reto até alguma parte da bola da vez?
    clear: bool,
    /// E até o centro dela?
    full: bool,
    needs_points: bool,
    balls: Vec<Ball>,
}

/// Julgamento de uma tacada, antes de mexer no placar.
struct Call {
    fouls: Vec<Foul>,
    /// Errou a bola da vez?
    missed: bool,
    /// Valor da bola da vez.
    base: u32,
    /// Cor que valeu.
    declared: Option<u8>,
    penalty: u32,
}

/// Disputa de snooker.
#[derive(Clone, Debug)]
pub struct Snooker {
    /// Mesa.
    pub desk: Desk,
    /// Frames para vencer a disputa.
    pub race: u32,
    /// Frames vencidos.
    pub frames: [u32; 2],
    /// Quem abre este frame.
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
    pub on: On,
    /// Bola nomeada por botão; `None` deixa a mira escolher.
    pub nominated: Option<u8>,
    /// Há bola livre?
    pub free_ball: bool,
    /// Escolha aberta depois de uma falta.
    pub choice: Option<FoulChoice>,
    /// Misses seguidos com a bola inteira à vista.
    pub misses: u8,
    /// A preta voltou à marca para desempatar?
    pub respotted: bool,
    /// Vencedor do frame.
    pub winner: Option<Player>,
    colours: Colours,
    played: Option<Played>,
    draw: Draw,
}

impl Snooker {
    /// Disputa nova.
    pub fn new(table: Setup, draw: Draw, race: u32) -> Self {
        Self::rack(table, draw, race, [0, 0], 0)
    }

    fn rack(table: Setup, draw: Draw, race: u32, frames: [u32; 2], breaker: Player) -> Self {
        let spots = table.marks.map(|marks| marks.spots);
        let spots = spots.map_or(Vec::new(), |s| {
            COLOURS.into_iter().zip([s.yellow, s.green, s.brown, s.blue, s.pink, s.black]).collect()
        });
        let colours = Colours::new(&table, spots);
        let balls = rack::snooker(&table, colours.start, &colours.spots);
        Self {
            desk: Desk::new(table, balls, Zone::InsideD),
            race,
            frames,
            breaker,
            turn: breaker,
            scores: [0, 0],
            best: [0, 0],
            run: 0,
            on: On::Red,
            nominated: None,
            free_ball: false,
            choice: None,
            misses: 0,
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

    /// Próximo frame, com a saída alternada. Com a disputa encerrada, começa outra.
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

    /// Quem está na vez, ou escolhendo, desiste.
    pub fn concede(&mut self) -> bool {
        let allowed = !self.is_over() && !self.desk.is_shooting();
        if allowed {
            self.end(other(self.choice.map_or(self.turn, |choice| choice.player)));
        }
        allowed
    }

    /* ---------- Mesa ---------- */

    /// Vermelhas na mesa.
    pub fn reds_left(&self) -> usize {
        self.desk.live(&REDS).len()
    }

    /// Bola da vez no começo de uma visita: vermelha enquanto houver; depois, a cor de menor valor.
    fn base_on(&self) -> On {
        self.desk.lowest().map_or(On::Ball(BLACK), |id| if is_red(id) { On::Red } else { On::Ball(id) })
    }

    fn on_ids(&self, on: On) -> Vec<u8> {
        match on {
            On::Red => self.desk.live(&REDS),
            On::Colour => self.desk.live(&COLOURS),
            On::Ball(id) => vec![id],
        }
    }

    fn balls_left(&self) -> usize {
        self.desk.balls()[1..].iter().filter(|b| !b.is_pocketed()).count()
    }

    /// Pontos ainda possíveis na mesa.
    pub fn points_left(&self) -> u32 {
        let colours: u32 = self.desk.live(&COLOURS).into_iter().map(value_of).sum();
        let pending = if self.on == On::Colour { MAX_PENALTY } else { 0 };
        self.reds_left() as u32 * 8 + pending + colours
    }

    /// Alguém já depende de pontos de falta para vencer? Nesse caso não se marca miss.
    pub fn needs_penalties(&self) -> bool {
        self.scores[0].abs_diff(self.scores[1]) > self.points_left()
    }

    /* ---------- Nomeação ---------- */

    /// Esta bola pode ser nomeada agora?
    pub fn can_nominate(&self, id: u8) -> bool {
        let in_play = usize::from(id) < self.desk.balls().len() && !self.desk.ball(id).is_pocketed();
        if !in_play || self.is_over() || self.desk.is_shooting() || self.choice.is_some() {
            return false;
        }
        if self.on == On::Colour {
            id != 0 && !is_red(id)
        } else {
            self.free_ball && !self.on_ids(self.on).contains(&id)
        }
    }

    /// Nomeia a bola da tacada; `None` volta à nomeação pela mira.
    pub fn nominate(&mut self, id: Option<u8>) -> bool {
        let allowed = id.is_none_or(|id| self.can_nominate(id));
        if allowed {
            self.nominated = id;
        }
        allowed
    }

    /* ---------- Escolha depois da falta ---------- */

    /// Resolve a escolha aberta.
    pub fn choose(&mut self, choice: Choice) -> bool {
        let Some(open) = self.choice.filter(|_| self.choices().contains(&choice)) else { return false };
        self.choice = None;
        self.turn = if choice == Choice::Play { open.player } else { other(open.player) };
        self.free_ball = choice == Choice::Play && open.free_ball;
        match self.played.take().filter(|_| choice == Choice::Replace) {
            Some(played) => {
                self.desk.restore(played.balls);
                (self.on, self.free_ball) = (played.on, played.free_ball);
            }
            None => self.misses = 0,
        }
        true
    }

    /// O próximo miss perde o frame?
    pub fn is_on_last_miss(&self) -> bool {
        self.misses == MAX_MISSES - 1
    }

    /* ---------- Julgamento ---------- */

    /// Falta e penalidade: o maior valor entre 4, a bola da vez e as bolas envolvidas.
    fn judge(events: &Events, played: &Played, potted: &[u8]) -> Call {
        let first = played.touching.or(events.first_hit);
        let declared = match played.on {
            On::Colour => played.nominated.or(first.filter(|&id| !is_red(id))),
            _ => None,
        };
        let is_on = |id: u8| match played.on {
            On::Red => is_red(id),
            On::Colour => Some(id) == declared,
            On::Ball(on) => id == on,
        };
        let legal_first = |id: u8| played.free.map_or_else(|| is_on(id), |free| id == free);
        let base = match played.on {
            On::Red => 1,
            On::Colour => played.nominated.map_or(MAX_PENALTY, value_of),
            On::Ball(id) => value_of(id),
        };

        let mut fouls = Vec::new();
        let mut involved = Vec::new();
        if events.pocketed.contains(&0) {
            fouls.push(Foul::Scratch);
        }
        let missed = !first.is_some_and(legal_first);
        match first {
            None => fouls.push(Foul::NoContact),
            Some(id) if missed => {
                fouls.push(Foul::WrongFirst(wanted(played, declared)));
                involved.push(id);
            }
            Some(_) => {}
        }
        if played.pushed {
            fouls.push(Foul::Pushed);
            involved.extend(played.touching);
        }
        let wrong: Vec<u8> = potted.iter().copied().filter(|&id| Some(id) != played.free && !is_on(id)).collect();
        if !wrong.is_empty() {
            involved.extend(&wrong);
            fouls.push(Foul::WrongPotted(wrong));
        }
        // A bola livre vale o mesmo que a bola da vez, e não o próprio valor.
        let worth = |id: u8| if Some(id) == played.free { base } else { value_of(id) };
        let penalty = involved.into_iter().map(worth).fold(MIN_PENALTY.max(base), u32::max);
        Call { fouls, missed, base, declared, penalty }
    }

    /// Depois de tacada sem pontos, a bola livre não pode ser a que esconde a bola da vez.
    fn snookers_behind_free(&self, free: Option<u8>) -> bool {
        let Some(free) = free.filter(|_| self.balls_left() > 2) else { return false };
        let on = self.base_on();
        let ids = self.on_ids(on);
        let hidden = |ignore| self.colours.is_snookered(&self.desk, &ids, ignore);
        on != On::Ball(free) && hidden(None) && !hidden(Some(free))
    }

    fn punish(&mut self, outcome: &mut Outcome, call: &Call, played: &Played) -> Verdict {
        let rival = other(outcome.player);
        self.scores[rival] += outcome.penalty;
        self.run = 0;
        self.on = self.base_on();
        if played.only_black {
            if outcome.scratch {
                self.colours.return_cue(&mut self.desk);
            }
            return Verdict { respotted: self.end_on_black(), ..Verdict::default() };
        }
        let in_sequence = self.misses > 0;
        let excused = !in_sequence && (played.needs_points || self.needs_penalties());
        let miss = call.missed && played.clear && !excused;
        self.misses = if miss && played.full { self.misses + 1 } else { 0 };
        if self.misses >= MAX_MISSES {
            self.end(rival);
            return Verdict { miss, third_miss: true, ..Verdict::default() };
        }
        if outcome.scratch {
            self.colours.return_cue(&mut self.desk);
            self.desk.hand = Some(Zone::InsideD);
        }
        outcome.free_ball = self.colours.is_snookered(&self.desk, &self.on_ids(self.on), None);
        self.choice = Some(FoulChoice { player: rival, free_ball: outcome.free_ball, miss });
        Verdict { miss, ..Verdict::default() }
    }

    fn score(&mut self, outcome: &mut Outcome, played: &Played, finished: Option<u8>) -> Verdict {
        let player = outcome.player;
        self.misses = 0;
        if outcome.points == 0 {
            (self.turn, self.run) = (other(player), 0);
            self.on = self.base_on();
            return Verdict::default();
        }
        outcome.turn_kept = true;
        self.scores[player] += outcome.points;
        self.run += outcome.points;
        self.best[player] = self.best[player].max(self.run);
        self.on = if played.on == On::Red { On::Colour } else { self.base_on() };
        Verdict { respotted: finished == Some(BLACK) && self.end_on_black(), ..Verdict::default() }
    }

    /// Só a preta restava: o frame acaba ou, no empate, ela volta à marca. Devolve `true` no empate.
    fn end_on_black(&mut self) -> bool {
        let [a, b] = self.scores;
        if a != b {
            self.end(usize::from(b > a));
            return false;
        }
        self.colours.respot(&mut self.desk, &[BLACK]);
        self.colours.return_cue(&mut self.desk);
        self.desk.hand = Some(Zone::InsideD);
        (self.respotted, self.on, self.run, self.misses) = (true, On::Ball(BLACK), 0, 0);
        self.turn = usize::from(!self.draw.coin());
        true
    }

    fn end(&mut self, winner: Player) {
        self.frames[winner] += 1;
        self.winner = Some(winner);
        self.desk.hand = None;
        self.choice = None;
    }
}

#[derive(Default)]
struct Verdict {
    miss: bool,
    third_miss: bool,
    respotted: bool,
}

fn wanted(played: &Played, declared: Option<u8>) -> Wanted {
    match (played.free, played.on, declared) {
        (Some(free), ..) => Wanted::Free(free),
        (_, On::Red, _) => Wanted::Red,
        (_, On::Colour, Some(id)) | (_, On::Ball(id), _) => Wanted::Ball(id),
        (_, On::Colour, None) => Wanted::Colour,
    }
}

fn points_for(played: &Played, declared: Option<u8>, potted: &[u8]) -> u32 {
    match played.on {
        _ if potted.is_empty() => 0,
        On::Red => potted.len() as u32,
        On::Colour => declared.map_or(0, value_of),
        On::Ball(id) => value_of(id),
    }
}

impl Rules for Snooker {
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
        match self.nominated {
            Some(id) => Some(vec![id]),
            None if self.free_ball => None,
            None => Some(self.on_ids(self.on)),
        }
    }

    fn choices(&self) -> Vec<Choice> {
        match self.choice {
            None => Vec::new(),
            Some(FoulChoice { miss: false, .. }) => vec![Choice::Play, Choice::Again],
            Some(_) => vec![Choice::Play, Choice::Again, Choice::Replace],
        }
    }

    /// A nomeada ou a que a mira alcança. Encostada numa cor e sem outra na mira, vale a encostada.
    fn nomination_for(&self, shot: Shot) -> Option<u8> {
        let aimed = || self.aim(shot, 1).contact.map(|c| c.target).filter(|&id| self.can_nominate(id));
        let touched = || touching(&self.desk).into_iter().find(|&id| self.on == On::Colour && !is_red(id));
        self.nominated.or_else(aimed).or_else(touched)
    }

    fn prepare(&mut self, shot: Shot) {
        let nominated = self.nomination_for(shot);
        let free = nominated.filter(|_| self.free_ball);
        let on = self.on_ids(self.on);
        let ids = free.map_or_else(|| on.clone(), |id| vec![id]);
        let playable = nominated.map_or_else(|| ids.clone(), |id| vec![id]);
        let touching = touching(&self.desk).into_iter().find(|id| playable.contains(id));
        let sight = Sight::new(&self.desk, |b| !ids.contains(&b.id) && !on.contains(&b.id));
        let from = Point { x: self.desk.cue().x, y: self.desk.cue().y };
        let any = |sees: &dyn Fn(&Ball) -> bool| ids.iter().any(|&id| sees(self.desk.ball(id)));
        self.played = Some(Played {
            on: self.on,
            nominated,
            free,
            free_ball: self.free_ball,
            touching,
            pushed: touching.is_some_and(|id| pushes(&self.desk, id, shot)),
            only_black: self.balls_left() == 1,
            clear: any(&|ball| sight.any_part(from, ball)),
            full: any(&|ball| sight.reaches(from, ball, 0.0)),
            needs_points: self.needs_penalties(),
            balls: self.desk.balls().to_vec(),
        });
    }

    fn resolve(&mut self, events: &Events) -> Outcome {
        let potted: Vec<u8> = events.pocketed.iter().copied().filter(|&id| id != 0).collect();
        let scratch = events.pocketed.contains(&0);
        let played = self.played.take().expect("toda tacada passa por prepare");
        let mut call = Self::judge(events, &played, &potted);
        (self.nominated, self.free_ball) = (None, false);

        // As cores voltam à mesa, menos a da sequência final encaçapada sem falta.
        let finished = match played.on {
            On::Ball(id) if call.fouls.is_empty() && potted.contains(&id) => Some(id),
            _ => None,
        };
        let back: Vec<u8> = potted.iter().copied().filter(|&id| !is_red(id) && Some(id) != finished).collect();
        self.colours.respot(&mut self.desk, &back);

        let points = if call.fouls.is_empty() { points_for(&played, call.declared, &potted) } else { 0 };
        if call.fouls.is_empty() && points == 0 && self.snookers_behind_free(played.free) {
            call.fouls.push(Foul::SnookeredBehindFree);
            call.penalty = MIN_PENALTY.max(call.base);
        }
        let detail = |v: Verdict| Detail::Snooker {
            on: played.on,
            free: played.free,
            miss: v.miss,
            third_miss: v.third_miss,
            respotted: v.respotted,
        };
        let mut outcome = Outcome::new(self.turn, potted, scratch, detail(Verdict::default()));
        outcome.fouls = std::mem::take(&mut call.fouls);
        outcome.points = points;
        let verdict = if outcome.is_foul() {
            outcome.penalty = call.penalty;
            self.punish(&mut outcome, &call, &played)
        } else {
            self.score(&mut outcome, &played, finished)
        };
        outcome.detail = detail(verdict);
        outcome.winner = self.winner;
        self.played = Some(played);
        outcome
    }
}
