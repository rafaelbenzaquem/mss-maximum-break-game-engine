---
id: ROADMAP
tipo: referencia
titulo: Plano de desenvolvimento — engine
status: em-andamento
evidencia: verificado
relacionados: [ADR-0001, REF-MODELO]
atualizado_em: 2026-12-28
---

# Plano de desenvolvimento — engine

A engine é a primeira parte do Maximum Break a ser feita: o servidor e os aplicativos dependem dela. Esforço: P, M ou G; não são prazos.

## Objetivo

Portar o protótipo para Rust sem mudar o resultado, abrir o código e dar a qualquer pessoa o meio de conferir uma partida. Só depois disso a física evolui.

## Crates

| Crate | Conteúdo | Dependências |
|---|---|---|
| `mb-physics` | Estado, movimento, choques, caçapas, taco, perfis de mesa, bola e feltro, hash | Nenhuma, além da biblioteca padrão do Rust |
| `mb-rules` | Bola 8, Bola 9, snooker e sinuca brasileira; decisões entre tacadas; reposição de bolas | `mb-physics` |
| `mb-aim` | Linha de mira, bola fantasma, rebote e curva | `mb-physics` |
| `mb-replay` | Formato da partida gravada e verificação | `mb-physics`, `mb-rules` |
| `mb-audit` | Programa de linha de comando do verificador | `mb-replay` |

