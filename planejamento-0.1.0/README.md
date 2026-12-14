# `planejamento-0.1.0/` — índice mestre

> Pergunta: "onde eu entro nesta pasta, o que é estado vigente, o que é dono de quê e o que mudou na
> reorganização de 2026-12-14?"
> Público: donos de sistema, arquitetura, desenvolvimento, QA e agentes
> Dono: arquitetura (este índice); o estado de cada sistema tem o dono citado
> Base: `AGENTS.md`; [`status-planejamento.md`](status-planejamento.md); [`wyd-0.1.0.md`](wyd-0.1.0.md)
> Revisado em: 2026-12-14

**Estado:** aceito (2026-12-14). Este arquivo substitui a leitura de "abrir a pasta e ver o que tem".
Ele não repete contagem de página nem decisão: aponta o dono de cada uma.

## 1. Ordem de leitura

| Se você quer… | Abra |
|---|---|
| o estado do projeto inteiro, com o que falta | [`status-planejamento.md`](status-planejamento.md) |
| o panorama, as fases e o critério de saída da `0.1.0` | [`wyd-0.1.0.md`](wyd-0.1.0.md) |
| o que está pendente, por sistema, e de quem é a decisão | [`GAP_INVENTORY.md`](GAP_INVENTORY.md) |
| a rodada de aceite dos oito planos de camadas | [`checklist-aceite-donos.md`](checklist-aceite-donos.md) e [`revisao-dos-oito-planos.md`](revisao-dos-oito-planos.md) |
| o manual de domínio do jogo (classes, itens, refino, guerras…) | [`wyd/README.md`](wyd/README.md) |
| o plano de um sistema | o dashboard `<sistema>-0.1.0.md` da pasta dele |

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
| `wyd-docs/` | publicação do site (Zensical) | `wyd-docs/wyd-docs-0.1.0.md` |
| `wyd-ops/` | CI, gate, GitHub, imagens e operação | `wyd-ops/wyd-ops-0.1.0.md` |

Cada pasta de sistema tem o mesmo molde: dashboard `<sistema>-0.1.0.md`, `lacunas.md`, `docs/` com
`planos/`, `specs/`, `roadmap/` e `arquitetura/`.

## 3. Onde mora cada verdade

| Assunto | Dono | Os outros |
|---|---|---|
| escopo e alvo da versão | [`wyd-0.1.0.md`](wyd-0.1.0.md) §4 | citam |
| estado do planejamento e o que falta | [`status-planejamento.md`](status-planejamento.md) | citam |
| lacuna, dono e prazo | `<sistema>/lacunas.md` §1 | citam |
| decisão estrutural | `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md` | citam |
| série de migrations e catálogo | `crates/wyd-db/migrations/` e `wyd-db/ddl-confirmado.md` | citam |
| formato do fio | `crates/wyd-protocol/` e o plano do sistema | citam |
| organização de pastas | `wyd-docs/docs/sistemas/wyd-ops/estrutura-de-pastas-e-modulos.md` | citam |
| CI, gate e imagem | `wyd-docs/docs/sistemas/wyd-ops/devops/index.md` | citam |
| documentação publicada de um sistema | `wyd-docs/docs/sistemas/<sistema>/` | citam |
| plano, roadmap e proposta de um sistema | `planejamento-0.1.0/<sistema>/docs/` | citam |

Regra de ouro: **um fato, um dono.** Se dois arquivos podem divergir sobre o mesmo número, um está
errado por construção (`AGENTS.md` §5.5).

## 3.1 Árvore única da documentação (`V`, 2026-12-14)

A documentação de cada sistema vive em **uma** árvore: `wyd-docs/docs/sistemas/<sistema>/`. Ela é a
fonte; o `planejamento-0.1.0/<sistema>/docs/` guarda só o que **não** é publicado — plano, roadmap,
proposta, dasboard e `lacunas.md`.

A prova está no próprio repositório:

| Evidência | O que prova |
|---|---|
| `wyd-docs/zensical.toml`: `docs_dir = "docs"`, `edit_uri = "edit/develop/wyd-docs/docs/"`, `strict = true` | o gerador lê só `wyd-docs/docs`; link quebrado reprova o build |
| `wyd-ops/src/wyd_ops/docs/build.py`: "o site publica apenas `wyd-docs/docs/` … o `planejamento-0.1.0/` não entra no build" | não existe cópia de planejamento para o site |
| `wyd-ops/src/wyd_ops/gate/documentacao.py` linhas 16–17: `SITE = "wyd-docs/docs"`, `DOCS = f"{SITE}/sistemas"` | o gate trata essa pasta como a árvore real da documentação |
| `AGENTS.md` §5.3: o índice de ADR aceito está em `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md` | ADR é publicado, não é cópia de planejamento |
| nenhum gerador copia `planejamento-0.1.0/*/docs/` para o site | a árvore de planejamento não é gerada nem publicada |

Consequência prática: página publicada nasce e morre em `wyd-docs/docs/sistemas/`. O planejamento
aponta para ela, não a reproduz. O relatório da reorganização está em
[`LIMPEZA-2026-12-14.md`](LIMPEZA-2026-12-14.md) §6.

## 4. O que mudou em 2026-12-14

A pasta passou por uma limpeza. O resumo, com critério, contagem e o que ficou pendente, está em
[`LIMPEZA-2026-12-14.md`](LIMPEZA-2026-12-14.md).

O que isso muda para quem lê:

1. **Não existe mais página de código para cada arquivo-fonte do `wyd-db`.** A árvore real é
   `crates/wyd-db/src/`; a responsabilidade das camadas é do plano
   [`wyd-db/docs/planos/proposta-reorganizacao-em-camadas.md`](wyd-db/docs/planos/proposta-reorganizacao-em-camadas.md).
2. **Não existe página de migration para número que não existe.** O dono do estado da série é
   [`wyd-db/migrations-checklist.md`](wyd-db/migrations-checklist.md); o índice é
   [`wyd-db/migrations/index.md`](wyd-db/migrations/index.md).
3. **Log de pesquisa datado não fica na pasta.** O manual de domínio, em `wyd/`, guarda a conclusão.
4. **Existe uma árvore só de documentação publicada.** É `wyd-docs/docs/sistemas/` — ver §3.1. Cópia
de página publicada dentro do planejamento é defeito, não conveniência.

## 5. Regras de escrita

Formato de página, marcação de evidência (`V`, `H`, `P`) e o que reprova uma página estão em
`wyd-docs/docs/sistemas/wyd-db/convencoes.md`. As invariantes do repositório estão em `AGENTS.md` §5.
Este índice não repete nenhum dos dois.
