//! Resultado de uma tacada, em códigos.

use crate::{Group, On, Phase, Player};

/// O que as regras decidiram depois de uma tacada.
#[derive(Clone, Debug, PartialEq)]
pub struct Outcome {
    /// Quem jogou.
    pub player: Player,
    /// Faltas cometidas; vazio numa jogada limpa.
    pub fouls: Vec<Foul>,
    /// Bolas encaçapadas, sem a branca, na ordem em que caíram.
    pub potted: Vec<u8>,
    /// A branca caiu?
    pub scratch: bool,
    /// Pontos de quem jogou.
    pub points: u32,
    /// Pontos dados ao adversário.
    pub penalty: u32,
    /// Quem jogou continua?
    pub turn_kept: bool,
    /// O adversário ficou com bola livre?
    pub free_ball: bool,
    /// Vencedor, quando a partida, ou o frame, acabou. No treino, que tem um jogador só, é sempre 0.
    pub winner: Option<Player>,
    /// O que é próprio de cada modalidade.
    pub detail: Detail,
}

impl Outcome {
    pub(crate) fn new(player: Player, potted: Vec<u8>, scratch: bool, detail: Detail) -> Self {
        Self {
            player,
            fouls: Vec::new(),
            potted,
            scratch,
            points: 0,
            penalty: 0,
            turn_kept: false,
            free_ball: false,
            winner: None,
            detail,
        }
    }

    /// Houve falta?
    pub fn is_foul(&self) -> bool {
        !self.fouls.is_empty()
    }
}

/// Bola que era preciso tocar primeiro.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wanted {
    /// Esta bola.
    Ball(u8),
    /// Uma bola do grupo.
    Group(Group),
    /// Uma vermelha.
    Red,
    /// Uma cor.
    Colour,
    /// A bola livre nomeada.
    Free(u8),
}

/// Falta.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Foul {
    /// A branca caiu.
    Scratch,
    /// A branca não tocou em nada.
    NoContact,
    /// Tocou primeiro na bola errada.
    WrongFirst(Wanted),
    /// Tocou primeiro na 8 com a mesa aberta.
    EightFirst,
    /// Nada caiu nem tocou a tabela depois do contato.
    NoRail,
    /// Poucas bolas na tabela na saída; leva o mínimo.
    WeakBreak(u8),
    /// Empurrou a bola em que a branca estava encostada.
    Pushed,
    /// Caíram bolas que não podiam cair.
    WrongPotted(Vec<u8>),
    /// A bola livre deixou o adversário em sinuca.
    SnookeredBehindFree,
}

/// Por que a saída da sinuca brasileira se repete.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Replay {
    /// A vermelha caiu.
    RedFell,
    /// O adversário ficou em sinuca.
    Snookered,
}

/// O que é próprio de cada modalidade.
#[derive(Clone, Debug, PartialEq)]
pub enum Detail {
    /// Bola 8.
    Eight {
        /// Foi a saída?
        was_break: bool,
        /// Grupo definido nesta tacada.
        assigned: Option<Group>,
    },
    /// Treino.
    Practice {
        /// Bônus pelas vidas, com a mesa limpa.
        bonus: Option<u32>,
    },
    /// Bola 9.
    Nine {
        /// Foi a saída?
        was_break: bool,
        /// Foi push out?
        push: bool,
        /// Saída irregular?
        bad_break: bool,
    },
    /// Sinuca brasileira.
    Brazilian {
        /// Bola visada.
        target: u8,
        /// Castigo por errar uma numerada.
        castigo: bool,
        /// Saída repetida.
        replay: Option<Replay>,
        /// Diferença de pontos que encerrou a partida.
        lead: Option<u32>,
        /// A preta voltou à marca para desempatar.
        respotted: bool,
        /// Fase em que a tacada foi jogada.
        phase: Phase,
    },
    /// Snooker.
    Snooker {
        /// Bola da vez na tacada.
        on: On,
        /// Bola livre nomeada.
        free: Option<u8>,
        /// Errou a bola da vez com caminho livre.
        miss: bool,
        /// Terceiro miss seguido.
        third_miss: bool,
        /// A preta voltou à marca para desempatar.
        respotted: bool,
    },
}
