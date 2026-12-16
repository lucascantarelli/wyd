# wyd-client — visão geral

> Pergunta: "o que o `wyd-client` faz e como o cliente real se transforma em prova?"
> Público: Desenvolvedor novo, pesquisa (RE) e QA
> Dono: equipe do wyd-client

**Estado:** proposto.

O `wyd-client` tem duas responsabilidades: **medir o cliente real** — build, arquivos e tráfego —
para produzir prova datada e anonimizada, e **distribuir** o cliente (patch, configuração e
artefatos) quando houver launcher.

## O que ele não faz

| Fora | Dono |
|---|---|
| layout do fio e opcode | `wyd-protocol` |
| manifesto e aplicação de patch | `wyd-launcher` |
| hospedagem do artefato | `wyd-ops` |
| login e conta | `wyd-portal` / `wyd-net` |
| regra de jogo | `wyd-core` / `wyd-sim` |

## Como a captura funciona

O processo é **decidido** em `LPRT-10` e o procedimento operacional é do `wyd-protocol`
(`goldens/como-capturar.md`). O endpoint local é o `ECAP`, separado do endpoint de produção (`EPROD`);
o contrato está em `../../wyd-server/docs/specs/endpoint-de-captura.md`. O peer de A1 foi decidido em C,
mas a condição foi reprovada na medição: a captura usa o peer da opção A. Uma captura só vale como prova quando entrega, juntas: o fluxo de bytes por sentido,
a ficha de origem preenchida, a anonimização de conta/nome/IP e uma segunda leitura. Captura feita não
é captura aceita.

Origem da `KeyWord` (`LPRT-03`) e encoding/terminador de texto (`LPRT-06`) fecharam em 2026-12-16 como
decisão de escopo/registro, com a seleção e entrada em cena implementadas e provadas no e2e do
`wyd-server`; a captura real do `WYD.exe` segue evidência operacional pendente. O build-alvo foi
**decidido** (`LPRT-09`, cliente 7662 + SHA-256). **Nenhuma captura existe**.

**A1 autorizada (resposta A):** o dono autorizou implementar o peer da opção A, o `ECAP` e a
CLI, e executar a captura A1. O ECAP e o peer A1 existem em `crates/wyd-server`; a CLI `wyd-captura`
foi restaurada em `wyd-client/tools/` em 2026-12-15; a captura real não foi executada. A segunda
leitura será assinada por **Lucas Cantarelli** (dono do produto), que **não é o operador**; o dono do
`wyd-protocol` é suplente e o nome do operador entra na ficha. `LCLI-03`/`LPRT-03`/`LPRT-06` fecharam
em 2026-12-16 como decisão de escopo/registro; a captura A1 e a segunda leitura seguem pendentes para
golden.

## Uso e distribuição

Nenhum direito de redistribuição é inferido da cópia local. O dono declarou o uso técnico do cliente 7662 **autorizado**, sem pedido formal, e a decisão de uso foi fechada —
**não** como evidência documental do titular. A distribuição de conteúdo do cliente continua
**congelada**: o pacote de decisão e o runbook estão em
`specs/pacote-de-decisao-captura-a1.md` (`planejamento-0.1.0/wyd-client/docs/specs/pacote-de-decisao-captura-a1.md`).
O inventário item a item está em `specs/inventario-da-arvore.md`. `LCLI-05` fechou por decisão de uso; `LCLI-02` fechou como decisão de conteúdo e verificação (`../registro-do-cliente.md` §5.1), sem liberar
distribuição. Conteúdo do cliente não deve ser incluído em patch público, release, site ou outro
artefato publicado. A árvore local ignorada pelo Git é uma salvaguarda; não prova titularidade nem
concede licença.

## O que já foi medido

