# `planejamento-0.1.0/` — índice mestre

> Pergunta: "onde eu entro nesta pasta, qual é a fonte de 2026-12-14, o que é dono de quê e o que saiu
> na limpeza?"
> Público: donos de sistema, arquitetura, desenvolvimento, QA e agentes
> Dono: arquitetura (este índice); o estado de cada sistema tem o dono citado
> Base: `AGENTS.md`; [`GAP_INVENTORY.md`](GAP_INVENTORY.md); [`checklist-aceite-donos.md`](checklist-aceite-donos.md)
> Revisado em: 2026-12-14

**Estado:** aceito (2026-12-14). Este arquivo é o ponto de entrada da pasta. Ele não repete contagem
nem decisão: aponta o dono de cada uma.

## 1. A fonte de 2026-12-14 (17 arquivos)

O planejamento vigente é este conjunto. Fora dele, a pasta tem registro datado, `lacunas.md` e o que
foi atualizado depois de 2026-12-01.

| # | Arquivo | O que decide |
|---:|---|---|
| 1 | [`wyd-admin/docs/planos/reorganizacao-em-camadas.md`](wyd-admin/docs/planos/reorganizacao-em-camadas.md) | camadas, fases e critério de saída do `wyd-admin` |
| 2 | [`wyd-bots/docs/planos/reorganizacao-em-camadas.md`](wyd-bots/docs/planos/reorganizacao-em-camadas.md) | camadas, fases e critério de saída do `wyd-bots` |
| 3 | [`wyd-core/docs/planos/reorganizacao-em-camadas.md`](wyd-core/docs/planos/reorganizacao-em-camadas.md) | camadas, fases e critério de saída do `wyd-core` |
| 4 | [`wyd-launcher/docs/planos/reorganizacao-em-camadas.md`](wyd-launcher/docs/planos/reorganizacao-em-camadas.md) | camadas, fases e critério de saída do `wyd-launcher` |
| 5 | [`wyd-launcher/docs/planos/reorganizacao-da-ui-em-camadas.md`](wyd-launcher/docs/planos/reorganizacao-da-ui-em-camadas.md) | camadas da UI do launcher (`wyd-launcher-ui`) |
| 6 | [`wyd-net/docs/planos/reorganizacao-em-camadas.md`](wyd-net/docs/planos/reorganizacao-em-camadas.md) | camadas, fases e critério de saída do `wyd-net` |
| 7 | [`wyd-ops/docs/planos/reorganizacao-de-skills.md`](wyd-ops/docs/planos/reorganizacao-de-skills.md) | organização das skills do agente |
| 8 | [`wyd-portal/docs/planos/reorganizacao-em-camadas.md`](wyd-portal/docs/planos/reorganizacao-em-camadas.md) | camadas, fases e critério de saída do `wyd-portal` (plano aceito) |
| 9 | [`wyd-protocol/docs/planos/reorganizacao-em-camadas.md`](wyd-protocol/docs/planos/reorganizacao-em-camadas.md) | camadas, fases `P0`–`P5` e critério de saída do `wyd-protocol` |
| 10 | [`wyd-server/docs/planos/reorganizacao-em-camadas.md`](wyd-server/docs/planos/reorganizacao-em-camadas.md) | camadas, fases e critério de saída do `wyd-server` |
| 11 | [`wyd-sim/docs/planos/reorganizacao-em-camadas.md`](wyd-sim/docs/planos/reorganizacao-em-camadas.md) | camadas, fases e critério de saída do `wyd-sim` |
| 12 | [`wyd-db/docs/planos/proposta-reorganizacao-em-camadas.md`](wyd-db/docs/planos/proposta-reorganizacao-em-camadas.md) | domínio, porta, aplicação e adaptador do banco |
| 13 | [`wyd-db/docs/planos/proposta-auditoria-do-banco.md`](wyd-db/docs/planos/proposta-auditoria-do-banco.md) | série nova, integridade e segurança do banco |
| 14 | [`wyd-db/docs/planos/plano-seeds-dev.md`](wyd-db/docs/planos/plano-seeds-dev.md) | dado de desenvolvimento dos seeds |
| 15 | [`GAP_INVENTORY.md`](GAP_INVENTORY.md) | gap, pendência e contagem medidos em 2026-12-14 |
| 16 | [`checklist-aceite-donos.md`](checklist-aceite-donos.md) | aceite documental dos oito planos e as 25 decisões de 2026-12-14 |
| 17 | [`wyd/README.md`](wyd/README.md) | manual de domínio do jogo (29 páginas em `wyd/`) |

