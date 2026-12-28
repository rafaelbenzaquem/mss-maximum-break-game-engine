//! Catálogo de mesas, bolas, feltros e estilos de jogo.
//!
//! A origem de cada valor (regulamento, produto comercial, literatura ou estimativa) está em
//! `docs/referencia/modelo-e-parametros.md`. Medidas de equipamento em milímetros.

/// Estilo de jogo. Define as mesas e bolas possíveis e as marcas no pano.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Style {
    /// Bola 8 e treino.
    EightBall,
    /// Bola 9.
    NineBall,
    /// Sinuca brasileira.
    Brazilian,
    /// Snooker.
    Snooker,
}

/// Mesa do catálogo.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Table {
    /// Oficial de 9 pés.
    Pool9,
    /// Clube de 8 pés.
    Pool8,
    /// Bar de 7 pés.
    Pool7,
    /// Sinuca oficial, 2,84 m.
    Sinuca284,
    /// Sinuca de bar, 2 m.
    Sinuca200,
    /// Snooker oficial de 12 pés.
    Snooker12,
    /// Snooker de clube, 10 pés.
    Snooker10,
}

/// Conjunto de bolas do catálogo.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Balls {
    /// Pool, 57,15 mm.
    Pool57,
    /// Brasileiras, 54 mm.
    Brasil54,
    /// Snooker, 52,5 mm.
    Snooker52,
    /// Snooker pesadas, 52,5 mm.
    Snooker52Heavy,
}

/// Feltro do catálogo.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Cloth {
    /// Equilibrado: valores de partida da especificação.
    Classic,
    /// Liso e rápido.
    Tournament,
    /// Lã com pelo, que puxa a bola lenta para o topo.
    Napped,
    /// Grosso e lento.
    Club,
    /// Gasto e úmido.
    Worn,
}

/// Escolha de equipamento. O que ficar em `None`, ou não combinar com o estilo, usa a opção inicial dele.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Choice {
    /// Mesa.
    pub table: Option<Table>,
    /// Bolas.
    pub balls: Option<Balls>,
    /// Feltro.
    pub cloth: Option<Cloth>,
}

/// Medidas de uma mesa.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TableProfile {
    /// Comprimento da área de jogo, em mm.
    pub length: f64,
    /// Largura da área de jogo, em mm.
    pub width: f64,
    /// Formato das bocas.
    pub(crate) pockets: Pockets,
    /// Restituição da tabela, antes do ajuste do feltro.
    pub rail: f64,
}

/// Medidas de um conjunto de bolas.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BallsProfile {
    /// Diâmetro, em mm.
    pub diameter: f64,
    /// Massa, em kg.
    pub mass: f64,
}

/// Comportamento de um feltro.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClothProfile {
    /// Atrito de deslizamento.
    pub slide: f64,
    /// Resistência ao rolamento.
    pub roll: f64,
    /// Perda do efeito lateral, em rad/s por segundo.
    pub spin: f64,
    /// Soma na restituição da tabela.
    pub rail: f64,
    /// Atrito com a borracha forrada.
    pub rail_grip: f64,
    /// Inclinação dos pelos, que puxa a bola que rola para o topo da mesa.
    pub nap: f64,
}

/// Boca cortada em ângulo, como no pool. `cut` é a direção da face, a partir da ponta do bico.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct StraightPocket {
    pub mouth: f64,
    pub cut: (f64, f64),
    /// Da linha da boca até onde a bola cai.
    pub shelf: f64,
    pub hole: f64,
}

/// Boca de bicos arredondados. `gap` é a menor passagem e `jaw`, o raio do bico.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct RoundPocket {
    pub gap: f64,
    pub jaw: f64,
    pub shelf: f64,
    pub hole: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Pockets {
    Straight { corner: StraightPocket, middle: StraightPocket },
    Round { corner: RoundPocket, middle: RoundPocket },
}

const fn pool(corner: f64, middle: f64) -> Pockets {
    Pockets::Straight {
        corner: StraightPocket { mouth: corner, cut: (-0.788011, -0.615661), shelf: 41.0, hole: 62.0 },
        middle: StraightPocket { mouth: middle, cut: (-0.241922, -0.970296), shelf: 5.0, hole: 64.0 },
    }
}

const fn round(corner: (f64, f64, f64), middle: (f64, f64, f64, f64)) -> Pockets {
    Pockets::Round {
        corner: RoundPocket { gap: corner.0, jaw: corner.1, shelf: 0.0, hole: corner.2 },
        middle: RoundPocket { gap: middle.0, jaw: middle.1, shelf: middle.2, hole: middle.3 },
    }
}

const SNOOKER_POCKETS: Pockets = round((86.0, 90.0, 46.0), (98.0, 45.0, 12.0, 50.0));

impl Table {
    /// Todas as mesas.
    pub const ALL: [Self; 7] =
        [Self::Pool9, Self::Pool8, Self::Pool7, Self::Sinuca284, Self::Sinuca200, Self::Snooker12, Self::Snooker10];

