# `wyd-sim` — fórmulas com forma numérica em aberto (questionário)

> Pergunta: "quais fórmulas da lista de `LSIM-01` ainda não têm forma numérica decidida nem provada na referência, e qual é a recomendação para cada uma?"
> Público: Produto, arquitetura e equipe do `wyd-sim`
> Dono: produto + arquitetura
> Base: `lacunas.md` `LSIM-01`, `LSIM-08`, `LSIM-09`, `LSIM-10`; `docs/proposta-decisoes-sim.md` §4; `referência do jogo` §4; `referência do jogo` §1; `wyd-server/docs/planos/esqueleto-de-ponta-a-ponta.md` §2
> Revisado em: 2026-12-17

**Estado:** respondido pelo dono em 2026-12-14. `LSIM-08` segue a recomendação A, com o parâmetro
declarado provisório e a calibrar; em `LSIM-09`, o dono decidiu em 2026-12-14 esperar a fonte antes de
implementar e, em 2026-12-17, adotou a expressão A como fonte/decisão final. Em `LSIM-10`, a resposta
"completo, 100% implementado" foi esclarecida na opção B: o conteúdo entrega o divisor efetivo e o
`sim` só o aplica; o cálculo da escala ficava fora do crate. **Revisão de 2026-12-31:** o dono pediu
a matemática oficial do 7662 e o cálculo do divisor passou para `dominio/drop.rs`
(`MobKilled.cpp:2758-2887`). As três (economia, movimento e taxa
efetiva de drop) foram implementadas ou fechadas na `S3` em 2026-12-17; nenhum coeficiente foi
escolhido por estimativa.

## 1. O que já está provado e implementado (`V`, 2026-12-07)

| Fórmula | Forma implementada | Fonte da forma |
|---|---|---|
| dano físico | `base + atributo + equipamento` → skill → buff → crítico → defesa menos perfuração → resistência → absorção → saturação em zero | `referência do jogo`; exemplo de 250 conferido à mão |
| chance de acerto | `10 000 + acurácia − evasão`, limitada a `0..=10 000`; acerta quando `roll < chance` | `referência do jogo` |
| drop | divisor do slot: cai quando `roll % divisor == 0`; divisor `0` e `1` caem sempre | `referência do jogo` §1, itens 3–4 (`TMSrv/MobKilled.cpp:2759-2887`, `Basedef.cpp:222-239`) |

As três têm fixture em `crates/wyd-sim/tests/fixtures/sim/` e alvo `cargo test -p wyd-sim`.

A lista de `LSIM-01` também nomeia **uma fórmula de economia** e o **deslocamento puro** do passo 6. A
decisão fixa que eles existem; **a expressão numérica de nenhum dos dois está escrita em fonte
alguma** — nem no planejamento novo, nem na referência reverificado. É o que este questionário pede.

## 2. `Q-SIM-5` — qual é a fórmula de economia? (`LSIM-08`)

**Medido (`V`, 2026-12-07).** `referência do jogo` §4 registra **confirmado** apenas que o
dono do castelo recebe **40% do imposto arrecadado nas três cidades**; o rateio por cidade está
explicitamente **não confirmado**, e §5 traz a loja de NPC só em parte. O banco já tem coluna de taxa em
bps (`tax_rate_bps`, `P-07`). Não existe tabela de preço nem fórmula de imposto no planejamento novo.

**O que está em jogo.** Sem fórmula, o repasse de imposto nasce dentro do `wyd-core` — exatamente o
defeito que `LCORE-03` fechou.

| Opção | O que é | Consequência |
|---|---|---|
| **A (recomendada)** | Repasse ao dono do castelo: `repasse = div_round(imposto_bruto × share_bps, 10 000)`, com `share_bps` vindo do conteúdo e `4 000` (40%) como primeiro valor provado | cobre a única regra confirmada; rateio por cidade e preço de NPC ficam fora, declarados |
| B | Preço de loja de NPC com desconto por reputação | mais visível ao jogador; a base não está provada (só parcial em `economia.md` §5) |
| C | Deixar economia fora da `0.1.0` | nenhum retrabalho; `LSIM-01` deixa de ser cumprida por inteiro |

**Recomendação: A.** É a única regra de economia **confirmada** na referência; a entrada é o imposto bruto
(calculado por quem arrecada, não pelo `sim`) e `share_bps` é conteúdo, então nenhum número de
balanceamento nasce no código. `div_round` é o arredondamento único de `LSIM-04`. **Custo:** uma fórmula
estreita. **Recusa B** por base não provada; **C** por contrariar `LSIM-01` sem decisão do dono.