`mb-rules` na biblioteca pública depende da [D6](#decisões-em-aberto).

### Uso

O [README](../README.md#usar) mostra uma tacada. Com as regras (M2), o fluxo fica assim:

```rust
// Esboço; os nomes podem mudar no M2.
simulation.strike(shot);
simulation.settle();

assert_eq!(simulation.state_hash(), received_hash);
let outcome = game.resolve(&simulation.events); // códigos, nunca frases
```

## Marcos

| Marco | Resultado | Esforço | Status |
|---|---|---|---|
| [M1 — Porte fiel](#m1--porte-fiel) | A física em Rust repete o protótipo bit a bit, em todas as plataformas | G | em-andamento |
| [M2 — Regras e mira](#m2--regras-e-mira) | As quatro modalidades e a linha de mira, com o mesmo comportamento do protótipo; a Bola 8 e a mira saem primeiro | G | em-andamento |
| [M3 — Auditoria pública](#m3--auditoria-pública) | Qualquer pessoa baixa uma partida e confere o resultado | M | proposto |
| [M4 — Calibração](#m4--calibração) | Valores medidos em mesa real no lugar das estimativas; em paralelo aos demais | G | proposto |
| [M5 — Efeitos novos](#m5--efeitos-novos) | Desvio da branca, massé, tabela mais real e salto | G | proposto |

### M1 — Porte fiel

| ID | Item | Depende de | Esforço | Status |
|---|---|---|---|---|
| M1-01 | Projeto, `rustfmt`, `clippy` com as funções proibidas e integração contínua | — | P | em-validacao |
| M1-02 | Perfis de mesa, bola, feltro e taco, com as 75 combinações | M1-01 | M | em-validacao |
| M1-03 | Gerador de vetores a partir do protótipo, com os números gravados em bits | — | M | em-validacao |
| M1-04 | Movimento no pano e choque entre bolas | M1-02 | M | em-validacao |
| M1-05 | Tabelas, bicos e caçapas | M1-04 | M | em-validacao |
| M1-06 | Tacada em inteiros e conversão da direção com rotina própria | M1-04 | M | em-validacao |
| M1-07 | Vetores das 75 combinações, inclusive saída, em seis plataformas (faltam Android e iOS) | M1-05, M1-06 | M | em-andamento |
| M1-08 | Testes de propriedade e medição de desempenho | M1-07 | M | em-validacao |

**Como o porte é conferido.** O laço do protótipo só usa as operações garantidas, então JavaScript e Rust têm de dar os mesmos bits quando partem da mesma velocidade inicial. O gerador grava estado inicial, velocidade e rotação; o teste em Rust compara a posição de cada bola, sem tolerância. A direção em inteiros é o único ponto que muda de propósito, e ganha vetores próprios.

**Pronto quando:**
1. Os vetores passam sem tolerância em Linux, Windows e macOS, em x86-64 e arm64, conforme a combinação, e também em Android e iOS.
2. Nenhum choque cria energia, e nenhuma bola termina fora da mesa em tacadas sorteadas.
3. O custo por tacada está medido ao lado do protótipo, na mesma máquina.

**Situação em 28/12/2026** (branch `feature/m1-porte-fiel`; verificado por execução, sem validação do responsável):

| Critério | Resultado |
|---|---|
| 1 — Plataformas | Passa em Linux x86-64 e arm64, Windows x86-64 e macOS arm64, com e sem otimização ([execução](https://github.com/rafaelbenzaquem/mss-maximum-break-game-engine/actions/runs/52334506408), revisão `9b45766`). **Faltam Android e iOS** |
| 2 — Energia e limites | `tests/propriedades.rs` passa |
| 3 — Custo | Tabela abaixo |

Mediana de 200 tacadas fortes em cada mesa, num Apple M4, com Node.js 26.9 no protótipo:

| Mesa | Bolas | Protótipo | Engine | Ganho |
|---|---|---|---|---|
| Bola 8 | 16 | 8,0 ms | 1,1 ms | 7× |
| Bola 9 | 10 | 3,4 ms | 0,6 ms | 6× |
| Sinuca brasileira | 8 | 2,6 ms | 0,5 ms | 6× |
| Snooker | 22 | 17,7 ms | 2,1 ms | 8× |

Para repetir: `cargo run --release -p mb-physics --example desempenho` e `node tools/desempenho/medir.cjs <pasta do protótipo>`.

### M2 — Regras e mira

| ID | Item | Depende de | Esforço | Status |
|---|---|---|---|---|
| M2-01 | Interface comum de partida: tacada, relatório, decisão pendente, resultado em códigos | M1 | M | proposto |
| M2-02 | Bola 8 | M2-01 | M | proposto |
| M2-03 | Linha de mira com um rebote e curva | M1 | M | em-validacao |
| M2-04 | Bola 9: saída, push out, três faltas, reposição da 9 | M2-01 | M | proposto |
| M2-05 | Marcas, "D", nomeação, sinuca e bola encostada | M2-01 | M | proposto |
| M2-06 | Snooker: sequência, bola livre, falta e miss, preta de desempate | M2-05 | G | proposto |
| M2-07 | Sinuca brasileira, conferida com o texto da CBBS | M2-05, D11 | M | proposto |

- As decisões entre tacadas viram um tipo próprio, com a escolha padrão para quando o tempo acaba. Quem conta o tempo é o servidor.
- A bola nomeada vai na tacada. O protótipo a deduz pela mira, o que não serve para o jogo online.
- Os sorteios, como a arrumação e o desempate, entram como dado, para que a partida possa ser refeita.
- Os testes do protótipo são a base. O da partida inteira da sinuca brasileira precisa aceitar o fim com a preta encaçapada: hoje ele exige que ela ainda esteja na mesa e falha no macOS.

**Pronto quando:** todos os casos do protótipo passam, e mil partidas sorteadas de cada modalidade chegam ao fim sem estado inválido.

### M3 — Auditoria pública

| ID | Item | Depende de | Esforço | Status |
|---|---|---|---|---|
| M3-01 | Formato da partida gravada: versões, perfis, sorteios, tacadas, decisões e hash de cada tacada | M2-01 | M | proposto |
| M3-02 | `mb-audit`: refaz a partida e mostra a primeira diferença | M3-01 | P | proposto |
| M3-03 | Documentação de cada equação e constante, com a origem | M1 | M | proposto |
| M3-04 | Guia de contribuição e regra para propor mudança na física | — | P | proposto |
| M3-05 | Publicação no crates.io | M3-03 | P | proposto |
| M3-06 | Página que mostra uma partida gravada no navegador, em WebAssembly | M3-01 | M | proposto |

O arquivo guarda também o estado inicial de cada tacada. Assim, uma diferença fica localizada e não contamina o restante da conferência. Ele não traz nick, conta nem outro dado pessoal.

**Pronto quando:** alguém que não participou do projeto, só com o README, refaz uma partida e obtém o mesmo resultado.

### M4 — Calibração

| ID | Item | Esforço | Status |
|---|---|---|---|
| M4-01 | Conferir medidas e regras nos textos oficiais da WPA, da WPBSA e da CBBS | M | proposto |
| M4-02 | Roteiro de filmagem: rolamento, deslizamento, choque frontal e tabela | P | proposto |
| M4-03 | Medição em ao menos uma mesa real, com dados públicos | G | proposto |
| M4-04 | Ajuste dos perfis, com nova versão da física | M | proposto |

Depende de acesso a uma mesa e a uma câmera que grave em alta velocidade. Sem isso, os valores continuam marcados como estimativa.

### M5 — Efeitos novos

| ID | Item | Esforço | Status |
|---|---|---|---|
| M5-01 | Restituição da tabela que varia com a velocidade | M | proposto |
| M5-02 | Desvio da branca com efeito lateral | M | proposto |
| M5-03 | Taco inclinado e curva (massé) | G | proposto |
| M5-04 | Bola que salta, com altura no estado | G | proposto |

Cada efeito entra sozinho, com nova versão da física, vetores e avaliação da sensação no jogo. A M5-04 muda o estado e o hash; avaliar só depois do lançamento.

## Decisões em aberto

| # | Pergunta | Recomendação | Bloqueia |
|---|---|---|---|
| D6 | As regras das modalidades também ficam nesta biblioteca? | Sim, num crate separado da física, para que o árbitro também possa ser auditado | M2 |
| D11 | Quem confere a sinuca brasileira com o texto oficial da CBBS? | O responsável obtém o documento, e o texto do protótipo é comparado com ele | M2-07 |

A numeração é a do plano do produto, por isso não é seguida.

## Riscos

| Risco | Como reduzir |
|---|---|
| Uma otimização muda o último bit | Vetores sem tolerância em toda mudança |
| Contribuição externa altera a física sem intenção | Regra do M3-04: mudança de resultado exige nova versão e justificativa |
| Interface pública congelada cedo demais | Versões 0.x até o lançamento do jogo; 1.0 junto com ele |
| Custo dos bots no snooker | Medido no M1-08: 2,1 ms por tacada. Se não bastar, simular bolas paradas sem custo é a primeira melhoria a avaliar |
