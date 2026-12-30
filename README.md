# Maximum Break — game engine

Biblioteca pública em Rust com a física de bilhar do Maximum Break, um jogo de bilhar online: movimento, efeitos, choques, tabelas, caçapas, mesas, bolas e feltros em unidades reais, as regras de Bola 8, Bola 9, snooker e sinuca brasileira, e um adversário do computador em três níveis.

O servidor e os aplicativos do jogo usam esta mesma biblioteca. Com ela, qualquer pessoa poderá ler as contas, refazer uma tacada e conferir o resultado.

*English: open billiards engine in Rust (pool, snooker and Brazilian sinuca), shared by the Maximum Break server and apps: physics, aiming line, game rules and a computer opponent with three levels.*

**Estado (30/12/2026):** a física, a linha de mira e as regras funcionam e repetem o protótipo; o computador joga as quatro modalidades. Falta o verificador de partidas.

## Usar

```toml
[dependencies]
mb-physics = { git = "https://github.com/rafaelbenzaquem/mss-maximum-break-game-engine" }
```

```rust
use mb_physics::{Ball, Choice, Setup, Shot, Simulation, Style};

let table = Setup::new(Style::NineBall, Choice::default());
let balls = vec![
    Ball::new(0, table.head_x, table.middle()), // a branca é sempre a bola 0
    Ball::new(1, table.foot_x, table.middle()),
];
let mut simulation = Simulation::new(table, balls);
simulation.strike(Shot::from_parts(0.0, 0.6, 0.0, 0.3)); // direção, força e ponto de contato
simulation.settle();
```

O exemplo completo roda com `cargo run -p mb-physics --example tacada`.

Uma partida inteira, do computador contra ele mesmo:

```rust
use mb_bot::{Decision, Level, think};
use mb_physics::{Choice, Setup, Style};
use mb_rules::{Draw, EightBall, Game};

let table = Setup::new(Style::EightBall, Choice::default());
let mut game = Game::Eight(EightBall::new(table, Draw::new(7)));
let mut seed = 0;
while !game.rules().is_over() {
    seed += 1;
    // Na Bola 8 não há escolha entre tacadas; na Bola 9 e no snooker, trate também `Decision::Choose`.
    let Decision::Play(plan) = think(&game, Level::Medium, seed) else { break };
    plan.set_up(&mut game); // põe a branca e nomeia a bola, se for o caso
    game.rules_mut().shoot(plan.shot);
    let outcome = game.rules_mut().advance(u32::MAX); // o resultado vem em códigos, sem frases
    println!("{outcome:?}");
}
```

| Crate | Conteúdo |
|---|---|
| `mb-physics` | Mesas, bolas, feltros, taco e a simulação |
| `mb-aim` | Linha de mira: até onde a branca vai, a bola tocada e o rebote |
| `mb-rules` | Bola 8, Bola 9, snooker, sinuca brasileira e treino: vez, faltas, pontos, reposição e escolhas |
| `mb-bot` | Adversário do computador, em três níveis |

### Como o computador joga

Ele usa a mesma física e as mesmas regras de quem está na mesa, sem ver nada a mais:

1. Lista as tacadas possíveis pela geometria: encaçapar, se defender, sair de sinuca e abrir o jogo.
2. Ensaia as melhores em cópias da partida e compara o resultado e a posição em que as bolas param.
3. Escolhe a melhor e taca com um pequeno erro na mão.

O nível define o tamanho desse erro, quantas jogadas ele ensaia e se pensa na bola seguinte. Os valores estão em [`level.rs`](crates/mb-bot/src/level.rs). Para comparar os níveis: `cargo run --release -p mb-bot --example niveis`.

## O que a biblioteca garante

- **Mesmo resultado em qualquer plataforma**, bit a bit, para a mesma versão da física (`PHYSICS_VERSION`). Vale também para o computador: mesma partida, nível e semente dão a mesma jogada.
- **Origem declarada:** cada constante diz se veio de regulamento, de produto comercial ou se é estimativa.
- **Sem surpresa:** nada de rede, relógio, sorteio escondido ou código `unsafe`.

No plano: um programa de linha de comando que refaz uma partida gravada e aponta a primeira diferença.

## Conferir

```bash
cargo test --workspace
```

Os testes comparam, sem tolerância, 225 tacadas inteiras, 1200 contas isoladas, 75 combinações de mesa, bolas e feltro, 450 linhas de mira e 1139 passos de partidas com os números do protótipo em JavaScript. O computador joga partidas inteiras contra ele mesmo, e o nível de cima tem de vencer. A integração contínua repete tudo em Linux (x86-64 e arm64), Windows (x86-64) e macOS (arm64).

Uma tacada inteira custa de 0,5 a 2,1 ms num Apple M4 (`cargo run --release -p mb-physics --example desempenho`).

## Documentação

- [Plano de desenvolvimento](docs/ROADMAP.md)
- [Modelo físico e parâmetros](docs/referencia/modelo-e-parametros.md)
- [ADR-0001 — Determinismo bit a bit](docs/adr/0001-determinismo-bit-a-bit.md)
- [Índice](docs/README.md) · [Regras dos agentes](AGENTS.md) · [CHANGELOG](CHANGELOG.md)

## Licença

[MIT](LICENSE): uso, cópia, mudança e venda livres, desde que o aviso de autoria acompanhe as cópias.
