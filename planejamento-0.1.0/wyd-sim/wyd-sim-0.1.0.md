# wyd-sim 0.1.0 — abertura do planejamento

> Pergunta: "que cálculo o `wyd-sim` entrega, com que garantia de determinismo e o que falta para começar o código?"
> Público: Produto, arquitetura, QA e equipe do `wyd-sim`
> Dono: equipe do `wyd-sim`
> Base: `wyd-protocol-0.1.0.md` §1.2; `wyd-ops/proposta-versoes-e-cobertura-funcional.md` §7.2; `AGENTS.md` §6
> Revisado em: 2026-12-17
>
> Estado do conjunto: [`checklist-aceite-donos.md`](../checklist-aceite-donos.md) · decisões do dono:
> [`checklist-aceite-donos.md`](../checklist-aceite-donos.md) · inventário de
> issues: [`github-mapping.md`](../wyd-ops/docs/github-mapping.md) · lacunas: [`lacunas.md`](lacunas.md)
> (`V`, 2026-11-29).

**Estado:** concluído (2026-12-17). Abertura em 2026-11-22; **cinco fórmulas escritas e
provadas por fixture executada** (dano, chance de acerto, drop, economia e movimento), com
`formula_version` por fórmula e número de `content_version` no cabeçalho (`V`, 2026-12-17,
`cargo test -p wyd-sim --all-targets`: 34 lib + 4 aplicação + 1 cenário + 30 contrato + 1 propriedade
= 70 testes verdes). As fases `S0`, `S1` e `S2` foram aplicadas em 2026-12-15 e as fases `S3`, `S4` e
`S5` em 2026-12-17: `fixtures` foi para `tests/comum/` (decisão A, §8.1 do plano de camadas); a `S1`
cobriu zero, saturação/overflow, arredondamento, erros e fixou `FORMULA_VERSION = 1`,
`CONTENT_VERSION = 7` e o hash do cenário de referência; a `S2` extraiu `modelo/` e `dominio/` puros,
separou acerto de dano e criou `aplicacao/resolver_ataque`, deixando `scenario` sem cálculo; a `S3`
devolveu `economy` (`LSIM-08`, `dominio/economia.rs::repasse`) e `movement` (`LSIM-09`, expressão A
adotada pelo dono em 2026-12-17: `delta = div_round(velocidade × ticks × terreno_bps, 10 000)`,
terreno neutro `10 000`), com `modelo/dinheiro.rs`, fixtures `economy.json` (7 vetores) e
`movement.json` (8 vetores), fachadas `economy`/`movement` e os casos de uso
`aplicacao/{resolver_drop,calcular_progressao}.rs` provados em `tests/aplicacao.rs` (4 testes); a
`S4` separou `cenario/{entrada,execucao,relatorio}.rs`, manteve `scenario` como fachada e provou a
paridade em `tests/cenario/paridade.rs` contra `tests/fixtures/cenario/cenario.json` (hash
`cf856b3680e44e50`, repetição e agregação de vida); a `S5` adicionou `tests/qualidade/guardas.rs` +
`tests/qualidade/guardas/regras.rs` (7 testes) com varredura de IO/rede/processo/ambiente e
dependências de produção em `src/` e teto de 300 em `src/` e `tests/`, reprovando pelo nome de forma
determinística (300 aceito, 301/302 reprovados), e `cargo doc --no-deps -p wyd-sim` verde. O plano de
camadas do `wyd-sim` (`S0`–`S5`) está concluído e não há item pendente executável no crate; a `N5` do
`wyd-net` fechou em 2026-12-17 (guarda de importação/300 linhas em `tests/qualidade/guardas.rs` + `tests/qualidade/guardas/regras.rs`; 68 testes na `N5` e 78 no estado atual após as revisões em 2026-12-18; cobertura remedida em 2026-12-19 em 91,12% linhas/91,54% regiões/91,77% funções) e o plano `N0`–`N5` do `wyd-net` está concluído; não há próximo item executável desbloqueado na fila (evidência em `wyd-ops/docs/planos/medicoes-lnet-01-lbot-03.md` §4.6.2/§4.6.3/§4.6.4 e no plano do `wyd-net` §5/§6). O piso de 90% no
CI não foi alterado (CI intacto). O dono respondeu em 2026-12-14: `LSIM-08` ficou com parâmetro
provisório, `LSIM-09` esperava a fonte (adotada como expressão A em 2026-12-17) e `LSIM-10` ficou na
opção B: o conteúdo entrega o divisor efetivo e o `sim` o aplica; em 2026-12-31 o dono reviu
`LSIM-10` para a matemática oficial do 7662 no `sim` (`dominio/drop.rs`); o histórico está no `lacunas.md`
§5 e §6. Os **7 `RF-SIM` + 6 `RNF-SIM`** estão em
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
| M1 | função de cálculo | sim ← `wyd-core` | função pura, sem I/O | determinística; mesma entrada, mesma saída | `wyd-sim` | **implementado** (`V`, 2026-12-17: 70 testes, guarda de IO em `tests/qualidade/guardas.rs`) |
| M2 | origem dos coeficientes | sim ← `content` | valor tipado lido pelo chamador | nenhum coeficiente dentro do código sem fonte | `wyd-db` | **proposto** |
| M3 | versão do cálculo | sim declara | `formula_version` próprio + `content_version` usado, na resposta | mudança de fórmula é rastreável | `wyd-sim` + `wyd-db` | **decidido** `LSIM-02` (`Q-SIM-2` = A, 2026-11-23) |
| M4 | prova de determinismo | sim → QA | fixtures JSON versionadas com entrada, saída esperada e identificador da versão de fórmula | reprova quando diverge | QA + `wyd-sim` | **implementado** `LSIM-03` (`Q-SIM-3` = A) para dano, acerto e drop (`V`, 2026-12-07), economia e movimento (`economy.json`, `movement.json`, `S3`, 2026-12-17) e para o cenário de paridade (`tests/fixtures/cenario/cenario.json`, `S4`, 2026-12-17) |

