//! Tacadas que vale ensaiar: encaçapar, defender, sair de sinuca e abrir o jogo.

use std::f64::consts::TAU;

use mb_aim::{AimLine, predict};
use mb_physics::{CUE, Point, Shot, ball_speed, trig};
use mb_rules::{Desk, Game};

use crate::{
    layout::{Layout, Pot, ahead, angle_of, heading_of, spot, toward},
    level::{Skill, Stroke},
    prey::Prey,
};

/// Parte da velocidade que a branca perde escorregando até rolar.
const SLIDE: f64 = 1.4;
/// Velocidade com que a bola ainda chega à caçapa, em m/s.
const ARRIVAL: f64 = 0.35;
/// Velocidades para sair de uma sinuca, em m/s.
const ESCAPES: [f64; 2] = [2.0, 3.4];
/// Pontos de contato na bola da frente, na saída.
const BREAKS: [f64; 3] = [0.0, 0.2, -0.2];

/// O que fazer nesta vez.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Plan {
    /// Onde pôr a branca, quando ela está na mão.
    pub place: Option<Point>,
    /// Anunciar o push out, na Bola 9?
    pub push_out: bool,
    /// Bola a nomear.
    pub nominate: Option<u8>,
    /// Tacada.
    pub shot: Shot,
}

impl Plan {
    /// Deixa a partida pronta para a tacada. Devolve se tudo foi aceito.
    pub fn set_up(&self, game: &mut Game) -> bool {
        let placed = self.place.is_none_or(|at| game.rules_mut().desk_mut().place_cue(at));
        let announced = match game {
            Game::Nine(g) if self.push_out => g.set_push_out(true),
            Game::Brazilian(g) if self.nominate.is_some() => g.nominate(self.nominate),
            Game::Snooker(g) if self.nominate.is_some() => g.nominate(self.nominate),
            _ => true,
        };
        placed && announced
    }
}

/// Tacada possível e a chance de sair como desenhada.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Idea {
    pub plan: Plan,
    pub odds: f64,
}

/// Quem taca de um lugar da mesa: junta a posição da branca e o que se sabe do taco.
pub(crate) struct Striker<'a> {
    desk: &'a Desk,
    place: Option<Point>,
    preys: &'a [Prey],
}

impl<'a> Striker<'a> {
    /// `desk` já tem a branca no lugar; `place` diz se ela veio da mão.
    pub const fn new(desk: &'a Desk, place: Option<Point>, preys: &'a [Prey]) -> Self {
        Self { desk, place, preys }
    }

    pub fn cue(&self) -> Point {
        spot(self.desk.cue())
    }

    fn idea(&self, prey: &Prey, shot: Shot, odds: f64) -> Idea {
        let nominate = prey.nominate.then_some(prey.id);
        Idea { plan: Plan { place: self.place, push_out: false, nominate, shot }, odds }
    }

    /// Tacada nesta direção, com a branca saindo a `speed` m/s.
    fn shot(&self, heading: Point, speed: f64, stroke: Stroke) -> Shot {
        let simulation = &self.desk.simulation;
        let angle = angle_of(heading);
        let full = Shot::from_parts(angle, 1.0, stroke.side, stroke.follow);
        let share = speed / ball_speed(full, &simulation.table, simulation.strongest);
        let lowest = CUE.softest / simulation.strongest;
        // A velocidade cresce com o quadrado da força.
        let power = ((share - lowest) / (1.0 - lowest)).clamp(0.0, 1.0).sqrt();
        Shot::from_parts(angle, power, stroke.side, stroke.follow)
    }

    fn line(&self, shot: Shot, bounces: u32) -> AimLine {
        let simulation = &self.desk.simulation;
        predict(&simulation.table, &simulation.balls, simulation.strongest, shot, bounces)
    }

    fn prey_hit(&self, line: &AimLine) -> Option<&Prey> {
        let hit = line.contact.as_ref()?;
        self.preys.iter().find(|prey| prey.id == hit.target)
    }

    /* ---------- Encaçapar ---------- */

    /// Velocidade mínima da branca para a bola chegar à caçapa.
    fn pace(&self, pot: &Pot) -> f64 {
        let table = self.desk.table();
        let drag = 2.0 * table.surface.roll * table.gravity;
        let object = SLIDE * (drag * pot.run + ARRIVAL * ARRIVAL).sqrt();
        let contact = object / pot.cut;
        (contact * contact + drag * pot.cue_run).sqrt()
    }

    /// Tacadas para uma jogada de encaçapar, uma por jeito de bater.
    pub fn pot(&self, prey: &Prey, pot: &Pot, skill: &Skill) -> Vec<Idea> {
        let odds = pot.odds(skill.aim);
        let idea = |stroke: &Stroke| Some(self.idea(prey, self.sink(pot, *stroke)?, odds));
        skill.strokes.iter().filter_map(idea).collect()
    }

