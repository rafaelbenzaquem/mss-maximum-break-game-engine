# Agentes — engine

Valem as [regras do Maximum Break](https://github.com/rafaelbenzaquem/mss-maximum-break/blob/main/AGENTS.md). Leia também o [plano](docs/ROADMAP.md), a [ADR-0001](docs/adr/0001-determinismo-bit-a-bit.md) e o [modelo físico](docs/referencia/modelo-e-parametros.md).

**Este repositório é público e será usado por terceiros.** Nada de segredo, infraestrutura, dado pessoal ou referência a problema de segurança dos serviços MSS.

## Limites

- **A física é contrato.** Mudar uma constante, a ordem das contas, a ordem de percurso ou o passo exige novo `physics_version` e vetores novos, na mesma entrega.
- **No caminho que decide o resultado, só `+ − × ÷` e `sqrt` em `f64`.** São proibidos `sin`, `cos`, `atan2`, `hypot`, `powi`, `powf`, `exp`, `mul_add` e `f32`. A direção da tacada usa a rotina da própria engine.
- **Não reordene conta para simplificar.** `a + b + c` e `a + (b + c)` podem dar resultados diferentes.
- **Ordem fixa.** Percorra bolas por número e tabelas na ordem do perfil. Nada de `HashMap` no resultado.
- **Sem dependência no crate de física**, sem `unsafe`, sem relógio e sem sorteio interno. Quem chama fornece o que é sorteado.
- **Regras não conhecem física por dentro**, só o relatório da tacada. Falta e fim de partida saem como código, nunca como frase.
- **Toda constante cita a origem:** regulamento, produto comercial, literatura ou estimativa.
