# Status do planejamento — WYD 0.1.0

> **Marco atual:** `0.1.0` (stage 0). **Alvo:** `1.0.0`.
>
> **Escopo do marco (2026-12-06):** produção, VPS, contrato, backup e deploy de produção ficam
> **fora** da `0.1.0`; o `ADR-OPS-0002` vale a partir da `1.1.0`.

> Pergunta: "o que está feito, parcial ou faltando no planejamento do projeto e o que depende do usuário?"
> Público: Produto, arquitetura, desenvolvimento e agentes
> Dono: arquitetura (consolidação) — cada item tem dono próprio citado
> Base: missão "Fechar todo o planejamento do projeto"; `AGENTS.md`; `planejamento-0.1.0/wyd-ops/auditoria-de-organizacao.md`
> Revisado em: 2026-12-04

**Estado:** **parcial** (2026-11-26; medições de código, GitHub e testes atualizadas em 2026-12-04). Relatório consolidado do planejamento; não substitui os documentos donos. O planejamento **não está fechado**: os itens de código/testes da §2 seguem `Parcial`, um é `Contínuo` e um é `N/A`; o mapeamento do GitHub e a verificação automatizada de skills fecharam em 2026-11-26 (§14). O que falta deixou de ser pergunta de desenho: é prova externa, release ou decisão de dono. A lista está na §9.

## 1. Legenda

- **Feito** — artefato existe, gate verde, dono definido.
- **Parcial** — existe mas falta fechamento (captura, medição, aprovação).
- **Faltando** — não existe; ação necessária.
- **N/A** — não se aplica ao estado atual.

## 2. Checklist da missão

