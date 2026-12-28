---
id: ADR-0001
tipo: adr
titulo: Determinismo bit a bit em todas as plataformas
status: aceita
data: 2026-12-28
decisores: [responsável]
relacionados: [M1]
atualizado_em: 2026-12-28
---

# ADR-0001 — Determinismo bit a bit em todas as plataformas

Aprovada pelo responsável em 28/12/2026 (documentado).

## Contexto

O servidor simula a tacada, e cada aplicativo a repete para animar. Um auditor precisa refazer a partida depois. Todos têm de chegar ao mesmo lugar.

Medições no protótipo em JavaScript, em 28/12/2026 (Node 26.9.0, macOS em arm64): mudar o último bit da velocidade não mudou as bolas encaçapadas em nenhuma de 240 tacadas isoladas. Mudar o último bit da mira na primeira tacada alterou o placar de 12 em 30 partidas simuladas de sinuca brasileira, a mais precoce na 12ª tacada. O erro cresce de uma tacada para a outra.

O Rust [garante](https://doc.rust-lang.org/std/primitive.f64.html) o resultado exato de `sqrt` e segue o IEEE 754 nas quatro operações. Já `sin`, `cos` e semelhantes têm precisão não especificada, que varia por plataforma e versão.

## Opções consideradas

| Opção | Prós | Contras |
|---|---|---|
| **A — `f64` com operações garantidas** (escolhida) | É o que o protótipo já faz no laço; permite conferir o porte bit a bit; rápido | Exige disciplina e verificação automática |
| B — Ponto fixo | Determinismo por construção | Reescrever e recalibrar o modelo; risco de estouro; perde a conferência com o protótipo |
| C — Tolerar diferenças e corrigir no fim | Simples | A animação salta, e a auditoria perde valor |

## Decisão

Opção A, com estas regras:

1. No caminho que decide o resultado, só `+ − × ÷` e `sqrt`, em `f64`, com passo fixo de 1/2000 s.
2. A tacada chega em inteiros: direção como fração da volta em 32 bits, força e efeito em 16 bits. A engine converte a direção em vetor com rotina própria, feita só das operações permitidas.
3. O `clippy` barra as funções proibidas pela lista `disallowed-methods`, e a verificação falha se aparecer uma.
4. O hash do estado final usa os bits exatos de posição, caçapa e ordem de queda. Ele detecta divergência; não é prova de segurança.
5. `physics_version` muda a cada alteração de resultado. Um programa pode usar duas versões da biblioteca ao mesmo tempo, porque o Cargo aceita a mesma dependência com dois nomes.
6. Fora do caminho do resultado, como na linha de mira e no desenho, a trigonometria comum é permitida.

## Consequências

- Plataformas aceitas: x86-64, arm64 e WebAssembly. x86 de 32 bits fica fora, por causa da unidade de ponto flutuante antiga.
- O compilador não junta multiplicação e soma por conta própria em Rust; `mul_add` explícito é proibido.
- Otimizar o laço continua possível, desde que os vetores passem.

## Gatilhos de revisão

- Uma plataforma aceita falha nos vetores sem que haja erro no código.
- Efeitos novos, como a bola que salta, exigem funções fora da lista.
