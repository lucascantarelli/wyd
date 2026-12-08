# wyd-client 0.1.0 — abertura do planejamento

> Pergunta: "o que o `wyd-client` entrega, o que ele mede do cliente real e como essa medição vira prova sem inventar dado?"
> Público: Produto, arquitetura, pesquisa (RE) e equipe do `wyd-client`
> Dono: equipe do `wyd-client`
> Base: `wyd-protocol/lacunas.md` `LPRT-10`; `wyd-protocol/docs/goldens/como-capturar.md`; `LPRT-03`, `LPRT-06`, `LPRT-09`; `AGENTS.md` §3/§6
> Revisado em: 2026-12-04
>
> Estado do conjunto: [`status-planejamento.md`](../status-planejamento.md) · decisões do dono:
> [`pauta-de-decisoes-pendentes.md`](../wyd-ops/docs/pauta-de-decisoes-pendentes.md) · inventário de
> issues: [`github-mapping.md`](../wyd-ops/docs/github-mapping.md) · lacunas: [`lacunas.md`](lacunas.md)
> (`V`, 2026-11-29).

**Estado:** proposto (2026-11-22). Abertura inicial: fronteira, contratos e a frente de captura
nomeada. **Não há crate do cliente** (`crates/wyd-client` não existe): o que existe de cliente é a árvore
local `wyd-client/files/`, ignorada pelo git, e a CLI versionada em `wyd-client/tools/` (`Cargo.toml`, `src/` e `tests/`); os **7 `RF-CLI` + 5
`RNF-CLI`** e o roadmap com DoD existem desde 2026-11-25 (`V`, 2026-11-29). `LCLI-06` e `LCLI-07`
**fecharam em 2026-12-03**: a política de `grade`, `unique` e nome vencedor está no legado e aplicada
ao seed `0017`; o resíduo (`unique` 145…148 e blocos de `extra`) fica opaco e não é semeado. A política
de uso e distribuição do
cliente está registrada em `docs/specs/propriedade-intelectual-e-distribuicao.md`
(`LCLI-05`). Em 2026-11-23 o dono assumiu a responsabilidade nominal por direitos, congelou a
distribuição e decidiu as políticas de `Q-IP-3`–`Q-IP-6`; em **2026-12-04** declarou o uso técnico do
cliente 7662 autorizado e encerrou o pedido formal, que não foi enviado. **`LCLI-05` fechou por decisão
de uso, não por evidência documental do titular**: captura e uso técnico ficam autorizados, mas
publicação e redistribuição de conteúdo continuam congeladas. **Lucas Cantarelli** (dono do produto) é o QA da segunda leitura e **não é o operador**; o nome
do operador entra na ficha. O registro do que já foi medido no cliente local está em
`registro-do-cliente.md` e **não** afirma comportamento do jogo.

## 1. O que ele faz

Duas coisas, nesta ordem de maturidade:

1. **Frente de captura e registro** — mede o cliente real (build, arquivos, tráfego) e entrega
   prova datada e anonimizada, no processo de `LPRT-10`, para que `wyd-protocol` e `wyd-db` não
   afirmem byte por estimativa.
2. **Distribuição de cliente** — patch, arquivos de configuração e artefatos que o launcher aplica
   (`strdef.bin`, assets, patch), hoje inexistente.

O que ele **não** é: fonte de verdade. O `deprecated/` e a árvore local do cliente são referência
(nível 4 de `AGENTS.md` §3); a fonte é a captura datada.

## 2. O que ele **não** faz

| Fora | Dono |
|---|---|
| layout do fio, opcode e offset | `wyd-protocol` |
| formato do manifesto e aplicação do patch | `wyd-launcher` |
| hospedagem do artefato | `wyd-ops` |
| login e conta | `wyd-portal` / `wyd-net` |
| regra de jogo | `wyd-core` / `wyd-sim` |

## 3. Contratos

| # | Contrato | Direção | Forma | Garantia | Estado |
|---|---|---|---|---|---|
| K1 | procedimento de captura | cliente ← `wyd-protocol` | `goldens/como-capturar.md` (dono) | datada, anonimizada, com segunda leitura | **decidido** (`LPRT-10`) |
| K2 | ficha de origem de cada captura | cliente entrega | registro com data, build, cenário e o que mediu | sem ficha, a captura é registro, não prova | **decidido** (`LPRT-10`) |
| K3 | identidade do build-alvo | cliente mede | hash e versão do binário | `LPRT-09` decidido em 2026-11-23: 7662 + SHA-256 | **fechado** (`LCLI-01` com `LPRT-09`) |
| K4 | conteúdo do patch e `strdef.bin` | cliente → `wyd-launcher` | artefato versionado | patch descreve exatamente os arquivos | **fechado** (`LCLI-02` em 2026-11-25) |
| K5 | anonimização de dado de jogador | cliente garante | conta, nome, IP e chat removidos antes de gravar | nenhum dado pessoal em artefato versionado | **decidido** (`LPRT-10`), operação pendente |

**Organização (D-04 = A): fechada em 2026-11-25.** A auditoria (`wyd-ops/auditoria-de-organizacao.md`) listava para este sistema: árvore de `src/`/`tests/` ausente, `RF-CLI` não numerados, plano de teste próprio ausente, roadmap parcial. Fechado em 2026-11-25 com `src/.gitkeep` + `tests/.gitkeep`, `docs/arquitetura/componentes.md`, `docs/planos/plano-de-testes.md`, `docs/specs/requisitos.md` (7 `RF-CLI` + 5 `RNF-CLI`) e `docs/roadmap/` (index.md + roadmap.md com DoD por fatia). `LCLI-01` fechado; `LCLI-02` fechada em 2026-11-25; `LCLI-05` fechada por decisão de uso em
2026-12-04; `LCLI-03` aberta até a ficha assinada; A1 autorizada.