**Organização (D-04 = A): fechada em 2026-11-25.** A auditoria (`wyd-ops/auditoria-de-organizacao.md`) listava para este sistema: árvore de `src/`/`tests/` ausente, `RF-SIM` não numerados, plano de teste próprio ausente, roadmap parcial. Fechado em 2026-11-25 com `src/.gitkeep` + `tests/.gitkeep`, `docs/arquitetura/componentes.md`, `docs/planos/plano-de-testes.md`, `docs/specs/requisitos.md` (7 `RF-SIM` + 6 `RNF-SIM`) e `docs/roadmap/` (index.md + roadmap.md com DoD por fatia). `LSIM-01`–`LSIM-04` fechadas; dano, acerto e drop implementados com fixtures; `S0`/`S1`/`S2` aplicadas em 2026-12-15 e `S3`/`S4`/`S5` em 2026-12-17 (70 testes verdes; `tests/qualidade/guardas.rs` cobre IO e teto de 300); `S3` fechou com `economy` e `movement` e o plano de camadas está concluído (sem pendente executável no `wyd-sim`).

## 4. Estado medido (`V`, 2026-11-22; páginas recontadas em 2026-11-29)

| Medida | Valor | Comando |
|---|---:|---|
| Páginas de planejamento | 14 | `find planejamento-0.1.0/wyd-sim -name '*.md'` (2026-12-07) |
| Arquivos de código e prova | 54 | `find crates/wyd-sim -type f` sem `target/` (2026-12-17): `Cargo.toml`, 36 módulos em `src/`, 11 arquivos `.rs` de teste em 4 alvos (1083 linhas, incluindo `tests/aplicacao.rs`, `tests/qualidade/guardas.rs` e `tests/qualidade/guardas/regras.rs`), fixture de cenário e 5 fixtures JSON de fórmula |
| Fórmulas com fixture executada | 5 | dano, acerto, drop, economia e movimento em `cargo test -p wyd-sim --all-targets` (2026-12-17) |
| Issues no GitHub | 4 abertas | `gh issue list --label area/wyd-sim --state all`, 2026-11-29 (4 abertas, 0 fechadas) |

## 5. O que falta

