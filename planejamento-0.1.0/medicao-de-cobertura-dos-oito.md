# Medição da cobertura dos oito planos

> Pergunta: "com que ferramenta, comando e recorte cada meta de cobertura dos oito planos é medida, e o que fica fora da conta?"
> Público: donos dos oito sistemas, QA e quem mexe no CI
> Dono: arquitetura (método) — a meta de cada crate é do plano do sistema; o piso do CI é de `wyd-ops`
> Base: [`_cobertura.yml`](../.github/workflows/_cobertura.yml); §6 de cada um dos oito planos; [`estrategia-de-testes.md`](wyd-ops/docs/planos/estrategia-de-testes.md); [matriz de contratos](matriz-de-contratos-entre-os-oito-planos.md) (contrato 11)
> Revisado em: 2026-12-19

**Estado:** proposta (2026-12-14); remedição local registrada em 2026-12-19 sem alterar o CI (§2).
Documento de método: em 2026-12-14 nada foi executado, nenhum número foi medido e o CI não foi
alterado; os valores daquela rodada vêm da leitura do workflow e dos planos, não de um run de CI.

## 1. Regra comum

Todos os oito crates usam a mesma ferramenta: `cargo-llvm-cov` sobre `llvm-tools-preview`.

| Item | Valor |
|---|---|
| ferramenta | `cargo-llvm-cov`, instalada com `taiki-e/install-action` |
| pré-requisito | `rustup component add llvm-tools-preview` |
| job | `.github/workflows/_cobertura.yml`, job `crates`, uma entrada da matriz por crate |
| check no PR | `cobertura / <crate>` |
| comando | `cargo llvm-cov -p <crate> <recorte> --summary-only <piso>` |
| saída | `coverage-summary.txt` e `lcov.info`, artefato `cobertura-<crate>`, 7 dias |
| piso | `--fail-under-lines 85` nas seis entradas de hoje |
| comando local | `cargo llvm-cov -p <crate> --summary-only --fail-under-lines <piso>` |

O número publicado é **linha executada sobre linha instrumentada** no recorte. Ele não diz que a
regra de jogo funciona: a §4 cobre o que a linha não prova.

## 2. Meta do plano, piso do CI e estado

| Crate | Meta do plano (§6) | Piso do CI hoje | Estado |
|---|---|---|---|
| `wyd-core` | 85% linha, 80% ramo | 85% linha | linha bate; ramo sem passo |
| `wyd-net` | 85% linha, 80% ramo | 85% linha | linha bate; ramo sem passo |
| `wyd-protocol` | 85% linha no manual, 100% dos opcodes | **sem entrada** | não medido; `Q7` cria a entrada com o gerado fora |
| `wyd-server` | 85% linha, 80% ramo | 85% linha | linha bate; ramo sem passo |
| `wyd-sim` | **90%** linha, 85% ramo | 85% linha | CI fica 5 pontos abaixo da meta; `Q5` manda subir o piso para 90% |
| `wyd-bots` | **80%** linha, 75% ramo | 85% linha | CI exige 5 pontos acima da meta; `Q6` manda descer o piso para 80% |
| `wyd-launcher` | 85% linha, 85% ramo | 85% linha | linha bate; medição local de 2026-12-19: 92,19% de linha (2574 linhas, 201 perdidas), 93,70% funções e 92,65% regiões; ramo sem passo |
| `wyd-launcher-ui` | 70% linha | **sem entrada** | medição local de 2026-12-19: 93,96% de linha no recorte sem WebView (estado, comandos e erro; 280/298), acima da meta, e 75,47% no `src/` inteiro (320/424); `Q8` ainda cria a entrada no CI |

O piso de 85% é um só para os seis crates. Nenhuma entrada aplica piso de ramo, porque
`--fail-under-lines` só olha linha. As metas de ramo existem nos planos e não têm passo que as
verifique.

## 3. Recorte de cada crate

| Crate | Entra na conta | Fica fora | Por quê |
|---|---|---|---|
| `wyd-core` | `src/` inteiro, `--all-targets` | nada declarado | o recorte atual não exclui `tests/` nem binário; não há `bin/` hoje |
| `wyd-net` | `src/` inteiro, `--all-targets` | nada declarado | idem; o crate não tem binário |
| `wyd-protocol` | `src/` escrito à mão | `src/gerado/` (tabelas geradas; `opcodes.rs` com 1.488 linhas) | tabela gerada não recebe edição manual; `--ignore-filename-regex 'gerado'` é o comando do plano; a `P4` isolou o caminho em 2026-12-17 e a `P5` adicionou a guarda de IO/dependências e de 300 linhas com `src/gerado/` dispensado |
| `wyd-server` | `src/` sem `bin/`, `main.rs` e `bootstrap/` | composition root | o bootstrap é provado por processo (e2e), não por linha |
| `wyd-sim` | `src/` inteiro, `--all-targets` | nada declarado | crate puro; as fixtures são `.json` e não entram como código |
| `wyd-bots` | `src/` sem `bin/` e `main.rs` | composition root | o binário de carga é provado por execução |
| `wyd-launcher` | `src/` sem `src/bin/` | `wyd-manifest-sign` | ferramenta de release, provada por processo em `tests/assinador.rs` |
| `wyd-launcher-ui` | estado, comandos e erro sem WebView | página estática e WebView | a janela tem smoke Windows e checklist manual, não linha |

