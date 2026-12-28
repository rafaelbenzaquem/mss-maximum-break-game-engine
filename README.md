# Maximum Break — game engine

Biblioteca pública em Rust com a física de bilhar do [Maximum Break](https://github.com/rafaelbenzaquem/mss-maximum-break): movimento, efeitos, choques, tabelas, caçapas, mesas, bolas e feltros em unidades reais, e as regras de Bola 8, Bola 9, snooker e sinuca brasileira.

O servidor e os aplicativos do jogo usam esta mesma biblioteca. Com ela, qualquer pessoa poderá ler as contas, refazer uma tacada e conferir o resultado.

*English: open billiards physics engine in Rust (pool, snooker and Brazilian sinuca), shared by the Maximum Break server and apps. Planning stage, no code yet.*

**Estado (28/12/2026):** planejamento. O código ainda não começou.

## O que a biblioteca vai garantir

- **Mesmo resultado em qualquer plataforma**, bit a bit, para a mesma versão da física.
- **Origem declarada:** cada constante diz se veio de regulamento, de produto comercial ou se é estimativa.
- **Sem surpresa:** nada de rede, relógio, sorteio escondido ou código `unsafe`.
- **Verificável:** um programa de linha de comando refaz uma partida gravada e aponta a primeira diferença.

## Documentação

- [Plano de desenvolvimento](docs/ROADMAP.md)
- [Modelo físico e parâmetros](docs/referencia/modelo-e-parametros.md)
- [ADR-0001 — Determinismo bit a bit](docs/adr/0001-determinismo-bit-a-bit.md)
- [Índice](docs/README.md) · [Regras dos agentes](AGENTS.md) · [CHANGELOG](CHANGELOG.md)

## Licença

A biblioteca será livre. A licença ainda depende de decisão ([D3](https://github.com/rafaelbenzaquem/mss-maximum-break/blob/main/docs/pendencias.md)) e entra antes do primeiro código. Até lá, não há permissão de uso ou redistribuição.