Leitura derivada, sem ser segundo dono: [`revisao-dos-oito-planos.md`](revisao-dos-oito-planos.md),
[`matriz-de-contratos-entre-os-oito-planos.md`](matriz-de-contratos-entre-os-oito-planos.md),
[`decisoes-de-aceite-dos-oito-planos.md`](decisoes-de-aceite-dos-oito-planos.md),
[`escopo-da-0-1-0-nos-oito-planos.md`](escopo-da-0-1-0-nos-oito-planos.md) e
[`medicao-de-cobertura-dos-oito.md`](medicao-de-cobertura-dos-oito.md): auditoria dos planos da tabela.

### 1.1 Ordem de leitura

| Se você quer… | Abra |
|---|---|
| o que está pendente e a contagem medida | [`GAP_INVENTORY.md`](GAP_INVENTORY.md) |
| o estado do projeto inteiro, com o que falta | [`status-planejamento.md`](status-planejamento.md) |
| o panorama, as fases e o critério de saída da `0.1.0` | [`wyd-0.1.0.md`](wyd-0.1.0.md) |
| a rodada de aceite dos oito planos | [`checklist-aceite-donos.md`](checklist-aceite-donos.md) |
| o manual de domínio do jogo (classes, itens, refino, guerras…) | [`wyd/README.md`](wyd/README.md) |
| o plano de um sistema | [`wyd-core/docs/planos/reorganizacao-em-camadas.md`](wyd-core/docs/planos/reorganizacao-em-camadas.md) e os demais da tabela §1 |
| o histórico do que foi apagado | [`LIMPEZA-2026-12-14.md`](LIMPEZA-2026-12-14.md) |

## 2. O que cada pasta é

| Pasta | O que é | Ponto de entrada |
|---|---|---|
| `wyd/` | **manual de domínio** do WYD2: o que cada sistema do jogo é e o que o servidor deve implementar | `wyd/README.md` |
| `wyd-db/` | banco: série de migrations, catálogo de 109 tabelas, dicionário de dados | `wyd-db/wyd-db-0.1.0.md` |
| `wyd-admin/` | API administrativa e gateway do portal | `wyd-admin/wyd-admin-0.1.0.md` |
| `wyd-portal/` | site Next.js do jogador | `wyd-portal/wyd-portal-0.1.0.md` |
| `wyd-protocol/` | codec, opcodes e payloads do fio | `wyd-protocol/wyd-protocol-0.1.0.md` |
| `wyd-net/` | transporte Tokio, sessão e limites | `wyd-net/wyd-net-0.1.0.md` |
| `wyd-core/` | tick/ECS, cena, combate, classes, IA, skills, quests | `wyd-core/wyd-core-0.1.0.md` |
| `wyd-sim/` | fórmulas puras: dano, acerto, drop, economia, progressão | `wyd-sim/wyd-sim-0.1.0.md` |
| `wyd-server/` | processo de jogo: `/health`, `/ready`, ECAP, peer A1 | `wyd-server/wyd-server-0.1.0.md` |
| `wyd-bots/` | QA de processo, carga e convivência | `wyd-bots/wyd-bots-0.1.0.md` |
| `wyd-launcher/` | launcher Tauri: manifesto, patch, `serverlist.bin`, `Config.bin` | `wyd-launcher/wyd-launcher-0.1.0.md` |
| `wyd-client/` | medição e captura do cliente real | `wyd-client/wyd-client-0.1.0.md` |
| `wyd-docs/` | publicação do site (Zensical) | `GAP_INVENTORY.md` |
| `wyd-ops/` | CI, GitHub, imagens e operação | `wyd-ops/wyd-ops-0.1.0.md` |

Cada pasta de sistema tem dashboard `<sistema>-0.1.0.md`, `lacunas.md`, `docs/planos/`, `docs/specs/`
e `docs/arquitetura/`. A pasta `docs/roadmap/` **não existe mais** (§4).

## 3. Onde mora cada verdade