`lacunas.md`: as quatro de projeto fecharam, e `LSIM-05`–`LSIM-07` abriram em 2026-12-05 para as áreas `G-16`, `G-17` e `G-20` (forja, gema/refino e RNG de paridade) e fecharam em 2026-12-06 com as decisões de escopo do dono; restam dependências de captura/conteúdo (`G-20` depende da saída do `rand()` do cliente 7662 e `G-16`/`G-17` de `G-20` e payloads `H`). `LSIM-02` fechou em 2026-11-23 por resposta explícita do
dono (`Q-SIM-2` = A): cada fórmula carrega `formula_version` próprio, registrado na spec e no cabeçalho
do fixture junto do número de `content_version` usado. `LSIM-03` fechou na mesma data (`Q-SIM-3` = A):
fixtures JSON versionadas em `tests/fixtures/sim/<formula>.json`, com entrada, saída esperada e
identificador da versão de fórmula; implementadas para `damage`, `accuracy`, `drop`, `economy` e
`movement` (8 + 7 + 9 + 7 + 8 = 39 vetores, `V`, 2026-12-17) e carregadas pelo alvo `contrato` via
`tests/comum/mod.rs`. `LSIM-01` (lista de fórmulas) fechou em
2026-11-23: fatia vertical com vetor por fórmula — dano físico, chance de acerto, drop, uma fórmula de
economia e o deslocamento puro do passo 6. `LSIM-04` (aritmética) fechou na mesma data: aritmética
inteira na unidade do domínio, percentual em bps, sem escala global (a 1/1000 foi dispensada por falta
de consumidor no schema) e arredondamento meio-para-longe-do-zero uma vez por fórmula, `f64` só em
exibição. As decisões estão em `docs/proposta-decisoes-sim.md` §4.

**Implementação de 2026-12-07; `S0`–`S5` concluídas (`V`, 2026-12-17).** `damage`, `accuracy`, `drop`,
`economy` e `movement` têm fórmula de produção, `FORMULA_VERSION: u32` próprio e fixture em
`crates/wyd-sim/tests/fixtures/sim/`, carregada pelo alvo `tests/contrato/fixtures.rs` — `cargo test
-p wyd-sim --all-targets` soma 70 testes verdes (34 lib, 4 aplicação, 1 cenário, 30 contrato, 1
propriedade). A `S3` devolveu `economy` e `movement` com `LSIM-08`/`LSIM-09` fechadas e adicionou os
casos de uso `aplicacao/{resolver_drop,calcular_progressao}.rs`; a `S4` separou o cenário em
`cenario/{entrada,execucao,relatorio}` e adicionou `tests/cenario/paridade.rs` com fixture versionada;
a `S5` adicionou `tests/qualidade/guardas.rs` + `tests/qualidade/guardas/regras.rs` (IO/dependências em
`src/` e teto de 300 em `src/` e `tests/`, rejeição determinística por nome). O drop implementado é a
regra do **7662** (divisor, `roll % divisor == 0`), não a variante de 1..1.000.000 por item que o
módulo do `acervo de referência do jogo` adotava citando a mesma seção. `LSIM-10` foi revista em
2026-12-31: o cálculo oficial do divisor (`divisor_efetivo`, escala por nível, bônus do matador e
`Rsv & 4`, de `MobKilled.cpp:2758-2887`) mora em `dominio/drop.rs`. `LSIM-08` segue com parâmetro
provisório e a calibrar; `LSIM-09` foi fechada em 2026-12-17 com a expressão A adotada pelo dono.

## 6. Verificação para sair do papel

1. ~~Primeira fórmula escrita com exemplo numérico e origem citada~~ — **cumprido em 2026-12-07** para
dano, acerto e drop e em **2026-12-17 (`S3`)** para economia e movimento, com vetor em
`tests/fixtures/sim/` (39 vetores no total) e fixture carregada pelo alvo de teste.
2. `LSIM-04` decidida em 2026-11-23: aritmética inteira, percentual em bps, sem escala global, e
   `f64` só em exibição (`docs/proposta-decisoes-sim.md` §4).
3. `RF-SIM` numerados com vetor de prova por requisito.
4. Árvore de `src/` e `tests/` planejada; nenhum teste com `sleep` ou relógio real.
5. Nenhum número de balanceamento inventado: valor sem fonte é `H` com lacuna.

## 7. Próximas páginas
**Sem arquivo no repositório:** `docs/guia-teste/vetores-deterministicos.md` — caminho planejado (ou nome de referência citado como referência); nenhum desses arquivos está versionado hoje.

`docs/arquitetura/fronteira.md`, `docs/specs/formulas/` (uma página por família de cálculo),
`docs/guia-teste/vetores-deterministicos.md` e `docs/roadmap/` com DoD.
