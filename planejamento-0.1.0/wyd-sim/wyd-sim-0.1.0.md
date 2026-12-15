# wyd-sim 0.1.0 — abertura do planejamento

> Pergunta: "que cálculo o `wyd-sim` entrega, com que garantia de determinismo e o que falta para começar o código?"
> Público: Produto, arquitetura, QA e equipe do `wyd-sim`
> Dono: equipe do `wyd-sim`
> Base: `wyd-protocol-0.1.0.md` §1.2; `wyd-ops/proposta-versoes-e-cobertura-funcional.md` §7.2; `AGENTS.md` §6
> Revisado em: 2026-12-15
>
> Estado do conjunto: [`checklist-aceite-donos.md`](../checklist-aceite-donos.md) · decisões do dono:
> [`checklist-aceite-donos.md`](../checklist-aceite-donos.md) · inventário de
> issues: [`github-mapping.md`](../wyd-ops/docs/github-mapping.md) · lacunas: [`lacunas.md`](lacunas.md)
> (`V`, 2026-11-29).

**Estado:** em implementação (2026-12-15). Abertura em 2026-11-22; **três fórmulas escritas e
provadas por fixture executada** (dano, chance de acerto e drop), com `formula_version` por fórmula e
número de `content_version` no cabeçalho (`V`, 2026-12-15, `cargo test -p wyd-sim`: 22 inline + 19
contrato + 1 propriedade = 42 testes verdes). As fases `S0`, `S1` e `S2` foram aplicadas em 2026-12-15: os
módulos `economy` e `movement` saíram do crate e voltam na `S3` com fonte; `fixtures` foi para
`tests/comum/` (decisão A, §8.1 do plano de camadas); a `S1` cobriu zero, saturação/overflow,
arredondamento, erros e fixou `FORMULA_VERSION = 1`, `CONTENT_VERSION = 7` e o hash do cenário de
referência; a `S2` extraiu `modelo/` e `dominio/` puros, separou acerto de dano e criou
`aplicacao/resolver_ataque`, deixando `scenario` sem cálculo. O piso de 90% no CI não foi alterado (CI intacto). A expressão numérica deles não está provada. O dono respondeu em 2026-12-14: `LSIM-08` fica com parâmetro provisório, `LSIM-09` espera a fonte
(sem delta provisório) e `LSIM-10` ficou na opção B: o conteúdo entrega o divisor efetivo e o `sim` o aplica; o
histórico está no `lacunas.md` §5. Os **7 `RF-SIM` + 6 `RNF-SIM`** estão em
`docs/specs/requisitos.md` e o roadmap tem DoD por fatia desde 2026-11-25. Este sistema existe para que a
regra de jogo não seja inventada por estimativa.

## 1. O que ele faz

Concentra o cálculo do jogo em funções puras e determinísticas: dano, chance, curva de nível,
experiência, drop e cooldown. Recebe valores tipados — do `wyd-core` em tempo de jogo, do catálogo
em `content` — e devolve resultado. Não lê banco, não abre socket e não guarda estado entre
chamadas: a mesma entrada produz a mesma saída.

## 2. O que ele **não** faz

| Fora | Dono |
|---|---|
| decidir **quando** a fórmula é aplicada | `wyd-core` |
| carregar e versionar o dado de conteúdo (item, skill, curva) | `wyd-db` (`content`) |
| arredondar para o cliente ou formatar para a tela | `wyd-protocol` / `wyd-portal` |
| equilibrar o jogo (valor final de dano, EXP) | produto |
| guardar histórico de cálculo | `wyd-db` (`ops.audit_log`, quando auditável) |

## 3. Contratos

| # | Contrato | Direção | Forma | Garantia | Dono | Estado |
|---|---|---|---|---|---|---|
| M1 | função de cálculo | sim ← `wyd-core` | função pura, sem I/O | determinística; mesma entrada, mesma saída | `wyd-sim` | **proposto** |
| M2 | origem dos coeficientes | sim ← `content` | valor tipado lido pelo chamador | nenhum coeficiente dentro do código sem fonte | `wyd-db` | **proposto** |
| M3 | versão do cálculo | sim declara | `formula_version` próprio + `content_version` usado, na resposta | mudança de fórmula é rastreável | `wyd-sim` + `wyd-db` | **decidido** `LSIM-02` (`Q-SIM-2` = A, 2026-11-23) |
| M4 | prova de determinismo | sim → QA | fixtures JSON versionadas com entrada, saída esperada e identificador da versão de fórmula | reprova quando diverge | QA + `wyd-sim` | **implementado** `LSIM-03` (`Q-SIM-3` = A) para dano, acerto e drop (`V`, 2026-12-07); economia e deslocamento em `LSIM-08`/`LSIM-09` |

**Organização (D-04 = A): fechada em 2026-11-25.** A auditoria (`wyd-ops/auditoria-de-organizacao.md`) listava para este sistema: árvore de `src/`/`tests/` ausente, `RF-SIM` não numerados, plano de teste próprio ausente, roadmap parcial. Fechado em 2026-11-25 com `src/.gitkeep` + `tests/.gitkeep`, `docs/arquitetura/componentes.md`, `docs/planos/plano-de-testes.md`, `docs/specs/requisitos.md` (7 `RF-SIM` + 6 `RNF-SIM`) e `docs/roadmap/` (index.md + roadmap.md com DoD por fatia). `LSIM-01`–`LSIM-04` fechadas; dano, acerto e drop implementados com fixtures; `S0`/`S1`/`S2` aplicadas em 2026-12-15 (42 testes verdes); economia e deslocamento seguem para `S3`.