    /// Identificador estável, usado em arquivos e no contrato de rede.
    pub const fn id(self) -> &'static str {
        match self {
            Self::Pool9 => "pool9",
            Self::Pool8 => "pool8",
            Self::Pool7 => "pool7",
            Self::Sinuca284 => "sinuca284",
            Self::Sinuca200 => "sinuca200",
            Self::Snooker12 => "snooker12",
            Self::Snooker10 => "snooker10",
        }
    }

    /// Medidas da mesa.
    pub const fn profile(self) -> TableProfile {
        let (length, width, pockets, rail) = match self {
            Self::Pool9 => (2540.0, 1270.0, pool(115.9, 128.6), 0.80),
            Self::Pool8 => (2340.0, 1170.0, pool(117.5, 130.2), 0.78),
            Self::Pool7 => (1980.0, 990.0, pool(117.5, 130.2), 0.72),
            Self::Sinuca284 => (2840.0, 1420.0, round((92.0, 60.0, 49.0), (104.0, 35.0, 10.0, 53.0)), 0.80),
            Self::Sinuca200 => (2000.0, 1000.0, round((98.0, 45.0, 52.0), (108.0, 25.0, 8.0, 55.0)), 0.72),
            Self::Snooker12 => (3569.0, 1778.0, SNOOKER_POCKETS, 0.80),
            Self::Snooker10 => (2974.0, 1482.0, SNOOKER_POCKETS, 0.78),
        };
        TableProfile { length, width, pockets, rail }
    }

    /// Bolas que combinam com a mesa.
    pub const fn balls(self) -> &'static [Balls] {
        match self {
            Self::Pool9 | Self::Pool8 | Self::Pool7 => &[Balls::Pool57],
            Self::Sinuca284 => &[Balls::Brasil54, Balls::Snooker52],
            Self::Sinuca200 => &[Balls::Brasil54],
            Self::Snooker12 | Self::Snooker10 => &[Balls::Snooker52, Balls::Snooker52Heavy],
        }
    }
}

impl Balls {
    /// Todos os conjuntos.
    pub const ALL: [Self; 4] = [Self::Pool57, Self::Brasil54, Self::Snooker52, Self::Snooker52Heavy];

    /// Identificador estável.
    pub const fn id(self) -> &'static str {
        match self {
            Self::Pool57 => "pool57",
            Self::Brasil54 => "brasil54",
            Self::Snooker52 => "snooker52",
            Self::Snooker52Heavy => "snooker52p",
        }
    }

    /// Medidas das bolas.
    pub const fn profile(self) -> BallsProfile {
        let (diameter, mass) = match self {
            Self::Pool57 => (57.15, 0.165),
            Self::Brasil54 => (54.0, 0.137),
            Self::Snooker52 => (52.5, 0.129),
            Self::Snooker52Heavy => (52.5, 0.142),
        };
        BallsProfile { diameter, mass }
    }
}

impl Cloth {
    /// Todos os feltros.
    pub const ALL: [Self; 5] = [Self::Classic, Self::Tournament, Self::Napped, Self::Club, Self::Worn];

    /// Identificador estável.
    pub const fn id(self) -> &'static str {
        match self {
            Self::Classic => "classico",
            Self::Tournament => "torneio",
            Self::Napped => "pelo",
            Self::Club => "clube",
            Self::Worn => "gasto",
        }
    }

    /// Comportamento do feltro.
    pub const fn profile(self) -> ClothProfile {
        let (slide, roll, spin, rail, rail_grip, nap) = match self {
            Self::Classic => (0.20, 0.010, 10.0, 0.0, 0.17, 0.0),
            Self::Tournament => (0.16, 0.0065, 6.0, 0.03, 0.14, 0.0),
            Self::Napped => (0.24, 0.011, 11.0, 0.0, 0.18, 0.18),
            Self::Club => (0.28, 0.0135, 13.0, -0.02, 0.21, 0.0),
            Self::Worn => (0.36, 0.015, 15.0, -0.06, 0.26, 0.0),
        };
        ClothProfile { slide, roll, spin, rail, rail_grip, nap }
    }
}

impl Style {
    /// Todos os estilos.
    pub const ALL: [Self; 4] = [Self::EightBall, Self::NineBall, Self::Brazilian, Self::Snooker];

    /// Identificador estável.
    pub const fn id(self) -> &'static str {
        match self {
            Self::EightBall => "bola8",
            Self::NineBall => "bola9",
            Self::Brazilian => "sinuca",
            Self::Snooker => "snooker",
        }
    }

    /// Mesas do estilo; a primeira é a inicial.
    pub const fn tables(self) -> &'static [Table] {
        match self {
            Self::EightBall => &[Table::Pool9, Table::Pool8, Table::Pool7, Table::Sinuca284, Table::Sinuca200],
            Self::NineBall => &[Table::Pool9, Table::Pool8, Table::Pool7],
            Self::Brazilian => &[Table::Sinuca284, Table::Sinuca200],
            Self::Snooker => &[Table::Snooker12, Table::Snooker10],
        }
    }

    const fn all_balls(self) -> &'static [Balls] {
        match self {
            Self::EightBall => &[Balls::Pool57, Balls::Brasil54],
            Self::NineBall => &[Balls::Pool57],
            Self::Brazilian => &[Balls::Brasil54, Balls::Snooker52],
            Self::Snooker => &[Balls::Snooker52, Balls::Snooker52Heavy],
        }
    }

    /// Bolas possíveis numa mesa deste estilo; a primeira é a inicial.
    pub fn balls_for(self, table: Table) -> Vec<Balls> {
        self.all_balls().iter().copied().filter(|b| table.balls().contains(b)).collect()
    }

    /// Equipamento válido para o estilo: o que faltar ou não combinar volta ao inicial.
    pub fn resolve(self, choice: Choice) -> (Table, Balls, Cloth) {
        let table = pick(choice.table, self.tables());
        (table, pick(choice.balls, &self.balls_for(table)), choice.cloth.unwrap_or(Cloth::Classic))
    }

    /// A mesa deste estilo tem linha de baulk e "D"?
    pub(crate) const fn has_baulk(self) -> bool {
        matches!(self, Self::Brazilian | Self::Snooker)
    }
}

fn pick<T: Copy + PartialEq>(wanted: Option<T>, list: &[T]) -> T {
    wanted.filter(|w| list.contains(w)).unwrap_or(list[0])
}