    /// Acha a direção que manda a bola para a caçapa, com o desvio do atrito entre as bolas.
    fn sink(&self, pot: &Pot, stroke: Stroke) -> Option<Shot> {
        let target = spot(self.desk.ball(pot.target));
        let (speed, reach) = (self.pace(pot) * stroke.pace, 2.0 * self.desk.table().ball_radius);
        let wanted = angle_of(pot.heading);
        let mut lean = 0.0;
        let mut shot = None;
        for _ in 0..3 {
            let ghost = ahead(target, heading_of(wanted - lean), -reach);
            let tried = self.shot(toward(self.cue(), ghost).0, speed, stroke);
            let hit = self.line(tried, 0).contact.filter(|hit| hit.target == pot.target)?;
            let error = angle_of(hit.object) - wanted;
            lean += angle_of(heading_of(error)); // de −π a π
            shot = Some(tried);
        }
        shot
    }

    /* ---------- Defender ---------- */

    /// Toques diretos nas bolas mais próximas, com vários contatos e velocidades.
    pub fn covers(&self, layout: &Layout, skill: &Skill) -> Vec<Idea> {
        let (count, contacts, speeds) = skill.cover;
        let cue = self.cue();
        let mut near: Vec<_> =
            self.preys.iter().filter_map(|prey| Some((prey, toward(cue, layout.ball(prey.id)?)))).collect();
        near.sort_by(|a, b| a.1.1.total_cmp(&b.1.1));
        let mut ideas = Vec::new();
        let mut used = 0;
        for (prey, (heading, distance)) in near {
            let before = ideas.len();
            for contact in contacts {
                let angle = angle_of(heading) + self.lean(*contact, distance);
                ideas.extend(self.touch(prey, angle, speeds));
            }
            used += usize::from(ideas.len() > before);
            if used == count {
                break;
            }
        }
        ideas
    }

    /// Giro para tocar a bola fora do centro. `contact` vai de -1 a 1, de um raspão ao outro.
    fn lean(&self, contact: f64, distance: f64) -> f64 {
        trig::asin((contact * 2.0 * self.desk.table().ball_radius / distance).clamp(-1.0, 1.0))
    }

    fn touch(&self, prey: &Prey, angle: f64, speeds: &[f64]) -> Vec<Idea> {
        let heading = heading_of(angle);
        let shot = |speed: &f64| self.shot(heading, *speed, PLAIN);
        let reaches = |shot: &Shot| self.prey_hit(&self.line(*shot, 0)).is_some_and(|hit| hit.id == prey.id);
        speeds.iter().map(shot).filter(reaches).map(|shot| self.idea(prey, shot, 1.0)).collect()
    }

    /* ---------- Sair de sinuca ---------- */

    /// Caminhos por tabela até uma bola permitida, procurados em toda a volta.
    pub fn escapes(&self, skill: &Skill) -> Vec<Idea> {
        let (directions, bounces) = skill.escape;
        let headings = (0..directions).map(|i| f64::from(i) / f64::from(directions) * TAU);
        let try_out = |angle: f64| {
            ESCAPES.into_iter().filter_map(move |speed| {
                let shot = self.shot(heading_of(angle), speed, PLAIN);
                let line = self.line(shot, bounces);
                Some(self.idea(self.prey_hit(&line)?, shot, 1.0))
            })
        };
        headings.flat_map(try_out).collect()
    }

    /// Sem ideia melhor: direto na bola permitida mais próxima.
    pub fn straight(&self) -> Option<Idea> {
        let headings = self.preys.iter().map(|prey| (prey, toward(self.cue(), spot(self.desk.ball(prey.id)))));
        let (prey, (heading, _)) = headings.min_by(|a, b| a.1.1.total_cmp(&b.1.1))?;
        Some(self.idea(prey, self.shot(heading, ESCAPES[0], PLAIN), 1.0))
    }

    /* ---------- Abrir ---------- */

    /// Saída da Bola 8 e da Bola 9: com tudo na bola da frente.
    pub fn breaks(&self) -> Vec<Idea> {
        let Some(front) = self.desk.balls()[1..].iter().min_by(|a, b| a.x.total_cmp(&b.x)) else { return Vec::new() };
        let (heading, distance) = toward(self.cue(), spot(front));
        let shot = |contact: f64| {
            let angle = angle_of(heading) + self.lean(contact, distance);
            let shot = Shot::from_parts(angle, 1.0, 0.0, 0.0);
            Idea { plan: Plan { place: self.place, shot, ..Plan::default() }, odds: 1.0 }
        };
        BREAKS.map(shot).to_vec()
    }
}

const PLAIN: Stroke = Stroke { pace: 1.0, side: 0.0, follow: 0.0 };
