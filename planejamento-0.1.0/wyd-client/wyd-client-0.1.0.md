# wyd-client 0.1.0 — estado em 2026-12-21

> Pergunta: "o que o `wyd-client` entrega, o que ele mede do cliente real e como essa medição vira prova sem inventar dado?"
> Público: Produto, arquitetura, pesquisa (RE) e equipe do `wyd-client`
> Dono: equipe do `wyd-client`
> Base: `lacunas.md`; `registro-do-cliente.md`; `docs/specs/requisitos.md`; `AGENTS.md` §3/§5/§6
> Revisado em: 2026-12-21

**Estado:** planejamento ativo (2026-12-21). A frente de captura existe como processo e ferramenta; há
capturas reais executadas em 2026-12-20/21 (34 sessões com bruto, 6 completas, **0 aceitas**;
`registro-do-cliente.md` §7.3). Não há crate `crates/wyd-client`: o cliente é a árvore local
`wyd-client/files/`, ignorada pelo git, e a ferramenta é a CLI versionada em `wyd-client/tools/`
(crate `wyd-captura`, membro do workspace desde 2026-12-11, no `make` e no CI). Os **7 `RF-CLI` + 5
`RNF-CLI`** estão em `docs/specs/requisitos.md`. Em **2026-12-16** `LCLI-03` fechou como decisão de
escopo/registro junto com `LPRT-03`/`LPRT-06`, com o fluxo CPSock de seleção/entrada em cena provado no
e2e com PostgreSQL real; a segunda leitura independente e o golden seguem pendentes.

O que fechou depois de 2026-12-01: `LCLI-06` e `LCLI-07` em 2026-12-03 (semântica dos enums do
`ItemList` e papel das colunas do `InitItem.bin`, provados na referência do servidor) e `LCLI-05` em
2026-12-04 (uso técnico do cliente 7662 autorizado pelo dono; publicação e redistribuição de conteúdo
continuam congeladas). `LCLI-04` foi decidida em 2026-11-23 (opção A) e executada: o `ECAP`, o peer de
A1 e a CLI foram entregues em 2026-12-03. **`LCLI-03` fechou em 2026-12-16 como decisão de
escopo/registro**; as capturas reais de 2026-12-20/21 têm ficha datada, operador e hash, mas falta a
segunda leitura independente e o golden (`registro-do-cliente.md` §7.3).

**Poda de 2026-12-14:** 8 páginas saíram (o roadmap `WYDCLI-F0`–`F3` com `index.md` e `roadmap.md`,
`docs/planos/metricas.md` e `docs/planos/plano-de-testes.md`); o motivo e a lista estão em
o corte documental §8.20. Restam **22** páginas nesta pasta.

## 1. O que ele faz

Duas coisas, nesta ordem de maturidade:

1. **Frente de captura e registro** — mede o cliente real (build, arquivos, tráfego) e entrega
   prova datada e anonimizada, no processo de `LPRT-10`, para que `wyd-protocol` e `wyd-db` não
   afirmem byte por estimativa.
2. **Distribuição de cliente** — patch, arquivos de configuração e artefatos que o launcher aplica
   (`strdef.bin`, assets, patch). A lista do patch está fechada (`LCLI-02`); a distribuição de
   conteúdo segue congelada.

O que ele **não** é: fonte de verdade. O `referência do jogo` e a árvore local do cliente são referência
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

## 4. Estado medido

| Medida | Valor | Fonte |
|---|---:|---|
| Arquivos do cliente na máquina | 7.147 | `registro-do-cliente.md` §3 (`V`, 2026-11-22) |
| Tamanho da árvore local | 567 MB | idem |
| Pacote compactado | 192.652.447 bytes | idem |
| Arquivos versionados em `wyd-client/` | 6 | `registro-do-cliente.md` §2 (`V`, 2026-12-07) |
| Capturas registradas | 0 | nenhuma ficha de origem existe |
| Páginas desta pasta | 22 | `find planejamento-0.1.0/wyd-client -name '*.md'` (2026-12-14) |

Números do cliente e dos binários moram em `registro-do-cliente.md`; esta página não os repete.

## 5. O que falta

`lacunas.md` §1: das **7** lacunas, **7** estão fechadas e **0** estão bloqueadas.

- **`LCLI-03` — fechada em 2026-12-16 como decisão de escopo/registro.** O fluxo CPSock de seleção e
  entrada em cena foi implementado e provado no e2e com PostgreSQL real; QA designado: **Lucas
  Cantarelli** (dono do produto), que não é o operador; quem captura não assina. Falta a primeira ficha
  datada com o nome do operador como evidência operacional para golden.
- **`LPRT-03` e `LPRT-06`** (herdadas do `wyd-protocol`) fecharam em 2026-12-16 como decisão de
  escopo/registro; a captura A1 e a segunda leitura seguem pendentes para golden.

`docs/planos/programa-de-captura.md` e `docs/planos/roteiro-manual-de-captura-a1.md` descrevem a
captura; ambos são proposta escrita e não executada. `docs/referencia/captura-e-cliente-referência.md`
(2026-12-14) registra o que a referência ainda explica, como `H`.

## 6. Verificação para sair do papel

1. Registro medido do cliente (feito em 2026-11-22) e primeira captura datada com ficha.
2. Ferramenta de captura entregue em `wyd-client/tools/`: `ECAP`, peer de A1 e CLI, desde
   2026-12-03. Falta executar a captura real.
3. Uso técnico autorizado pelo dono em 2026-12-04 (`LCLI-05`); nenhum conteúdo do cliente é
   versionado, publicado ou redistribuído.
4. Anonimização conferida antes de qualquer captura ser aceita.
5. Segunda leitura por pessoa diferente de quem capturou (`LCLI-03`).

## 7. Onde está cada fato

| Fato | Dono |
|---|---|
| número do cliente, hashes e inventário | `registro-do-cliente.md` |
| lacuna, dono e prazo | `lacunas.md` |
| requisito e critério verificável | `docs/specs/requisitos.md` |
| formato dos binários decodificados | `docs/specs/formato-*.md` |
| captura: programa, roteiro e guias | `docs/planos/programa-de-captura.md`, `roteiro-manual-de-captura-a1.md`, `guias-de-captura.md` |
| uso, direitos e distribuição | `docs/specs/propriedade-intelectual-e-distribuicao.md` |
| pergunta ainda em proposta | `docs/proposta-decisoes-client.md` |
| contagem e estado por sistema | `planejamento-0.1.0/wyd-0.1.0.md` §1 |

Sem plano de camadas nesta pasta: a ordem de produção do sistema vive em
`wyd-ops/docs/planos/planejamento-do-projeto.md`, e o gap em `GAP_INVENTORY.md`.