| # | Item da missão | Estado | Evidência |
|---|---|---|---|
| 1 | Análise dos achados da revisão anterior | Feito | gate verde (`censos: medidas e citações coincidem`); contagens no dono único, `wyd-docs/wyd-docs-0.1.0.md` §9.1, conferidas pelo gate |
| 2 | Planejar todos os gaps | Feito | `lacunas.md` por sistema; `wyd-ops/auditoria-de-organizacao.md` |
| 3 | Estrutura de pastas com `.gitkeep` (todo o projeto) | Feito | `planejamento-0.1.0/*/src/.gitkeep`, `*/tests/.gitkeep` (12 sistemas); `crates/*/` (`.gitkeep`); `wyd-client/files/` (ignorado); `.agents/prompts/` e `.agents/skills/` (as do `wyd-db` migraram para cá); mapa em `wyd-ops/docs/estrutura-de-pastas-e-modulos.md` |
| 4 | Documentação detalhada por módulo | Feito | `docs/arquitetura/componentes.md` em 12 sistemas (o `wyd-db` usa `componentes-c4.md`) + `docs/modulos.md` em 6 sistemas; os 7 restantes usam `componentes.md` como documento de módulo, sem duplicar `modulos.md` |
| 5 | Docs organizados, limpos, padronizados, sem redundância | Feito | gate valida links/âncoras/censos; o gate de links (`wyd-ops/src/wyd_ops/gate/checks/links.py`) confere link, âncora e navegação lateral das **305 páginas montadas**; não publica razão de alcançáveis, então esta célula não afirma percentual; índice local de ADR alinhado ao estado `aceito` |
| 6 | Projeto organizado e mapeado no GitHub | Feito | `.github/ISSUE_TEMPLATE/*`, `pull_request_template.md`, workflows; **122 issues mapeadas** (40 `WYDDB` + 62 fatias + 10 lacunas + 10 `ADM`) e **121 itens** no board `WYD 1.0.0` nº 10, com a #230 fora (`github-mapping.md` §7, 2026-11-29); em **2026-12-04** a API conta **16 abertas** — 3 com `estado/bloqueada`, 11 com `estado/aceita` e 2 com `estado/proposta` (`gh issue list`, 2026-12-04) —, depois dos PRs #335, #336, #341 e #361 e do fecho da #199; as 10 `ADM` #208–#217, as fatias de jogo do #335 e as 11 do portal do #336 estão fechadas; prova na §14; o board é a medição de 2026-11-29, não reconferida |
| 7 | Padronização de issues (incl. skills a carregar) | Feito | `skill_principal` obrigatória em lista fechada de 19 skills nos 4 templates; `skills_complementares` opcional na mesma lista; `executar-issue` unifica a implementação e a entrega; a igualdade entre a §3 do template e os formulários é conferida pelo gate `skills` |
| 8 | Uso das skills pelo agente | Feito (processo) | `.agents/skills/` (38: 18 comuns + 20 de sistema) é a fonte única; o cloud guarda só as 12 skills genéricas que não existem no repositório (`ia-e-skills.md` §4.6, 2026-11-29); `ia-e-skills.md` §4 documenta carga, memória e registro; `executar-issue` cobre o ciclo completo |
| 9 | Planejar skills/docs/testes/código/integração/deploy/monitoramento/segurança | Feito | `plano-de-testes.md` nos 13 sistemas e `componentes.md` em 12 (o `wyd-db` usa `componentes-c4.md`); todos os 13 planos declaram CI, cobertura e monitoramento; `wyd-ops` cobre deploy/segurança; `ia-e-skills.md` |
| 10 | Padrões de qualidade de código/testes/boas práticas/docs/segurança/monitoramento/deploy | Feito | documentado em `plano-de-testes.md` de 13 sistemas e `componentes.md` em 12 sistemas (o `wyd-db` usa `componentes-c4.md`); código com comportamento em `wyd-db`, `wyd-launcher`, `wyd-admin`, `wyd-server` (ECAP, peer A1, controle, saúde e sonda UDP), `wyd-net`, `wyd-core`, `wyd-sim`, `wyd-bots` e `wyd-portal` |
| 11 | Todos os testes implementados, documentados e funcionando | Parcial | `wyd-db`: 10 alvos e 97 testes na lib (2026-12-04); `wyd-launcher`: 10 arquivos de teste; `wyd-admin`: **108 na lib + 76 cenários PostgreSQL** em 6 alvos (2026-12-01, cobertura 87,78%); `wyd-server`: 8 arquivos de teste, incluindo controle, ECAP e peer A1; `wyd-net`: 2 arquivos de teste e 19 blocos em `src/`; `wyd-core`: 3 arquivos e 20 blocos; `wyd-sim`: 3 arquivos e 21 blocos, com 3 fixtures JSON (8+7+9 vetores); `wyd-bots`: 2 arquivos e 14 blocos; `wyd-portal`: E2E F1–F11 contra PostgreSQL real; `wyd-client/tools`: 32 testes (31 de unidade + 1 de integração) e 86,41% de linha, no `make` e no CI desde o #341; `wyd-protocol`: 3 alvos e 79 testes (57 lib + 10 golden + 8 hardening + 4 integração), sem handshake provado. Os números são contagem estática de blocos, não relatório de execução; o CI é a prova por crate |
| 12 | SOLID, design patterns, clean code, arquitetura | Parcial | documentado (componentes, contratos); há código com comportamento em `wyd-db`, `wyd-launcher`, `wyd-server`, `wyd-admin`, `wyd-net`, `wyd-core`, `wyd-sim`, `wyd-bots` e `wyd-portal`; `wyd-protocol` tem codec e payloads, mas o fio não foi provado e `EPROD`/produção continuam fora do escopo |
| 13 | Padrões de testes, fixtures, mocks, stubs, CI, cobertura | Parcial (F0+F1) | `plano-de-testes.md` de 13 sistemas; CI de código, banco, docs, portal e imagem implementado, cobertura bloqueante no `wyd-db` (job `coverage-db` desde 2026-12-07, com PostgreSQL e todos os alvos; medido 88,28% em 2026-12-07) e no `wyd-launcher` desde 2026-11-27, com retenção de 7 dias; E2E do portal roda no `portal / F1–F11`, mas E2E de fio e observabilidade de produção continuam na F4 |
| 14 | Boas práticas GitHub Actions, pipelines/workflows complexos, CI/CD, monitoramento | Parcial (F0+F1) | `ci.yml` (matriz por crate, service containers PG17, job `portal / F1–F11`, Buildx/GHCR publicado e actionlint), `pages.yml`, `code-stable.yml` (executado), `images.yml`, `issue-status.yml` e `release.yml`; prova real no PR #205, #335 e #336; Slack e métricas na F4; deploy na F3 |
| 15 | Reuso de código, modularização, desacoplamento, coesão, baixo acoplamento | Feito (planejamento) | documentado em `componentes.md` em 12 sistemas (o `wyd-db` usa `componentes-c4.md`) |
| 16 | Centralização de fixtures, mocks, stubs, dados de teste | Feito (planejamento) | documentado em `plano-de-testes.md` de 13 sistemas |
| 17 | Baixa complexidade, alta legibilidade/manutenibilidade/escalabilidade | Parcial | há código de domínio em `net`, `core`, `sim`, `bots`, `server` e `portal`, com testes por alvo; não existe medição de complexidade, desempenho de jogo ou carga real de fio, então a célula não vira "Feito" |
| 18 | Funcionamento de integrações, skills e recursos Freebuff | N/A | nenhuma integração de código hoje |
| 19 | Organizar arquivos de IA (freebuff, skills, integrações) | Feito | `wyd-ops/docs/arquitetura/ia-e-skills.md` |
| 20 | Sugerir melhorias/otimizações/refatorações/atualizações | Contínuo | seção 6 deste relatório |
| 21 | ADRs para todas as decisões importantes | Feito | cada ADR aceito está listado com estado e data no índice global (`wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md` §2); a contagem e a origem não são repetidas aqui. Índice + template + registro atualizados |
| 22 | Decisões documentadas, justificadas e aprovadas | Feito | 12 decisões respondidas em 2026-11-25; O4/O5 formalizadas em `ADR-OPS-0011`, `ADR-OPS-0007` revisado e `ADR-OPS-0012` criada em 2026-11-26 |
| 23 | Funcionalidades do cliente mapeadas e documentadas | Feito | `wyd-client/docs/specs/mapa-de-funcionalidades.md` + inventário |
| 24 | Sistemas de jogo funcionando (guerras, mobs, …) | N/A (planejamento) | `wyd-core/docs/specs/catalogo-funcional.md` (mapa de fronteira) |
| 25 | Documentação de planejamento organizada, números reais, indexada | Feito | gate verde; montagem e censo conferidos no dono único (`wyd-docs/wyd-docs-0.1.0.md` §9.1); link, âncora e navegação conferidos em todas as páginas montadas |
| 26 | Skills do agente funcionando, documentadas, testadas, aprovadas | Feito | documentadas em `ia-e-skills.md` e no inventário; `test_skill_contract.py` confere a lista do gate, os quatro formulários, o frontmatter de toda skill em disco e a ausência de duplicata; verde em 2026-11-29 |
| 27 | Documentação atualizada, coerente, sem duplicidade/redundância/erros | Feito (gate) | gate de links/âncoras/censos verde; `componentes.md` é o documento de módulo dos sistemas sem `modulos.md`, sem página duplicada |
| 28 | Documentação rigorosamente padronizada | Feito (gate) | cabeçalho de 5 linhas, `Estado` com data, links relativos e ADR local `aceito`; gate reprova link, âncora, navegação e sintaxe |
| 29 | Remover arquivos obsoletos/revisões | Feito | `briefing-de-decisoes-0.1.0.md` removido e suas respostas apontadas para a pauta/lacunas; `wyd-ops/plano-ci-real.md` absorvido por `wyd-ops/docs/devops/index.md` e removido; `deprecated/` e `wyd-docs/.build/` seguem fora do versionamento; links e índices revisados |

## 3. Sistemas — estado do D-04 (organização)