A árvore local do cliente tem 7.147 arquivos e 567 MB, com um pacote de 192.652.447 bytes; nada
disso está versionado no git e nada disso é prova de protocolo. O inventário item a item, com 7.147
caminhos e hashes, está em `specs/inventario-da-arvore.md` (`planejamento-0.1.0/wyd-client/docs/specs/inventario-da-arvore.md`).
O registro de identidade e totais permanece em `registro-do-cliente.md` — esta página não repete os números.

Os dois catálogos binários de item estão decodificados campo a campo: `ItemList.bin` (6.500 slots de
140 B) e `Itemname.bin` (3.163 registros de 68 B) têm layout, codificação, domínio de valor e
anomalias em `specs/formato-itemlist-e-itemname.md` (`planejamento-0.1.0/wyd-client/docs/specs/formato-itemlist-e-itemname.md`). O que
segue sem prova ali é a semântica dos enums do motor — `LCLI-06`.

O `InitItem.bin` (768 B, 96 unidades de 8 B, valores complementados) tem estrutura **e semântica**
fechadas em `specs/formato-inititem.md` (`planejamento-0.1.0/wyd-client/docs/specs/formato-inititem.md`): `STRUCT_INITITEM`
(`Basedef.h:1188`) declara `PosX`, `PosY`, `ItemIndex` e `Rotate`, e `CreateItem` (`TMSrv/Server.cpp:7961`)
cria item de chão. `c0`/`c1` são coordenadas, não índices; `c2` é o item; `c3` é a rotação. Não é loja
de NPC, não é registro de minimapa, não é eixo de classe, e as divisões `4 × 24` e `6 × 16` estão
refutadas. `LCLI-07` fechou; o ângulo visual de `Rotate` `0…3` fica aberto sem bloquear o
seed. A frente de decodificação fechou com `LCLI-06` e `LCLI-07`.

## Limite desta documentação

- Não afirma comportamento do jogo nem layout do fio: isso vem de captura, não de leitura de pasta.
- Não publica conteúdo do cliente sem autorização documentada; titularidade e escopo de uso
  permanecem perguntas de `LCLI-05`.
## Decisões em aberto

`LCLI-02` fechou — `Q-CLI-2` = A executada com lista medida, manifesto e verificador (`registro-do-cliente.md` §5.1); `LCLI-03` fechou em 2026-12-16 como decisão de escopo/registro, com QA definido (**Lucas Cantarelli**, que não é o operador) e a primeira ficha assinada com o nome do operador ainda como evidência operacional pendente; `LCLI-05` fechou por decisão de uso, sem pedido formal e sem evidência documental do titular, com `Q-IP-3`–`Q-IP-6` decididas e o pedido de `Q-IP-1`/`Q-IP-2` arquivado; a distribuição de conteúdo segue congelada. As perguntas estão em Decisões do `wyd-client` (`planejamento-0.1.0/wyd-client/docs/proposta-decisoes-client.md`); `LCLI-01` fechou com `LPRT-09` e não é duplicada. O estado de cada lacuna continua em `lacunas.md`.

## Mapa de páginas

Este mapa garante que toda página de `docs/` seja alcançável a partir deste índice; a pasta dona continua sendo a fonte do conteúdo.

### raiz

- [Módulos do `wyd-client` — detalhamento](modulos.md)

### arquitetura

- [componentes](arquitetura/componentes.md)

### arquitetura/adr

- [ADR-CLI-0001 — Uso e distribuição (Q-IP-3..Q-IP-6)](arquitetura/adr/adr-cli-0001-uso-distribuicao.md)
- [ADRs — `wyd-client`](arquitetura/adr/index.md)

### planos

- `programa-de-captura` (`planejamento-0.1.0/wyd-client/docs/planos/programa-de-captura.md`)

### specs

- `Mapa de funcionalidades do cliente WYD` (`planejamento-0.1.0/wyd-client/docs/specs/mapa-de-funcionalidades.md`)
- `requisitos` (`planejamento-0.1.0/wyd-client/docs/specs/requisitos.md`)
