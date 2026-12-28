# Agentes — engine

Interaja em português do Brasil. Antes de trabalhar, leia o [plano](docs/ROADMAP.md), a [ADR-0001](docs/adr/0001-determinismo-bit-a-bit.md) e o [modelo físico](docs/referencia/modelo-e-parametros.md).

**Este é o único repositório público do Maximum Break e será usado por terceiros.** Nada de segredo, infraestrutura, dado pessoal, problema de segurança dos serviços MSS ou link para repositório privado. O que o leitor precisa saber fica escrito aqui.

## Limites

- **A física é contrato.** Mudar uma constante, a ordem das contas, a ordem de percurso ou o passo exige novo `physics_version` e vetores novos, na mesma entrega.
- **No caminho que decide o resultado, só `+ − × ÷` e `sqrt` em `f64`.** São proibidos `sin`, `cos`, `atan2`, `hypot`, `powi`, `powf`, `exp`, `mul_add` e `f32`. A direção da tacada usa a rotina da própria engine.
- **Não reordene conta para simplificar.** `a + b + c` e `a + (b + c)` podem dar resultados diferentes.
- **Ordem fixa.** Percorra bolas por número e tabelas na ordem do perfil. Nada de `HashMap` no resultado.
- **Sem dependência no crate de física**, sem `unsafe`, sem relógio e sem sorteio interno. Quem chama fornece o que é sorteado.
- **Regras não conhecem física por dentro**, só o relatório da tacada. Falta e fim de partida saem como código, nunca como frase.
- **Toda constante cita a origem:** regulamento, produto comercial, literatura ou estimativa.

## Git

Cada mudança usa uma branch própria (`feature/*`, `fix/*` ou `docs/*`), com código e documentação juntos. Merge na `main`, versões e publicação dependem do responsável. Sem force push.

## Evidências

Separe o que foi **constatado** no código, **documentado** por alguém, **verificado por execução** e **proposto**. Não declare teste ou resultado que não aconteceu.