| Sistema | D-04 | Roadmap com DoD | RF/RNF | Lacunas abertas |
|---|---|---|---|---|
| wyd-db | fechado | sim (40 páginas `WYDDB-nnn`) | (piloto) | várias (ver lacunas.md) |
| wyd-admin | fechado | sim (10 fatias entregues, #208–#217) | sim | 0 |
| wyd-portal | fechado | sim (12 fatias; F0–F11) | 33 RF | 0 (`LAC-POR-10` fechada em 2026-12-06) |
| wyd-protocol | fechado | sim (10 fatias; fases) | 6 RF | 2 captura |
| wyd-net | fechado | sim (5 fatias; F0–F4) | 8 RF | 1 medição |
| wyd-core | fechado | sim (5 fatias; F0–F4) | 8 RF | 0 (`G-01`–`G-15` fechadas em 2026-12-06) |
| wyd-server | fechado | sim (4 fatias; F0–F3) | 7 RF | 0 |
| wyd-sim | fechado | sim (4 fatias; F0–F3) | 7 RF | 0 (`G-16`, `G-17`, `G-20` fechadas em 2026-12-06) |
| wyd-launcher | fechado | sim (4 fatias; F0–F3) | 10 RF | 0 (`LLCH-06` fechada em 2026-12-06) |
| wyd-client | fechado | sim (4 fatias; F0–F2) | 7 RF | 1 bloqueada (`LCLI-03`) |
| wyd-bots | fechado | sim (4 fatias; F0–F3) | 6 RF | 0 |
| wyd-docs | fechado | sim (4 fatias; F0–F3) | 7 RF | 0 (14 fechadas) |
| wyd-ops | fechado | sim (6 fatias; F0–F5) | 7 RF | 0 (`OPS-04` fechada em 2026-12-06 — fora de escopo da 0.1.0) |

## 4. Artefatos criados nesta rodada (além das anteriores)

- `planejamento-0.1.0/wyd-ops/docs/planos/fatia-001-wyd-db-wyd-net.md` — artefato de planejamento da primeira fatia de produção aceita (`WYDDB-001` + `WYDNET-001`), com escopo, aceite, gate, evidência, donos, skills e referências cruzadas
- `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md` (índice global de ADRs)
- `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/template.md`
- `wyd-docs/docs/sistemas/wyd-ops/arquitetura/decisoes-registradas.md`
- `wyd-docs/docs/sistemas/wyd-ops/arquitetura/ia-e-skills.md`
- `planejamento-0.1.0/wyd-ops/docs/github-mapping.md`
- `planejamento-0.1.0/wyd-client/docs/specs/mapa-de-funcionalidades.md`
- `planejamento-0.1.0/wyd-core/docs/specs/catalogo-funcional.md`
- `.github/ISSUE_TEMPLATE/*` — campo "Skills que o agente deve carregar" (4 templates)
- `planejamento-0.1.0/status-planejamento.md` (este arquivo)
- `wyd-docs/docs/sistemas/wyd-ops/modulos.md`, `wyd-core/docs/modulos.md`, `wyd-client/docs/modulos.md`, `wyd-bots/docs/modulos.md`, `wyd-docs/docs/modulos.md`, `wyd-db/docs/modulos.md`
- `wyd-docs/docs/sistemas/wyd-ops/estrutura-de-pastas-e-modulos.md` — estrutura completa de pastas com `.gitkeep`, mapa de documentação por módulo e cruzamento com auditoria/especificação
- `planejamento-0.1.0/wyd-ops/docs/planos/pipeline-ci-cd.md` — planejamento de CI/CD com workflows, jobs, gates, required checks, boas práticas de GitHub Actions e skill-loading
- `planejamento-0.1.0/wyd-ops/docs/planos/estrategia-de-testes.md` — estratégia transversal de testes com pirâmide, centralização de fixtures/mocks/stubs, cobertura e integração com CI
- `planejamento-0.1.0/wyd-ops/docs/planos/baseline-seguranca-monitoramento-deploy.md` — baseline de segurança, monitoramento e deploy com gates e decisões abertas
- `planejamento-0.1.0/wyd-core/docs/specs/sistemas-de-jogo.md` — mapa de sistemas de jogo (guerras, mobs, NPCs, canais, skills, classes, quests, armas, armaduras, lojas, mercado, crafting, magias, feitiços, poções, pets, companheiros, montarias) com donos, fontes, testes e DoD
- `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/candidatos.md` — backlog de decisões candidatas a ADR, gatilhos, evidência mínima e processo
- `planejamento-0.1.0/wyd-ops/docs/planos/verificacao-de-skills-e-integracoes.md` — verificação de skills e integrações do Freebuff, matriz de skill-loading e anti-padrões
- `planejamento-0.1.0/wyd-ops/docs/planos/medicoes-lnet-01-lbot-03.md` — tarefa concreta de medição de `LNET-01` e `LBOT-03`, com dono, método, critérios de aceite, entregáveis e riscos
- `planejamento-0.1.0/wyd-ops/docs/lacunas.md` — registro único de lacunas do `wyd-ops`, com 8 fechadas e 0 bloqueadas (resumo da tabela §1) e a lista consolidada de perguntas/recomendações humanas
- `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/adr-ops-0001-workspace-cargo-unico.md` — ADR da decisão D-05 = A, com verificação e consequências
- `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/adr-ops-0002-hospedagem-producao.md` — ADR da decisão Q-OPS-2 = A, com aplicação ainda pendente
- `.github/ISSUE_TEMPLATE/*` — campo "Skills que o agente deve carregar" obrigatório e padronizado conforme `AGENTS.md` §7
- `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md` e `template.md` — índice/template de ADR com cruzamento à auditoria e à especificação
- `planejamento-0.1.0/wyd-{net,core,server,admin,portal,docs,client}/docs/arquitetura/adr/` (7 ADRs formalizados como `aceito` em 2026-11-25; estado e contagem aceita são do índice global de ADR)

## 5. Decisões necessárias do usuário (não automatizáveis)

Skill a carregar em cada item (AGENTS.md §5): `planejar-sistema` (abrir/fechar sistema),
`auditar-planejamento` (auditoria antes de aceitar), `escrever-documentacao` (redação).

**Formalizados em 2026-11-25 por aprovação do dono:** 9 ADRs (`ADR-NET-0001`, `ADR-CORE-0001`,
`ADR-SRV-0001`, `ADR-ADM-0001`, `ADR-POR-0001`, `ADR-DOC-0001`, `ADR-CLI-0001`, `ADR-OPS-0001`,
`ADR-OPS-0002`) → `aceito`; esta lista é o registro do lote de 2026-11-25, e o total aceito é o do índice global de ADR; as decisões de sistema aprovadas estão em `decisoes-registradas.md` §2.
**Não estão fechadas:** `LNET-01` (medição de fio bloqueada pela captura), `LCLI-03` (segunda leitura da
captura A1) e as perguntas consolidadas em `docs/lacunas.md` §4. A decisão de uso do cliente 7662 foi
registrada em 2026-12-04, sem evidência documental do titular.

**Fechada nesta rodada:** `LBOT-03`, em 2026-12-04 no escopo de processo, com execução datada e job
`bots-carga`; a escada de jogo continua dependente de `LPRT-03`/EPROD.

1. **Destravar as fatias restantes** — o mapeamento está fechado e, em 2026-12-04, restam **16 issues
   abertas** (3 `estado/bloqueada`, 11 `estado/aceita`, 2 `estado/proposta`; `gh`, 2026-12-04). As 10
   `ADM`, as fatias de jogo do PR #335 e as 11 do portal do PR #336 foram entregues. O que resta não é criar estrutura: é captura/segunda leitura (`LPRT-03`/`LPRT-06`),
   captura A1 e segunda leitura (`LCLI-03`), série/corte do banco (#118/#121), staging (#158), rollback
   do Pages (#144), release (#294) e peer A1 dependente de ECAP operado (#321). Skill: `planejar-sistema`;
   `writing-plans` antes de tocar código.
2. **Segredos e deploy** — valores de DSN/tokens só via secret do GitHub ou `.env` local; nunca em
   chat. Deploy/release/push exigem pedido explícito. Skill: `planejar-sistema`.
3. **Imagem do site** — o então `docs-image` (hoje o job `imagem-docs` do `ci.yml`) publicou em `develop` em 2026-11-26 (run `45827609542`), com `:SHA`/`:develop`/`:latest`, provenance/SBOM e smoke 200; `make rollback` foi provado com duas tags publicadas. A produção segue fora da 0.1.0 (`OPS-04`) e o runtime foi decidido em 2026-12-06 (Python, sem nginx) — ver `wyd-ops/plano-imagem-e-compose-do-site.md`. Skill: `planejar-sistema`.
4. **Primeira fatia de código** — desde 2026-12-06 o caminho é **wire-first** (`GOV-06` = B, issue #416), não o foco em `wyd-db` que a D-01 registrava. A ordem ativa mede o fio (`LPRT-03`/`LPRT-06`, ECAP/peer A1) antes de expandir o banco; `WYDDB-001` foi entregue e não é mais a frente única. Skill: `planejar-sistema`.
5. **Roadmaps de sistema** — `wyd-protocol` e `wyd-admin` têm roadmap com DoD após a segunda passada;
   atualizar a página quando uma fatia fechar. Skill: `planejar-sistema`.
6. **net/bots medições pendentes** — `LNET-01` (limites de fio) continua como medição; `LBOT-03` foi medida no escopo de processo
   mesmo após aprovação da política; a tarefa concreta está em `docs/planos/medicoes-lnet-01-lbot-03.md`
   e os valores só congelam após a primeira execução. Skill: `auditar-planejamento`.

## 6. Sugestões (melhorias/otimizações/refatorações)

- Renomear `wyd-portal/docs/roadmap/roadmap.md` para padrão único (wyd-db usa `index.md`+`fases.md`+
  `WYDDB-nnn.md`). Definir um padrão único para todos os sistemas.
- Criar `docs/planos/metricas.md` nos demais sistemas: o `wyd-db` fechou o seu em 2026-11-29 e o
  `wyd-docs` já tinha o seu.
- Manter o backlog de candidatos a ADR em `docs/arquitetura/adr/candidatos.md`; não criar ADR sem decisão aprovada.
- Rodar `auditar-planejamento` em cada sistema antes de aceitar (skill disponível).
- Concluir a segunda leitura e a captura A1 do `wyd-client`; o uso do cliente está autorizado por decisão do dono.

## 7. Verificação da terceira passada (2026-11-25)

- `docker compose --profile gate run --rm gate` → `censos: medidas e citações coincidem`.
- Contagens naquela passada: 494 páginas / 492 fontes / 443 proposto / 48 aceito / 0 sem linha de estado.
- Naquela rodada não houve commit, push, PR, issue ou deploy; a rodada de 2026-11-26 está nas §12–§14.

## 8. Fechamentos da terceira passada (2026-11-25)

| Item | Evidência concreta |
|---|---|
| Pastas reservadas completas | `planejamento-0.1.0/wyd-db/prompts/.gitkeep` e `planejamento-0.1.0/wyd-db/skills/.gitkeep` criados (a pasta de skills saiu do planejamento em 2026-11-29, para `.agents/skills/wyd-db/`); `find planejamento-0.1.0 -type d -empty` retorna 0 |
| Links e navegação | `wyd-ops/src/wyd_ops/gate/checks/links.py` confere link interno, âncora e navegação lateral em **305 páginas montadas**; a razão alcançáveis/total não é publicada por nenhum gate, então não há percentual nem contagem de órfãos nesta célula |
| Índices de ADR coerentes | cada sistema que registra ADR mantém índice local com o estado e o link do arquivo; a contagem de aceitos é do índice global (`wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md` §2), que não é repetida aqui |
| Issues com skill verificável | `skill_principal` obrigatória nos 4 templates, com 19 opções fechadas; `skills_complementares` opcional; lista conferida contra `.agents/skills` (15) e cloud skills (4) |
| Planos de teste completos | 13 de 13 `plano-de-testes.md` com `## CI, cobertura e monitoramento`, comando de CI, piso de cobertura e métrica/log por sistema; `LNET-01` sem limiar inventado e `LBOT-03` medido no escopo de processo |
| Numeração e contagens | naquela passada, `status-planejamento.md`, `wyd-docs-0.1.0.md` e `wyd-portal-0.1.0.md` citavam 400/398/31/366/0; as contagens correntes são as do topo desta página, medidas pelo gate |

**Placar do ledger, medido:** lacunas medidas: 147 = 137 fechadas + 10 bloqueadas (as três a mais são `LSIM-08`–`LSIM-10`, abertas em 2026-12-07 porque a forma numérica de economia, deslocamento e taxa efetiva de drop não está decidida nem provada) — a conta é a das tabelas de `lacunas.md`, deduplicada por id e conferida por `wyd-ops/src/wyd_ops/gate/checks/lacunas.py` no gate; `LCLI-02` fechou em 2026-11-25 com lista medida, manifesto e verificador, `LCLI-06` fechou em 2026-12-03 com a política de `grade`/`unique`/nome, `LBOT-03` fechou em 2026-12-04 no escopo de processo (64 conexões, P50 46 ms, P95 63 ms, P99 65 ms, 0 erros; job `bots-carga`), `LCLI-05` fechou em 2026-12-04 por decisão de uso, `LLCH-05` fechou em 2026-12-05 com o assinador no CI, e as 6 bloqueadas restantes são `LPRT-03`, `LPRT-06`, `LCLI-03`, `LNET-01`, `A11`, `A20` e `M21` (`LLCH-06` e `OPS-04` fechadas em 2026-12-06) (registro em `wyd-db/lacunas.md`, `wyd-db/pendencias-de-fechamento.md` e `wyd-launcher/lacunas.md`); `LCORE-05` abriu e fechou em 2026-12-05 (fórmula de dano única). As **19 novas** de 2026-12-05 são as áreas `G-01`–`G-20` do catálogo de gaps: `LCORE-06`–`LCORE-20`, `LSIM-05`–`LSIM-07` e `LAC-POR-10` (mais `LLCH-06`, que já existia) — **todas fechadas em 2026-12-06**.

**O que continua aberto:** `LPRT-03`/`LPRT-06` **bloqueadas por captura não executada** (`ECAP`/`PEER-A1` implementados em 2026-12-03; faltam captura real e segunda leitura), `LNET-01` autorizada com execução pendente; `LBOT-03` fechou no escopo de processo em 2026-12-04, `LCLI-05` fechou em 2026-12-04 por decisão de uso, `LCLI-03` aguardando o operador e as capturas, `A11` na mesma janela de captura e `A20`/`M21` externas — o mapa está em `wyd-ops/auditoria-de-organizacao.md` §8; `LCLI-02` fechou em 2026-11-25 com lista, manifesto e verificador. As decisões de dono têm resposta: `OPS-03.1`–`OPS-03.5` aprovadas e formalizadas (`ADR-OPS-0011` e `ADR-OPS-0007` revisado), `D-06` = A, `Q-SERIE-1` = B implementada, `OPS-05` **fechada em 2026-11-26** (o board ficou com 121 itens em 2026-11-26; em 2026-12-03 a API conta **50 abertas + 93 fechadas = 143**; o board tem 121 itens na medição de 2026-11-29, com a #230 fora (`github-mapping.md` §7), não reconferida) e `OPS-04` adiada. `Q-SEP-1` = A′ foi decidida e aplicada; não resta escolha de desenho em aberto. A pauta canônica é `wyd-ops/docs/pauta-de-decisoes-pendentes.md`; o estado fica em `wyd-ops/docs/lacunas.md` §4.

## Issues padronizadas por página (2026-11-25; padrão único em 2026-11-26)

Medido no repositório em 2026-11-29: **112 páginas de issue** — 40 `WYDDB-nnn`, 62 fatias nos 11 sistemas
e 10 páginas `ADM-nn` no `wyd-admin` —, cada uma com cabeçalho de 5 linhas, `**Estado:**`, o campo
`**Gate de verificação:**`, dependências, DoD observável, fora de escopo e bloco de skills
(`skill_principal` + `skills_complementares`) na lista fechada de dezenove skills do
`template-de-issue.md` §3. O inventário por sistema e a regra de numeração estão em
`wyd-ops/docs/github-mapping.md` §7; os índices locais são o `docs/roadmap/index.md` de cada sistema
(no `wyd-portal`, o `roadmap.md`). O inventário mapeia **122** issues: as **40** `WYDDB-nnn`, as **62** fatias (#129–#189 e a `WYDCLI-F3`,
[#230](https://github.com/lucascantarelli/wyd/issues/230), criada em 2026-11-27), **10** de lacuna
(#190–#199) e as **10** `ADM-nn` (#208–#217, todas fechadas); as tarefas operacionais #260 (camada de
banco) e #262 (consolidação documental) ficam fora dessa soma. A API conta **50 abertas + 93 fechadas = 143** em
2026-12-03; o board tem **122** itens (27 Done, 85 Backlog, 10 Bloqueado) na medição de 2026-12-01, não
reconferida; a prova do lote está na §14 e
a divergência de inventário está registrada em `wyd-ops/docs/github-mapping.md` §7.

## 9. Por que o planejamento ainda não está fechado (2026-11-26)

O carimbo `fechado` no topo desta página seria falso: quatro itens da §2 seguem `Parcial`, um segue
`Contínuo` e dois são `N/A`. O que falta é execução, artefato de terceiro ou um “sim” do dono — **nenhum
item se resolve escrevendo outra página**.

| Bloqueio | O que falta | Dono | Registro |
|---|---|---|---|
| `D-06` | já decidida em A (frente `wyd-db`); falta executar o ato 4 | produto | `wyd-ops/docs/prioridade-do-projeto.md` §0.1 |
| `CAP-38`/`CAP-39` | p95 da leitura de personagem e boot medidos; falta código | `wyd-db` | `wyd-db/specs/regras/capacidades.md` §7 |
| `LPRT-03`, `LPRT-06`, `A11` | captura do cliente 7662 sobre `ECAP` | `wyd-server` + `wyd-client` | `wyd-protocol/lacunas.md` §1 |
| `LNET-01` | executar a medição já autorizada | QA + `wyd-ops` | `wyd-ops/docs/planos/medicoes-lnet-01-lbot-03.md` |
| `LCLI-03` | operador da ficha e segunda leitura da captura A1 | produto + QA | `wyd-client/lacunas.md` §2 |
| `A20`, `M21` | telas e rotas do portal nas fatias | `wyd-portal` | `wyd-db/lacunas.md` §1 |
| catálogo funcional | medir total e cobertura | `wyd-core` + `wyd-sim` + `wyd-db` | `wyd-0.1.0.md` §1.5 |
| placar do `wyd-ops` | o ledger vive em `wyd-ops/docs/lacunas.md` e `wyd-ops/src/wyd_ops/gate/checks/lacunas.py` lê `<sistema>/lacunas.md`; as decisões OPS ficam fora do placar impresso pelo gate | `wyd-ops` | `wyd-ops/src/wyd_ops/gate/checks/lacunas.py` |

**Atualização de 2026-11-26:** `D-06`, `Q-SERIE-1`, `Q-SEP-1`, `Q-ALVO-1`–`03`, `OPS-03.1`–`OPS-03.5` e
`OPS-05` têm resposta do dono registrada (§11); O4/O5 foram formalizados em `ADR-OPS-0011` e no
`ADR-OPS-0007` revisado; `Q-SERIE-1` foi implementada e provada como ciclo SQL,
`Q-SEP-1` = A′ renomeou os 28 arquivos para `_`, **`CAP-37` foi fechada por `runner_pg` (7/7 em PG17, 2026-11-27)** e
`OPS-05` publicou labels, as 71 issues novas e o board de 121 itens. Das linhas acima, o que resta é
execução (`LNET-01`/`LBOT-03`), `CAP-39`, captura do cliente
(`LPRT-03`/`LPRT-06`/`A11`), operador/segunda leitura (`LCLI-03`), telas e rotas do portal
(`A20`/`M21`). `OPS-04` fechou em 2026-12-06 como fora de escopo da 0.1.0.

## 10. Correções desta revisão (2026-11-25)

| Defeito encontrado | Correção aplicada |
|---|---|
| esta página declarava `fechado` com itens `Parcial` | estado passa a `parcial`, com a lista da §9 |
| `auditoria-de-organizacao.md` §4 dizia que 11 sistemas não tinham o carimbo, contra o §2 | §4 remete à segunda passada e ao §3 |
| `Q-SERIE-1` e `Q-SEP-1` apareciam com opções e recomendação diferentes em três páginas do `wyd-ops` | as três páginas citam o documento dono (`serie-e-regras.md` §9 e §9.1) em vez de repetir as letras |
| `gate/checks/contagens.py` emitia `SyntaxWarning` de escape inválido na regex de data | regex passou a `raw string`, com o mesmo comportamento |

## 11. Respostas de dono registradas em 2026-11-25 (segunda rodada)

| Decisão | Resposta | Registro canônico |
|---|---|---|
| `D-06` | A — finalizar o `wyd-db` | `wyd-ops/docs/prioridade-do-projeto.md` §0.1 |
| `Q-SERIE-1` | B implementada: 28 `down` e ciclo PG17 via `psql` passaram | `wyd-db/migrations/serie-e-regras.md` §9.2 |
| `Q-SEP-1` | **A′ decidida e aplicada**: 28 arquivos renomeados para `_`; todos parseiam | `wyd-db/migrations/serie-e-regras.md` §9.1 |
| `Q-ALVO-1`–`03` | A1 (porta em `127.0.0.1`), B1 (fixture contígua) e papel de teste; `runner_pg` verde 7/7 | `wyd-db/specs/alvos/runner-pg.md` |
| `OPS-03.1`–`OPS-03.3` | aprovados na forma | `wyd-ops/docs/lacunas.md` §4 e §5 |
| `OPS-03.4`, `OPS-03.5` | aprovados e formalizados em `ADR-OPS-0011` e `ADR-OPS-0007` revisado | `wyd-ops/docs/lacunas.md` §4 |
| `OPS-05` | fatias, lacunas, labels, 10 `ADM` e board de 121 itens publicados em 2026-11-26 (#129–#217) | `wyd-ops/docs/github-mapping.md` §7 |
| `OPS-04` | fechada em 2026-12-06 — fora de escopo da 0.1.0 (produção não entra na 0.1.0) | `wyd-ops/docs/lacunas.md` §4 |

## 12. Publicação no GitHub (2026-11-26)

O PR [#128](https://github.com/lucascantarelli/wyd/pull/128), aberto em 2026-11-26 contra `develop`, não foi
integrado e permanece apenas como registro histórico. A publicação efetiva desta rodada é a §14. O namespace de
label ficou em `area/*` (decisão de 2026-11-25), e `OPS-05` criou:

| Artefato | Resultado |
|---|---|
| Labels novas | `estado/proposta`, `estado/aceita`, `fase/1`–`fase/6`, além das `area/*` e `estado/bloqueada` existentes |
| 61 fatias | [#129](https://github.com/lucascantarelli/wyd/issues/129)–[#189](https://github.com/lucascantarelli/wyd/issues/189), uma por página de `docs/roadmap/` |
| 9 lacunas | [#191](https://github.com/lucascantarelli/wyd/issues/191)–[#199](https://github.com/lucascantarelli/wyd/issues/199): `CAP-39`, os seis seeds `0016`/`0017`/`0018`/`0020`/`0023`/`0027`, `OPS-04` e `LCLI-05` |
| Board do Project | 121 itens em 2026-11-26, após a importação das 81 pendências; prova na §14 |

Cada issue nova tem documento de origem com link para `develop`, `**Gate de verificação:**`, critérios de
aceite observáveis e o bloco `## Skills` com `skill_principal` e complementares. A criação foi
idempotente: o script consulta os títulos existentes antes de criar e a reexecução não duplica issue.

## 13. Prova real do DevOps 1A–11A (2026-11-26)

| Prova | Evidência | Estado |
|---|---|---|
| PR e checks do pacote | PR [#205](https://github.com/lucascantarelli/wyd/pull/205), squash `0c4a612`; `gate-code`, `gate-db`, `gate-docs` e `gate-security` com conclusão **success** | comprovado |
| Imagem publicada | run [`45827609542`](https://github.com/lucascantarelli/wyd/actions/runs/45827609542), commit `0c4a612`; naquela publicação, tags `:SHA`, `:develop` e `:latest`, digest `sha256:462029e…`; SBOM SPDX + provenance SLSA v1; smoke HTTP 200 | comprovado |
| Sinal stable | run [`45828077654`](https://github.com/lucascantarelli/wyd/actions/runs/45828077654); `wyd-db` e `wyd-ops-signer` concluíram com Rust `stable` | comprovado |
| Rollback | `make rollback TAG=f271caab…` e `TAG=0c4a612a…` puxaram as imagens do GHCR e responderam HTTP 200 sem build local | comprovado |
| Node 20 | logs recentes dos então `code`, `docs`, `docs-image`, `security` e `ci-db`, e do `code-stable`, sem o aviso nem a SHA `ea165f8…` | comprovado |
| Produção, `OPS-04`, `PROJECT_TOKEN` | provedor/VPS, backup, RPO/RTO e PAT ficam fora da 0.1.0 (`OPS-04` fechado em 2026-12-06 por decisão de escopo); nenhum deploy de produção foi feito. `OPS-05` fechou em separado (§14) | fora de escopo da 0.1.0 |
| Runtime nginx | F2 usa `python -m http.server` (decisão do dono 2026-12-06: manter Python, sem nginx) | decidido |

O PR foi integrado em `develop`; a publicação e o rollback acima usam o commit integrado, não uma árvore local.

## 14. Fechamento do mapeamento GitHub e das skills (2026-11-26)

| Prova | Medição |
|---|---|
| Issues no repositório | **121** issues abertas: 40 `WYDDB`, 61 fatias, 10 lacunas e 10 `ADM` (#208–#217) |
| Board `WYD 0.1.0` nº 10 | **121 itens**, 5 views (`Fila`, `Por sistema`, `Bloqueados`, `Minhas issues`, `Roadmap`) e todos os campos preenchidos |
| Campos do board | `Sistema` em 121/121; `Status` em 121/121 (96 Backlog, 24 Bloqueado, 1 Pronto); `Fase`, `Prioridade` e `Marco` em 121/121 |
| Links e corpo das issues | 111 corpos que apontavam para uma branch não integrada foram corrigidos para `develop`; os mesmos 111 receberam `**Gate de verificação:**` e o bloco `## Skills`; a varredura final encontrou **0** links antigos, **0** headings antigos e **0** corpos sem gate |
| `ADM-01`–`ADM-10` | páginas locais convertidas em issues #208–#217, com `area/wyd-admin`, `estado/proposta`, fase e corpo da página dona |
| Título e estado | as 40 `WYDDB` receberam o prefixo `[tarefa] wyd-db:` e a label `estado/proposta`; a varredura final encontrou **0** títulos fora do formato e **0** issues sem label de estado |
| Skills | `make test-gate`: 23 testes, 22 OK + 1 skip Windows; `test_skill_contract` 5/5: lista do gate = template, 4 formulários com as 9 skills de então (a lista tem doze desde 2026-11-27), 2 skills locais com frontmatter e PR template com registro da skill |
| Entrega versionada | PR [#218](https://github.com/lucascantarelli/wyd/pull/218), squash [adcf018](https://github.com/lucascantarelli/wyd/commit/adcf01864d5b79a0d526adf41f319f48dc9ffed1) em `develop`; checks do PR e workflows pós-merge de então (`code`, `ci-db`, `docs`, `docs-image` e `security`; hoje `ci.yml` e `pages.yml`) com conclusão **success** |

A importação usou as labels `area/*` como fonte de `Sistema`, `estado/bloqueada` e
`estado/aguardando-decisao` como `Bloqueado`, e os marcos por sistema (`wyd-db` M2, `wyd-ops` M5, os
demais M3). Nenhum segredo foi impresso. O board não substitui as páginas donas: ele é o espelho de
estado; a página da fatia continua dona do DoD e da evidência.

## 15. Onda 0 da auditoria de estado real (2026-12-04)

A auditoria de 2026-12-04 (`Estado real do WYD 0.1.0 — auditoria de 2026-12-04`) mediu a distância
entre planejamento e árvore. Esta seção registra só a **Onda 0**: CI sem falha conhecida e números
de estado batendo com o disco. O fio do protocolo não foi tocado.

| Item | Antes | Depois |
|---|---|---|
| Job `wyd-admin` do CI | falhava no run 47366861284: `docker pull :SHA` respondia `not found` logo após o push, e Trivy/fumaça eram pulados | `.github/actions/imagem/action.yml` consome `steps.build.outputs.digest`: `docker pull NOME@sha256:…`, com 12 tentativas de 5 s para a propagação, e `docker tag` local para Trivy/fumaça |
| `metricas.md` de `core`, `net`, `sim`, `bots`, `server` e `portal` | descreviam crates vazios (0 arquivos de teste, 0 `pub fn`) | remedidos em 2026-12-04: cada painel é o dono dos próprios números e esta seção não os repete |
| `mapa-de-gaps.md` §1–§3 | “0 alvos, 0 arquivos”, “esqueleto puro”, “sem `npm test`” | passa a citar os `metricas.md` donos: `admin` implementado, `portal` com E2E F1–F11 verde, `server` operacional com ECAP/peer A1 e **sem login de jogo**, `bots` como sonda de processo |
| `status-planejamento.md` §2 item 6 e §5 item 1 | “16 abertas, todas bloqueadas” | 16 abertas = 3 `estado/bloqueada` + 11 `estado/aceita` + 2 `estado/proposta` (`gh`, 2026-12-04) |
| `ADR-OPS-0001` | “execução ainda não ocorreu” | mesma decisão, com a medição de 2026-12-04: sem `Cargo.toml` na raiz e 11 `Cargo.lock` |

**Prova local da action.** A imagem real do `wyd-admin` foi construída com buildx (mesmo Dockerfile),
publicada em registry local com as duas tags do CI, o daemon perdeu a cópia local (`docker rmi`) e o
bloco literal da action puxou `NOME@sha256:3f8ac27…`, criou a tag `:bfc05175…` e o container
respondeu `/health` 200 (`{"status":"ok"}`) e `/ready` 200 contra o PostgreSQL de teste; log
`event=start modo=banco bind=0.0.0.0:7600`.

**Resíduo que só o runner prova.** O registry local resolve o manifesto no mesmo instante, então ele
não reproduz a janela de propagação do GHCR; o que fica provado fora do runner é a referência exata
(digest), o retry, a tag e a fumaça. A autenticação `packages:write` do GHCR e o comportamento real
do registro no instante seguinte ao push só o próximo run de `develop` demonstra.

**Q1 e Q3 continuam em aberto** (fio do protocolo × ampliar domínio; Playwright nas 19 páginas). Nada
foi decidido por conta própria, e não houve push, PR, merge, deploy nem refatoração em massa: código
novo exige página aceita (`AGENTS.md` §5.1, §5.8) e arquitetura não é decisão do agente (§5.9).

**Verificação da onda (2026-12-04).** `make test`: exit 0 com **591 testes passados, 0 falharam, 0
ignorados** em 60 blocos `test result`. `make gate-fast`: PASS nos 16 domínios. `make gate` (container,
caminho do CI): exit 0, em 2026-12-04, com `build` e `links` PASS; a contagem de páginas montadas e de fontes é do dono do número, `wyd-docs-0.1.0.md` §9.1.

## 16. Revisão de decisões e gaps de referência (2026-12-05)

Revisão de leitura sobre `deprecated`, OpenWYD e a árvore nova. Ela **não** decidiu nada: registra o
cruzamento dos ADRs antigos, o que as referências definem e a `0.1.0` não, e as propostas que esperam o
dono. Duas páginas nasceram desta rodada:

| Página | O que ela é dona |
|---|---|
| `planejamento-0.1.0/wyd-ops/docs/planos/revisao-de-decisoes-e-adrs-0.1.0.md` | cruzamento dos **31 ADRs** do `deprecated` com a `0.1.0` (6 cobertos por ADR, 12 por código, 3 parciais, 5 ausentes, 3 divergentes, 1 superado, **1 regressão**) e as propostas `P0`–`P2` |
| `planejamento-0.1.0/wyd-ops/docs/planos/gaps-de-referencia-openwyd-e-deprecated.md` | **18 áreas** de funcionalidade: 3 definidas, 10 parciais e 5 ausentes; **20 funcionalidades** sem nenhum artefato novo (`G-01`–`G-20`) |

Medição da revisão (`V`, 2026-12-05): 409 `.md` em `planejamento-0.1.0/` com **388** cabeçalhos
`> Pergunta:`; **147** `RF-*` e **88** `RNF-*` distintos; 10 crates com **33.569** linhas em `src` e **762**
blocos de teste; 25 ADRs aceitos no índice e **31** no `deprecated`. A árvore do OpenWYD foi lida em
`main` = `f0f79bf7` (README, `CLAUDE.md`, `docs/game.md`, índices de `docs/migration/`, guias de
desenvolvimento, skills OpenSpec).

Achado de maior risco: **`wyd-core` repete a fórmula de dano de `wyd-sim`** (4 funções idênticas) e não
declara a dependência — é a regressão do `ADR-0029` do legado, que existia justamente para impedir duas
fontes da mesma regra. O segundo é a ausência de contrato que proíba o portal de escrever estado vivo de
jogo (`OW-6`), hoje só prática do OpenWYD.

Correções aplicadas nesta rodada (sem mudar decisão): `wyd-launcher` passou de "8" para **10** `RF-LCH` no
dashboard do sistema e em `wyd-0.1.0.md` §1.1.1/§8; as duas citações ao crate `wyd-ops-signer` (removido em
2026-12-04) saíram dos itens 10–12 desta página; `mapa-de-gaps.md` §2 passou a medir **12** `.rs` no
`wyd-launcher` e registra a duplicação da fórmula no `wyd-core`.

Nada desta revisão segue pendente de decisão do dono: `P0-1` foi executado em 2026-12-05; `P0-2` fechou por
`ADR-SRV-0003` e `P0-3` por `ADR-POR-0002`, e `D-1`–`D-5` fecharam por `ADR-PRT-0002`, `ADR-SIM-0002` e
`ADR-LCH-0002` (todos `aceito` em 2026-12-06; mapa em
`planejamento-0.1.0/wyd-ops/docs/planos/decisoes-abertas.md`). Nenhum teste, `cargo test` ou
`make gate-fast` foi executado durante a revisão; a verificação é de quem aceitar as páginas. As únicas
decisões abertas do dono são `GOV-01`–`GOV-07` na pauta canônica.