## 3. `Q-SIM-6` — qual é a expressão do deslocamento puro? (`LSIM-09`)

**Medido (`V`, 2026-12-07).** `wyd-server/docs/planos/esqueleto-de-ponta-a-ponta.md` §2 fixa só o
**contrato**: o `sim` recebe entrada tipada (velocidade, tick, modificador de terreno) e devolve o
deslocamento, sem colisão, sem relógio e sem RNG. Nenhum documento novo e nenhum módulo de referência
publica a expressão; `referência do jogo` não tem cálculo de movimento próprio.

**O que está em jogo.** O passo 6 do esqueleto só fecha se o número vier de função pura; escrever a
expressão por conta própria seria inventar regra de jogo.

| Opção | O que é | Consequência |
|---|---|---|
| **A (recomendada)** | `delta = div_round(velocidade × ticks × terreno_bps, 10 000)`, uma vez, inteiro; terreno = `10 000` no neutro | fecha o passo 6 com o contrato atual; coeficientes do conteúdo |
| B | Vetor por eixo, com direção vinda do protocolo | mais fiel a um movimento 2D; depende de captura (`LPRT-03`) |
| C | Fora da `0.1.0` até a captura | zero invenção; o passo 6 fica sem cálculo e a onda C não anda por ele |

**Recomendação: A.** É a menor expressão compatível com a entrada que o próprio esqueleto já tipou
(velocidade, tick, terreno), usa o arredondamento único de `LSIM-04` e não exige dado novo. **Custo:**
um coeficiente de terreno. **Recusa B** por depender de captura ainda não operada; **C** por deixar o
passo 6 sem número.

**Resposta do dono (2026-12-14, pergunta refeita no [`checklist`](../../checklist-aceite-donos.md)
§7.1):** esperar a fonte antes de implementar; a opção A deste bloco **não** foi adotada, e o passo 6
ficou sem cálculo até a fonte provar a expressão. Nenhum delta provisório foi fixado.

**Adoção (2026-12-17):** o dono adotou a expressão A deste bloco como fonte/decisão final —
`delta = div_round(velocidade × ticks × terreno_bps, 10 000)`, uma vez, inteiro, terreno neutro
`10 000` (100%). Implementada na `S3` em `dominio/movimento.rs::deslocamento`, com fixture
`tests/fixtures/sim/movement.json` (8 vetores) e fachada `movement`; a `S3` também entrou com
`economy` (`LSIM-08`, fixture `economy.json`, 7 vetores).

## 4. `Q-SIM-7` — a taxa efetiva de drop (escala e bônus) entra na `0.1.0`? (`LSIM-10`)

**Medido (`V`, 2026-12-07).** `drops.md` §1, item 6 registra que slots `0–23` e `60–63` têm escala pelo
nível do monstro, e §2 lista bônus de evento, canal e gema de diamante (+8%), mas **nenhuma das duas
coisas tem fórmula publicada**. A resolução do drop (divisor) está implementada; a taxa efetiva não.

| Opção | O que é | Consequência |
|---|---|---|
| **A (recomendada)** | Fora da `0.1.0`: o `sim` recebe o divisor **já efetivo** do conteúdo | nada inventado; a escala entra quando houver fórmula provada |
| B | Implementar `divisor_efetivo = div_round(divisor × 10 000, 10 000 + bonus_bps)` agora | cobre gema/canal; a escala por nível continua sem fonte |
| C | Implementar escala por nível e bônus juntos | cobre tudo; exige uma fórmula que nenhuma fonte publica |

**Recomendação: A.** Manter a resolução provada e deixar a taxa efetiva como entrada evita inventar
balanceamento; B e C ficam para quando a fonte existir. **Custo:** o conteúdo precisa entregar o divisor
final.

## 5. O que acontece quando o dono responder

1. A resposta vira linha fechada em `lacunas.md`, com data e evidência, como em `LSIM-01`–`LSIM-07`.
2. A fórmula decidida ganha spec em `docs/specs/formulas/`, `formula_version` próprio (`LSIM-02`) e
   fixture em `crates/wyd-sim/tests/fixtures/sim/<formula>.json` (`LSIM-03`).
3. As fórmulas voltaram na `S3` (2026-12-17): `economy` e `movement` estão em `dominio/` com
   fixtures `economy.json` e `movement.json`, `formula_version` próprio e teste de contrato.
