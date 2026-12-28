# Maximum Break — game engine

Biblioteca pública em Rust com a física de bilhar do Maximum Break, um jogo de bilhar online: movimento, efeitos, choques, tabelas, caçapas, mesas, bolas e feltros em unidades reais, e as regras de Bola 8, Bola 9, snooker e sinuca brasileira.

O servidor e os aplicativos do jogo usam esta mesma biblioteca. Com ela, qualquer pessoa poderá ler as contas, refazer uma tacada e conferir o resultado.

*English: open billiards physics engine in Rust (pool, snooker and Brazilian sinuca), shared by the Maximum Break server and apps. The physics and the aiming line work; the game rules are not here yet.*

**Estado (28/12/2026):** a física e a linha de mira funcionam e repetem o protótipo bit a bit. Faltam as regras das modalidades e o verificador de partidas.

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

| Crate | Conteúdo |
|---|---|
| `mb-physics` | Mesas, bolas, feltros, taco e a simulação |
| `mb-aim` | Linha de mira: até onde a branca vai, a bola tocada e o rebote |

## O que a biblioteca garante

- **Mesmo resultado em qualquer plataforma**, bit a bit, para a mesma versão da física (`PHYSICS_VERSION`).
- **Origem declarada:** cada constante diz se veio de regulamento, de produto comercial ou se é estimativa.
- **Sem surpresa:** nada de rede, relógio, sorteio escondido ou código `unsafe`.

No plano: um programa de linha de comando que refaz uma partida gravada e aponta a primeira diferença.

## Conferir

```bash
cargo test --workspace
```

Os testes comparam, sem tolerância, 225 tacadas inteiras, 1200 contas isoladas, 75 combinações de mesa, bolas e feltro e 450 linhas de mira com os números do protótipo em JavaScript. A integração contínua repete tudo em Linux (x86-64 e arm64), Windows (x86-64) e macOS (arm64).

Uma tacada inteira custa de 0,5 a 2,1 ms num Apple M4 (`cargo run --release -p mb-physics --example desempenho`).

## Documentação

- [Plano de desenvolvimento](docs/ROADMAP.md)
- [Modelo físico e parâmetros](docs/referencia/modelo-e-parametros.md)
- [ADR-0001 — Determinismo bit a bit](docs/adr/0001-determinismo-bit-a-bit.md)
- [Índice](docs/README.md) · [Regras dos agentes](AGENTS.md) · [CHANGELOG](CHANGELOG.md)

## Licença

[MIT](LICENSE): uso, cópia, mudança e venda livres, desde que o aviso de autoria acompanhe as cópias.
