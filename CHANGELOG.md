# Changelog — Maximum Break game engine

Todas as mudanças relevantes desta biblioteca. Formato: Keep a Changelog; versões: SemVer. A versão da física (`physics_version`) é um número à parte e aparece em cada entrada que a muda.

## [Não publicado]

### Adicionado
- `mb-rules` com as regras de Bola 8, Bola 9, snooker, sinuca brasileira e treino, conferidas passo a passo com o protótipo (M2-01, M2-02, M2-04 a M2-07).
- `mb-bot`, adversário do computador em três níveis para as quatro modalidades (M2-08).
- `mb-physics` com a física do protótipo, na versão 1: movimento, choques, tabelas, caçapas, taco e os perfis de mesa, bolas e feltro (M1-02, M1-04, M1-05, M1-06).
- `mb-aim` com a linha de mira, um rebote e a curva da branca (M2-03).
- Vetores gerados pelo protótipo e comparados sem tolerância; testes de propriedade; medição de desempenho (M1-03, M1-07, M1-08).
- Integração contínua em Linux, Windows e macOS (M1-01).
- Licença MIT.
- Plano de desenvolvimento, modelo físico com parâmetros e ADR-0001.

### Alterado
- D6 decidida: as regras fazem parte desta biblioteca, em pacote separado da física.
- ADR-0001 aceita: resultado idêntico, bit a bit, em toda plataforma.
- Documentação independente dos repositórios privados, com as decisões em aberto no próprio plano.