## 4. Estado medido (`V`, 2026-11-22; páginas recontadas em 2026-11-29)

| Medida | Valor | Comando |
|---|---:|---|
| Páginas de planejamento | 14 | `find planejamento-0.1.0/wyd-sim -name '*.md'` (2026-12-07) |
| Arquivos de código e prova | 19 | `find crates/wyd-sim -type f` sem `target/` (2026-12-15): `Cargo.toml`, 10 módulos em `src/`, 2 alvos de teste existentes, `tests/comum/mod.rs`, `tests/contrato/fixtures.rs`, `tests/contrato/formulas.rs` e 3 fixtures JSON |
| Fórmulas com fixture executada | 3 | dano, acerto e drop em `cargo test -p wyd-sim` (2026-12-07); economia e deslocamento sem expressão decidida |
| Issues no GitHub | 4 abertas | `gh issue list --label area/wyd-sim --state all`, 2026-11-29 (4 abertas, 0 fechadas) |

## 5. O que falta

`lacunas.md`: as quatro de projeto fecharam, e `LSIM-05`–`LSIM-07` abriram em 2026-12-05 para as áreas `G-16`, `G-17` e `G-20` (forja, gema/refino e RNG de paridade), todas **bloqueadas** em decisão do dono. `LSIM-02` fechou em 2026-11-23 por resposta explícita do
dono (`Q-SIM-2` = A): cada fórmula carrega `formula_version` próprio, registrado na spec e no cabeçalho
do fixture junto do número de `content_version` usado. `LSIM-03` fechou na mesma data (`Q-SIM-3` = A):
fixtures JSON versionadas em `tests/fixtures/sim/<formula>.json`, com entrada, saída esperada e
identificador da versão de fórmula; implementadas para `damage`, `accuracy` e `drop` (8 + 7 + 9
vetores) e carregadas pelo alvo `contrato` via `tests/comum/mod.rs`. `LSIM-01` (lista de fórmulas) fechou em
2026-11-23: fatia vertical com vetor por fórmula — dano físico, chance de acerto, drop, uma fórmula de
economia e o deslocamento puro do passo 6. `LSIM-04` (aritmética) fechou na mesma data: aritmética
inteira na unidade do domínio, percentual em bps, sem escala global (a 1/1000 foi dispensada por falta
de consumidor no schema) e arredondamento meio-para-longe-do-zero uma vez por fórmula, `f64` só em
exibição. As decisões estão em `docs/proposta-decisoes-sim.md` §4.

**Implementação de 2026-12-07; `S0` em 2026-12-15 (`V`).** `damage`, `accuracy` e `drop` têm fórmula de produção,
`FORMULA_VERSION: u32` próprio e fixture em `crates/wyd-sim/tests/fixtures/sim/`, carregada pelo alvo
`tests/contrato/fixtures.rs` — `cargo test -p wyd-sim` soma 42 testes verdes (22 lib, 19 contrato, 1 propriedade). O drop implementado é a
regra do **7662** (divisor, `roll % divisor == 0`), não a variante de 1..1.000.000 por item que o módulo
do `acervo de referência do jogo` adotava citando a mesma seção. `economy`, `movement` e a taxa efetiva de drop não têm
forma numérica em fonte alguma: viraram `LSIM-08`–`LSIM-10`, com recomendação em
`docs/questionario-formulas-em-aberto.md`, e **não** foram inventados. O dono respondeu em
2026-12-14; os parâmetros de economia seguem provisórios (`LSIM-08`), o deslocamento espera a fonte
(`LSIM-09`), e em `LSIM-10` o conteúdo entrega o divisor efetivo, sem cálculo de escala no `sim`.

## 6. Verificação para sair do papel

1. ~~Primeira fórmula escrita com exemplo numérico e origem citada~~ — **cumprido em 2026-12-07** para
dano, acerto e drop, com vetor em `tests/fixtures/sim/` e fixture carregada pelo alvo de teste. As duas
fórmulas restantes da lista (`LSIM-01`) não têm expressão decidida: `LSIM-08`/`LSIM-09`.
2. `LSIM-04` decidida em 2026-11-23: aritmética inteira, percentual em bps, sem escala global, e
   `f64` só em exibição (`docs/proposta-decisoes-sim.md` §4).
3. `RF-SIM` numerados com vetor de prova por requisito.
4. Árvore de `src/` e `tests/` planejada; nenhum teste com `sleep` ou relógio real.
5. Nenhum número de balanceamento inventado: valor sem fonte é `H` com lacuna.

## 7. Próximas páginas
**Sem arquivo no repositório:** `docs/guia-teste/vetores-deterministicos.md` — caminho planejado (ou nome de referência citado como referência); nenhum desses arquivos está versionado hoje.

`docs/arquitetura/fronteira.md`, `docs/specs/formulas/` (uma página por família de cálculo),
`docs/guia-teste/vetores-deterministicos.md` e `docs/roadmap/` com DoD.