**Regra do `tests/`.** O código de teste é o instrumento, não o produto: ele não deve inflar o
denominador. Hoje `tests/` sai da conta só no `wyd-db`, que aplica a regex no passo do relatório. Em
`core`, `net` e `sim` o recorte é `--all-targets` sem exclusão, então arquivo de teste entra no
número. O mesmo vale para `bots` e `server`, que excluem só `bin` e `main`. `Q10` = A tira `tests/` da
conta em `core`, `net` e `sim`; `bots` e `server` não foram cobertos por essa resposta.

**Regra do filtro.** Com `--no-report`, o `cargo llvm-cov` descarta `--ignore-filename-regex` e só
avisa. Por isso o `wyd-db` filtra no passo do relatório. Quem usar `--no-report` em outro crate
precisa do mesmo cuidado; com `--summary-only` o filtro funciona na coleta.

## 4. Cobertura que não é linha

Estas metas não se medem por percentual. Cada uma tem prova própria e a linha não a substitui.

| Alvo | Crate | Como se prova |
|---|---|---|
| 100% dos sistemas do tick | `wyd-core` | um teste por sistema, com ordem e erro; conferido por lista, não por % |
| 100% dos opcodes públicos | `wyd-protocol` | caso de sucesso, recusa e limite por opcode, na tabela escrita à mão |
| 100% das funções públicas de política | `wyd-net` | sessão, taxa, fila e reconexão, uma por teste |
| 100% das rotas e sondas | `wyd-server` | health, ready, serv00, controle e métricas, com caso 200 e caso de erro |
| 100% dos vetores de contrato | `wyd-sim` | `tests/contrato/fixtures.rs` lê `tests/fixtures/sim/*.json`: 8 de dano, 7 de acerto, 9 de drop, 7 de economia e 8 de movimento (39 no total; `V`, 2026-12-17) |
| 100% dos cenários acordados | `wyd-bots` | um cenário por linha da lista acordada, com resultado, recusa e relatório |
| 100% dos caminhos de assinatura, hash e patch | `wyd-launcher` | teste de recusa por caminho |
| 100% das transições e comandos | `wyd-launcher-ui` | transição e comando, cada um com caso válido e recusa |

A meta de 90% do `wyd-sim` tem uma segunda leitura: o plano pede meta **por fórmula e por vetor**, e
não só por linha. A linha do crate pode subir com teste de cenário sem cobrir a fórmula nova.

## 5. Divergências entre plano e CI

| # | Divergência | Efeito | Decisão do dono (2026-12-14) | Correção na fase `0` |
|---|---|---|---|---|
| D1 | `wyd-sim` meta 90, piso 85 | o CI aprova 85 e o plano pede 90 | **A** — piso sobe para 90 (`Q5`) | `S1`: piso da entrada em 90 |
| D2 | `wyd-bots` meta 80, piso 85 | o CI exige mais do que a meta | **A** — piso desce para 80 (`Q6`) | `B4`: piso da entrada em 80 |
| D3 | `wyd-protocol` sem entrada | a meta de 85% não é medida em lugar nenhum | **A** — entrada com o gerado fora (`Q7`) | `P0`: `--ignore-filename-regex 'gerado'` (caminho isolado na `P4`) |
| D4 | `wyd-launcher-ui` sem entrada | a meta de 70% não é medida no CI (medição local de 2026-12-19: 93,96% no recorte sem WebView) | **A** — entrada sem WebView (`Q8`) | `U0`: entrada com estado, comando e erro |
| D5 | ramo sem passo em seis crates | 80/85/75% de ramo não são verificados | **A** — piso lido do `lcov.info` (`Q9`) | passo novo no CI de cada crate, lendo `BRF`/`BRH` |
| D6 | `tests/` dentro da conta em `core`, `net`, `sim` | teste novo pode "subir" a cobertura | **A** — `tests/` fora (`Q10`) | regex de `tests/` no relatório dos três crates |

As seis decisões foram tomadas em 2026-12-14 e estão na §3.2 do
[`checklist`](checklist-aceite-donos.md). Nenhuma correção foi aplicada ainda: D1–D6 são ajuste de CI,
não de código de produção, e cada uma pertence à fase `0` do sistema citado. Não há divergência
silenciosa: cada número do plano tem uma decisão registrada.

## 6. Ordem de ajuste

1. D3 e D4 primeiro: sem entrada, o crate não tem número nenhum.
2. D5 depois: sem piso de ramo, as metas de ramo dos planos são texto.
3. D1, D2 e D6 por último: são acertos de recorte e de piso, com o `wyd-ops`.

Enquanto isso, a fase `0` do sistema pode rodar: a fase 0 mede, e a divergência é o que ela encontra.

## 7. O que esta página não prova

- Nenhum `cargo llvm-cov` rodou nesta rodada. Os pisos vêm do workflow, não de um run.
- As metas vêm da §6 de cada plano; se o plano mudar a meta, esta página precisa mudar junto.
- O recorte descrito é o do arquivo em 2026-12-14. Mudança em `_cobertura.yml` exige reconferir a §3.
- Cobertura de linha não prova capacidade. A §4 lista o que a linha não cobre; o resto está nas
  fases de cada plano e no CI.
