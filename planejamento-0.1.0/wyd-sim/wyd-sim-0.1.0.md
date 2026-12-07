# wyd-sim 0.1.0 — abertura do planejamento

> Pergunta: "que cálculo o `wyd-sim` entrega, com que garantia de determinismo e o que falta para começar o código?"
> Público: Produto, arquitetura, QA e equipe do `wyd-sim`
> Dono: equipe do `wyd-sim`
> Base: `wyd-protocol-0.1.0.md` §1.2; `wyd-ops/proposta-versoes-e-cobertura-funcional.md` §7.2; `AGENTS.md` §6
> Revisado em: 2026-11-29
>
> Estado do conjunto: [`status-planejamento.md`](../status-planejamento.md) · decisões do dono:
> [`pauta-de-decisoes-pendentes.md`](../wyd-ops/docs/pauta-de-decisoes-pendentes.md) · inventário de
> issues: [`github-mapping.md`](../wyd-ops/docs/github-mapping.md) · lacunas: [`lacunas.md`](lacunas.md)
> (`V`, 2026-11-29).

**Estado:** proposto (2026-11-22). Abertura inicial: fronteira, contratos e lacunas nomeadas.
**Nenhum código de domínio**: o crate é esqueleto (`Cargo.toml`, `src/lib.rs` e nove módulos reservados).
Nenhuma fórmula escrita; os **7 `RF-SIM` + 6 `RNF-SIM`** estão em `docs/specs/requisitos.md` e o roadmap tem
DoD por fatia desde 2026-11-25 (`V`, 2026-11-29), com as 4 issues do sistema abertas (`gh issue list --label area/wyd-sim --state all`, 2026-11-29: 4 abertas, 0 fechadas). Este sistema
existe para que a regra de jogo não seja inventada por estimativa.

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
| M4 | prova de determinismo | sim → QA | fixtures JSON versionadas com entrada, saída esperada e identificador da versão de fórmula | reprova quando diverge | QA + `wyd-sim` | **decidido** `LSIM-03` (`Q-SIM-3` = A, 2026-11-23); fixture não implementada |

**Organização (D-04 = A): fechada em 2026-11-25.** A auditoria (`wyd-ops/auditoria-de-organizacao.md`) listava para este sistema: árvore de `src/`/`tests/` ausente, `RF-SIM` não numerados, plano de teste próprio ausente, roadmap parcial. Fechado em 2026-11-25 com `src/.gitkeep` + `tests/.gitkeep`, `docs/arquitetura/componentes.md`, `docs/planos/plano-de-testes.md`, `docs/specs/requisitos.md` (7 `RF-SIM` + 6 `RNF-SIM`) e `docs/roadmap/` (index.md + roadmap.md com DoD por fatia). `LSIM-01`–`LSIM-04` fechadas; implementação e fixtures pendentes.

## 4. Estado medido (`V`, 2026-11-22; páginas recontadas em 2026-11-29)

| Medida | Valor | Comando |
|---|---:|---|
| Páginas de planejamento | 12 | `find planejamento-0.1.0/wyd-sim -name '*.md'` (2026-11-29) |
| Arquivos de código | 11 | `find crates/wyd-sim -type f` sem `target/` (2026-11-29): `Cargo.toml`, `Cargo.lock`, `src/lib.rs` e 9 módulos reservados |
| Fórmulas documentadas com exemplo | 0 | esta abertura não escreve fórmula |
| Issues no GitHub | 4 abertas | `gh issue list --label area/wyd-sim --state all`, 2026-11-29 (4 abertas, 0 fechadas) |

## 5. O que falta

`lacunas.md`: as quatro de projeto fecharam, e `LSIM-05`–`LSIM-07` abriram em 2026-12-05 para as áreas `G-16`, `G-17` e `G-20` (forja, gema/refino e RNG de paridade), todas **bloqueadas** em decisão do dono. `LSIM-02` fechou em 2026-11-23 por resposta explícita do
dono (`Q-SIM-2` = A): cada fórmula carrega `formula_version` próprio, registrado na spec e no cabeçalho
do fixture junto do número de `content_version` usado. `LSIM-03` fechou na mesma data (`Q-SIM-3` = A):
fixtures JSON versionadas em `tests/fixtures/sim/<formula>.json`, com entrada, saída esperada e
identificador da versão de fórmula (os arquivos ainda não existem). `LSIM-01` (lista de fórmulas) fechou em
2026-11-23: fatia vertical com vetor por fórmula — dano físico, chance de acerto, drop, uma fórmula de
economia e o deslocamento puro do passo 6. `LSIM-04` (aritmética) fechou na mesma data: aritmética
inteira na unidade do domínio, percentual em bps, sem escala global (a 1/1000 foi dispensada por falta
de consumidor no schema) e arredondamento meio-para-longe-do-zero uma vez por fórmula, `f64` só em
exibição. As decisões estão em `docs/proposta-decisoes-sim.md` §4.

## 6. Gate para sair do papel

1. Primeira fórmula escrita **com exemplo numérico** e origem do coeficiente citada — a lista está
decidida (`LSIM-01`), o formato/local do vetor está decidido (`LSIM-03`, `Q-SIM-3` = A) e a versão do
cabeçalho também (`LSIM-02`, `Q-SIM-2` = A); faltam escrever a fórmula, os valores do vetor e a fixture
versionada.
2. `LSIM-04` decidida em 2026-11-23: aritmética inteira, percentual em bps, sem escala global, e
   `f64` só em exibição (`docs/proposta-decisoes-sim.md` §4).
3. `RF-SIM` numerados com vetor de prova por requisito.
4. Árvore de `src/` e `tests/` planejada; nenhum teste com `sleep` ou relógio real.
5. Nenhum número de balanceamento inventado: valor sem fonte é `H` com lacuna.

## 7. Próximas páginas
**Sem arquivo no repositório:** `docs/guia-teste/vetores-deterministicos.md` — caminho planejado (ou nome do legado citado como referência); nenhum desses arquivos está versionado hoje.

`docs/arquitetura/fronteira.md`, `docs/specs/formulas/` (uma página por família de cálculo),
`docs/guia-teste/vetores-deterministicos.md` e `docs/roadmap/` com DoD.