## 4. Estado medido (`V`, 2026-11-22; páginas recontadas em 2026-11-23, 2026-11-29 e 2026-12-02)

| Medida | Valor | Fonte |
|---|---:|---|
| Arquivos do cliente na máquina | 7.147 | `find wyd-client/files -type f` |
| Tamanho da árvore local | 567 MB | `du -sh wyd-client/files` |
| Pacote compactado | 192.652.447 bytes | `ls -l wyd-client/files/client.zip` |
| Arquivos versionados no git | 6 | `git ls-files wyd-client` (CLI em `tools/`, 2026-12-07) |
| Capturas registradas | 0 | nenhuma ficha de origem existe |
| Páginas de planejamento | 29 | `find planejamento-0.1.0/wyd-client -name '*.md'` (2026-12-04, após `pacote-de-decisao-captura-a1.md`, `configuracao-do-cliente.md`, `programa-de-captura.md` e `guias-de-captura.md`: 3 na raiz — dashboard, `lacunas.md`, `registro-do-cliente.md` —, 13 em `specs/`, 6 em `roadmap/`, 5 em `planos/` e 2 em `docs/`) |

O inventário por extensão e os hashes medidos estão em `registro-do-cliente.md`; esta página não os
repete (um fato, um dono).

## 5. O que falta

`lacunas.md`: `LCLI-02` (conteúdo do patch e `strdef.bin`; **fechada em 2026-11-25** com lista medida, manifesto e verificador), `LCLI-03` (QA definido: **Lucas
Cantarelli**, dono do produto, que não é o operador; falta a primeira ficha assinada com o nome do
operador; registro fixado em `tests/golden/` por `LPRT-10`), `LCLI-05` (**fechada em 2026-12-04 por decisão de uso**; sem pedido formal e sem evidência documental
do titular; distribuição de conteúdo congelada), mais as duas medições herdadas do protocolo
(`LPRT-03`, `LPRT-06`) e a leitura que
confirma a build do alvo fixado (`LPRT-09`). `LCLI-01` fechou com `LPRT-09` em 2026-11-23.

**As duas lacunas abertas em 2026-11-27** — `LCLI-06` (semântica dos enums do `ItemList`) e `LCLI-07`
(papel das colunas do `InitItem.bin`) — **fecharam em 2026-12-03** com o legado do servidor; eram os
itens 12 e 13 da pauta e o que restava de `WYDCLI-F3` (#230, fechada).

**Passos executáveis da frente de direitos (não são perguntas):** inventário de metadados por
classe/item (`wyd-client`) em `docs/specs/inventario-da-arvore.md` e `inventario-arvore-cliente.tsv`;
pacote do pedido ao titular (`wyd-client`) em `docs/specs/pedido-ao-titular.md`, **não enviado e
encerrado pela decisão de 2026-12-04**;
lista candidata do patch (`wyd-client` + `wyd-launcher`); usos pretendidos de marca/screenshot
(`wyd-portal` + `wyd-launcher`); e template do registro de evidência (`wyd-client` + `wyd-ops`). Dono e
limite de cada um estão em `docs/specs/propriedade-intelectual-e-distribuicao.md` §9; nenhum deles fecha
lacuna ou autoriza distribuição, e a lista do patch continua separada do inventário da árvore.
`LCLI-04` foi fechada em 2026-11-23: ferramenta específica em
`wyd-client/tools/`; D3–D6 foram decididos em 2026-11-23 e a implementação foi entregue em 2026-12-03 (ECAP, peer A1 e CLI; captura real pendente). **A1 foi
autorizada na mesma data (resposta A):** implementar peer da opção A, `ECAP` e CLI, e capturar; `LPRT-03`
só fecha após a segunda leitura, e `LPRT-06` continua nas capturas B/C.

## 6. Gate para sair do papel

1. Registro medido do cliente (feito em 2026-11-22) e primeira captura datada com ficha.
2. Ferramenta de captura implementada em `wyd-client/tools/`, com escopo e salvaguardas aprovados;
   D3–D6 estão decididos, **A1 foi autorizada em 2026-11-23** e o `ECAP`, o peer e a CLI Rust foram
   entregues em 2026-12-03; falta executar a captura real, sem código em `planejamento-0.1.0/` (`AGENTS.md` §5, item 6).
3. O uso técnico do cliente foi autorizado pelo dono em 2026-12-04 (`LCLI-05` fechada por decisão);
   nenhum conteúdo do cliente é versionado, publicado ou redistribuído, e a distribuição de conteúdo
   segue congelada. Ignorar a árvore local é uma salvaguarda, não uma conclusão sobre titularidade.
4. ~~`RF-CLI` numerados com critério verificável~~ — **feito em 2026-11-25** (`docs/specs/requisitos.md`,
   7 `RF-CLI` + 5 `RNF-CLI`).
5. Anonimização conferida antes de qualquer captura ser aceita.

## 7. Próximas páginas
`docs/arquitetura/fronteira.md` e `docs/specs/captura-e-registro.md`. `docs/planos/plano-de-testes.md`
(E2E do cliente é Playwright, `AGENTS.md` §8) e `docs/roadmap/` (índice, `roadmap.md` e as 4 fatias)
já existem desde 2026-11-25 (`V`, 2026-11-29).
`docs/specs/propriedade-intelectual-e-distribuicao.md` já existe como registro; `LCLI-05` fechou por
decisão de uso em 2026-12-04.