| Assunto | Dono | Os outros |
|---|---|---|
| escopo e alvo da versão | [`wyd-0.1.0.md`](wyd-0.1.0.md) §4 | citam |
| gap, pendência e contagem medida | [`GAP_INVENTORY.md`](GAP_INVENTORY.md) | citam |
| plano de camadas e fase de cada sistema | o `reorganizacao-em-camadas.md` do sistema (§1) | citam |
| aceite dos oito planos e as 25 decisões | [`checklist-aceite-donos.md`](checklist-aceite-donos.md) | citam |
| ordem de produção e fase do projeto | `wyd-ops/docs/planos/planejamento-do-projeto.md` | citam |
| domínio do jogo (classes, itens, economia…) | `wyd/` | citam |
| lacuna, dono e prazo | `<sistema>/lacunas.md` §1 | citam |
| decisão estrutural | `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md` | citam |
| série de migrations e catálogo | `crates/wyd-db/migrations/` e `wyd-db/ddl-confirmado.md` | citam |
| formato do fio | `crates/wyd-protocol/` e o plano do sistema | citam |
| organização de pastas | `wyd-docs/docs/sistemas/wyd-ops/estrutura-de-pastas-e-modulos.md` | citam |
| CI e imagem | `wyd-docs/docs/sistemas/wyd-ops/devops/index.md` | citam |
| documentação publicada de um sistema | `wyd-docs/docs/sistemas/<sistema>/` | citam |
| trabalho fatiado por issue | o GitHub (#82–#121 no `wyd-db`, `#129`–`#189` e `#230` nas fatias) | citam |

Regra de ouro: **um fato, um dono.** Se dois arquivos podem divergir sobre o mesmo número, um está
errado por construção (`AGENTS.md` §5.5).

## 4. O que saiu na limpeza de 2026-12-14

O registro completo, com a lista de cada arquivo, está em
[`LIMPEZA-2026-12-14.md`](LIMPEZA-2026-12-14.md). O resumo:

| § | O que saiu |
|---|---|
| §8.10 | o **gate de documentação** inteiro (`wyd-ops/src/wyd_ops/gate/`, testes e docs), por `ADR-OPS-0023`; a verificação de documento passou a ser `make doc-build` (Zensical `--strict`) |
| §8.11–§8.19 | poda sistema por sistema: `wyd-admin`, `wyd-bots`, `wyd-net`, `wyd-sim`, `wyd-server`, `wyd-docs`, `wyd-launcher`, `wyd-protocol`, `wyd-portal` |
| §8.20 | `wyd-client`: 6 páginas de roadmap, `metricas.md` e `plano-de-testes.md` |
| §8.21 | `docs/roadmap/` de `wyd-db`, `wyd-ops` e `wyd-core`; citações a fatias e a páginas apagadas trocadas pelo dono novo; citações de gate nos 17 arquivos trocadas por `make doc-build` |

Critério da poda: fica o que descreve 2026-12-14 ou foi atualizado depois de 2026-12-01; sai roadmap
de fatia entregue, métrica de novembro e plano que descrevia ferramenta ou árvore que não existe.

O que isso muda para quem lê:

1. **Não existe mais página de fatia nem de roadmap por sistema.** O trabalho fatiado está nas issues
   do GitHub; a ordem e o critério de saída estão no plano de camadas do sistema (§1).
2. **Não existe mais página de código para cada arquivo-fonte do `wyd-db`.** A árvore real é
   `crates/wyd-db/src/`; a responsabilidade das camadas é da
   [`proposta-reorganizacao-em-camadas.md`](wyd-db/docs/planos/proposta-reorganizacao-em-camadas.md).
3. **Não existe gate de documentação.** `make doc-build` monta e valida o site; link quebrado e
   âncora inexistente reprovam o build.
4. **Log de pesquisa datado não fica na pasta.** O manual de domínio, em `wyd/`, guarda a conclusão.
5. **Existe uma árvore só de documentação publicada:** `wyd-docs/docs/sistemas/` (§5).

## 5. Árvore única da documentação (`V`, 2026-12-14)

A documentação de cada sistema vive em **uma** árvore: `wyd-docs/docs/sistemas/<sistema>/`. Ela é a
fonte; o `planejamento-0.1.0/<sistema>/docs/` guarda só o que **não** é publicado — plano, proposta,
dashboard e `lacunas.md`.

| Evidência | O que prova |
|---|---|
| `wyd-docs/zensical.toml`: `docs_dir = "docs"`, `edit_uri = "edit/develop/wyd-docs/docs/"`, `strict = true` | o gerador lê só `wyd-docs/docs`; link quebrado reprova o build |
| `Makefile`: `doc-build` = `zensical build --clean --strict` em `wyd-docs/` | a verificação de documento é nativa do Zensical |
| `AGENTS.md` §5.3: o índice de ADR aceito está em `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md` | ADR é publicado, não é cópia de planejamento |
| nenhum gerador copia `planejamento-0.1.0/*/docs/` para o site | a árvore de planejamento não é gerada nem publicada |

Consequência prática: página publicada nasce e morre em `wyd-docs/docs/sistemas/`. O planejamento
aponta para ela, não a reproduz. O relatório da reorganização está em
[`LIMPEZA-2026-12-14.md`](LIMPEZA-2026-12-14.md) §6.

## 6. Regras de escrita

Formato de página, marcação de evidência (`V`, `H`, `P`) e o que reprova uma página estão em
`wyd-docs/docs/sistemas/wyd-db/convencoes.md`. As invariantes do repositório estão em `AGENTS.md` §5.
Este índice não repete nenhum dos dois.
