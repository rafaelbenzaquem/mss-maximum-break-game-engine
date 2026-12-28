---
id: REF-MODELO
tipo: referencia
titulo: Modelo físico e parâmetros
status: proposto
evidencia: constatado
relacionados: [M1, M4, ADR-0001]
atualizado_em: 2026-12-28
---

# Modelo físico e parâmetros

Valores e contas do protótipo (`mss-avatares-ux`, revisão `532f2c2`), que o porte precisa reproduzir. Unidades: metros, quilos e segundos; medidas de equipamento em milímetros.

**Origem dos valores:** R = regulamento; C = produto comercial; L = faixa da literatura; E = estimativa. Nenhum foi medido em mesa real.

## 1. Estado e eixos

Cada bola tem posição (x, y), velocidade (vx, vy) e rotação (wx, wy, wz). O eixo x segue o comprimento da mesa, y desce na tela e z entra na mesa. Rotação wz positiva é horária para quem olha de cima.

## 2. Movimento no pano

R é o raio, g a gravidade (9,80665 m/s²), h o passo (1/2000 s), μₛ o atrito de deslizamento e μᵣ a resistência ao rolamento.

- **Velocidade no ponto de contato:** u = (vx + R·wy, vy − R·wx). Ela é zero quando a bola rola sem escorregar.
- **Escorregando**, se |u| > 3,5·μₛ·g·h: a velocidade perde μₛ·g·h na direção de u, e a rotação ganha 2,5/R vezes essa parcela.
- **Passagem para o rolamento:** a velocidade perde 2/7 de u de uma vez.
- **Rolando:** a velocidade perde μᵣ·g·h. O feltro com pelo soma um empurrão para o topo da mesa.
- **Giro lateral:** wz perde uma quantidade fixa por segundo, conforme o feltro.

Conferência: a 3 m/s, a bola escorrega por 2v/(7·μₛ·g) = 0,437 s e passa a rolar com 5/7 da velocidade. Rolando a 2 m/s, para em v²/(2·μᵣ·g) = 20,39 m.

## 3. Choques

- **Bola com bola:** massas iguais, restituição 0,95 (L) e atrito 0,05 (L). O impulso tangencial é o menor entre o atrito e o necessário para eliminar o deslizamento (1/7). Ele desvia a bola tocada e passa efeito a ela. O choque é resolvido no instante exato do contato, não no fim do passo.
- **Bola com tabela:** o bico toca a 63,5% do diâmetro (R: de 62,5% a 64,5%). O atrito com a borracha troca rotação por velocidade.
- **Caçapa:** a bola cai quando o centro dela passa da borda do buraco. Bicos retos no pool e arredondados na sinuca e no snooker.

## 4. Taco

| Parâmetro | Valor | Origem |
|---|---|---|
| Massa | 0,54 kg | E |
| Restituição da sola | 0,75 | E |
| Velocidade do taco | 0,18 a 4,6 m/s; até 7,4 na saída da Bola 8 e da Bola 9 | E |
| Contato máximo fora do centro | 0,5 do raio | L |

A velocidade do taco cresce com o quadrado da força. A bola sai a v·(1 + e)/(1 + m/M + 2,5·d²), em que e é a restituição da sola, m a massa da bola, M a do taco e d a distância do contato ao centro, em raios.

## 5. Mesas

| ID | Mesa | Área de jogo (mm) | Boca canto / meio (mm) | Restituição da tabela | Origem |
|---|---|---|---|---|---|
| `pool9` | Oficial 9 pés | 2540 × 1270 | 115,9 / 128,6 | 0,80 | Tamanho e faixa das bocas: R (WPA) |
| `pool8` | Clube 8 pés | 2340 × 1170 | 117,5 / 130,2 | 0,78 | Tamanho: C; restituição: E |
| `pool7` | Bar 7 pés | 1980 × 990 | 117,5 / 130,2 | 0,72 | Tamanho: C; restituição: E |
| `sinuca284` | Sinuca oficial | 2840 × 1420 | 92 / 104 | 0,80 | Tamanho: R (padrão brasileiro, conferir edição); bocas: E |
| `sinuca200` | Sinuca de bar | 2000 × 1000 | 98 / 108 | 0,72 | Tamanho: C; o resto: E |
| `snooker12` | Oficial 12 pés | 3569 × 1778 | 86 / 98 | 0,80 | Tamanho: R (WPBSA); bocas: E |
| `snooker10` | Clube 10 pés | 2974 × 1482 | 86 / 98 | 0,78 | E, oficial reduzida a 10/12 |

## 6. Bolas

| ID | Conjunto | Diâmetro | Massa | Origem |
|---|---|---|---|---|
| `pool57` | Pool | 57,15 mm | 165 g | Diâmetro: R; massa dentro da faixa de 156 a 170 g |
| `brasil54` | Brasileiras, padrão antigo | 54 mm | 137 g | C |
| `snooker52` | Snooker | 52,5 mm | 129 g | Diâmetro: R; massa: C |
| `snooker52p` | Snooker pesadas | 52,5 mm | 142 g | Diâmetro: R; massa: C |

## 7. Feltros

| ID | Feltro | Deslizamento | Rolamento | Perda do giro (rad/s²) | Soma na tabela | Atrito na borracha | Pelo |
|---|---|---|---|---|---|---|---|
| `classico` | Clássico | 0,20 | 0,010 | 10 | 0 | 0,17 | 0 |
| `torneio` | Torneio | 0,16 | 0,0065 | 6 | +0,03 | 0,14 | 0 |
| `pelo` | Lã com pelo | 0,24 | 0,011 | 11 | 0 | 0,18 | 0,18 |
| `clube` | Clube | 0,28 | 0,0135 | 13 | −0,02 | 0,21 | 0 |
| `gasto` | Gasto e úmido | 0,36 | 0,015 | 15 | −0,06 | 0,26 | 0 |

Deslizamento, rolamento e giro do Clássico são valores iniciais da literatura (L). Os outros feltros são estimativas dentro das faixas: 0,15 a 0,40; 0,005 a 0,015; 5 a 15 rad/s².

## 8. Combinações por modalidade

| Modalidade | Mesas | Bolas | Combinações com os 5 feltros |
|---|---|---|---|
| Bola 8 | `pool9`, `pool8`, `pool7`, `sinuca284`, `sinuca200` | `pool57` no pool; `brasil54` na sinuca | 25 |
| Bola 9 | `pool9`, `pool8`, `pool7` | `pool57` | 15 |
| Sinuca brasileira | `sinuca284`, `sinuca200` | `brasil54`; na oficial, também `snooker52` | 15 |
| Snooker | `snooker12`, `snooker10` | `snooker52`, `snooker52p` | 20 |

## 9. Fora do modelo

Salto, taco inclinado e massé, desvio da branca pelo efeito lateral, restituição que varia com a velocidade, mesa desnivelada, temperatura e umidade. Entram pelo [M5](../ROADMAP.md#m5--efeitos-novos), cada um com nova versão da física.

## 10. Fontes

[WPA](https://wpapool.com/) (pool), [WPBSA](https://wpbsa.com/) (snooker), CBBS (sinuca brasileira), [Dr. Dave](https://drdavepoolinfo.com/faq/physics/physical-properties/) (atritos e giro) e a [prova TP B-6](https://billiards.colostate.edu/technical_proofs/new/TP_B-6.pdf) da Colorado State (atrito no contato). O protótipo consultou parte delas por resumos; o M4 confere os textos originais.
