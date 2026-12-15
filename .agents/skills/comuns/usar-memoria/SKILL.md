---
name: usar-memoria
description: Lê e grava a memória do projeto no MCP freebuff-memory — entidade, observação atômica e relação — para a sessão seguinte retomar sem reinvestigar. Use no início de qualquer execução e no fim, antes de encerrar a tarefa.
---

# Usar memória

A memória do agente é um grafo no MCP `freebuff-memory` (entidades, relações e observações). Memória
é **pista de retomada**, não fonte de verdade — o fato mora no documento dono.

## Quando usar

- **Sempre no início** de uma execução: issue, sistema, decisão ou retomada de PR.
- **Sempre no fim**, antes de encerrar: o que foi feito, o que ficou aberto, qual o próximo passo.
- Ao descobrir fato durável que a próxima sessão vai precisar (armadilha, caminho, decisão).

## Pré-requisitos

- `search_mcp_tools` confirma `freebuff-memory` disponível; a ferramenta é chamada por
 `call_mcp_tool`. Se o servidor não estiver disponível, registre o bloqueio e siga com os documentos
  — nada no projeto depende do MCP para funcionar.
- Saber o sistema e o número da issue/PR, que dão o nome das entidades.

## Passos

1. **Leia antes de agir.** Comece pela visão barata: `read_graph` com `observationLimit: 0` devolve
   nome, tipo e a contagem de observações de cada entidade, sem o corpo. Siga com `open_nodes` nos
   nomes que interessam. `search_nodes` casa nome, tipo **e** observação: entidade que não cita a
   palavra não volta (buscar `WYD` perde `issue:243`), então para pegar a família inteira consulte
   pelo prefixo do nome (`projeto:`, `sistema:`, `issue:`). `read_graph` sem `observationLimit` só
   quando precisar do grafo inteiro — cresce com o uso e é caro.
2. **Nomeie a entidade por tipo e chave estável.** `projeto:WYD`, `sistema:wyd-db`,
   `issue:243`, `pr:243`, `skill:executar-issue`, `decisao:ADR-OPS-0001`. Nome inventado por sessão
   cria duplicata e o grafo perde utilidade.
3. **Grave observação atômica, com dono.** Uma frase, um fato:
   `skill:usar-memoria — dono do fluxo é ia-e-skills.md §4`.
   Sem dono ou com três fatos na mesma linha, a observação fica ambígua.
4. **Ligue com relação em voz ativa.** `create_relations` com `relationType` como
   `pertence a`, `bloqueia`, `substitui`, `depende de`. Relação sem as duas pontas existentes não
   entra.
5. **Corrija em vez de acumular.** Fato que mudou: `add_observations` com a observação nova e
   `delete_observations` na linha vencida. Memória com duas verdades é pior que memória vazia.
 `create_entities` não atualiza entidade existente: use `add_observations`; para apagar uma entidade
 inteira, `delete_entities`.
6. **Nunca grave segredo.** DSN, token, hash de jogador, senha e PIN ficam fora; descreva tipo e lugar.
7. **Feche a sessão com o estado real.** No fim: issue, PR, commit, checks, o que ficou aberto e o
   próximo passo. Se nada mudou, não invente observação.

## Onde mora o grafo

O grafo é do servidor MCP no dispositivo do cliente (`BritoCantarelli`), **fora do repositório** — não
há arquivo `.jsonl` versionado nem configuração de MCP em `.agents/` ou `.freebuff/`. Configuração e
caminho são do cliente; o contrato e o inventário das ferramentas estão em
`wyd-docs/docs/sistemas/wyd-ops/arquitetura/ia-e-skills.md` §3 e §4.3. Se o servidor aparecer vazio
num projeto já usado, confira com `read_graph(observationLimit: 0)` e registre o estado no fim; não
presuma que o grafo foi perdido nem tente recriar configuração do cliente por conta própria.

## Modelo mínimo do grafo

| Entidade | Tipo | Observações que valem |
|---|---|---|
| `projeto:WYD` | projeto | fase, branch padrão, dono dos números |
| `sistema:wyd-db` | sistema | estado de planejamento, crate, dashboard dono |
| `issue:243` | issue | título, sistema, skill principal, estado atual |
| `pr:243` | pull request | branch, checks, merge, o que ficou pendente |
| `skill:executar-issue` | skill | caminho do `<skill>/SKILL.md`, quando carregar |
| `decisao:ADR-*` | decisão | ID, dono, data e o que ela fecha |

## Ferramentas confirmadas

`search_mcp_tools`, `open_nodes` (`names`, `observationLimit`), `search_nodes` (`query`, `limit`,
`observationLimit`), `read_graph` (`entityTypes`, `observationLimit`), `create_entities`,
`add_observations`, `create_relations`, `delete_entities`, `delete_observations`, `delete_relations`.

## Como verificar

| Alegação | Prova |
|---|---|
| memória lida antes | `read_graph` com `observationLimit: 0` no começo da sessão, e `open_nodes` nos nomes da família |
| memória atualizada no fim | `add_observations` com data e próximo passo |
| sem duplicata | `search_nodes` antes de `create_entities`; entidade existente recebe observação |
| sem segredo | nenhuma observação com valor de credencial |
| memória não contradiz o repo | página dona aberta quando a observação e o arquivo divergirem |

## Quando parar e perguntar

- A memória contradiz o documento dono: a página vence e a observação é corrigida. Se a divergência
  for sobre decisão, pare e pergunte ao dono.
- O grafo está indisponível: siga o trabalho com os documentos e registre que a memória não foi lida.

## Armadilhas

- **Usar memória como fonte de verdade** em PR, issue ou documento.
- **Gravar credencial** ou dado de jogador.
- **Sessão que termina sem gravar nada** — a próxima recomeça do zero e reinvestiga.
- **`read_graph` inteiro a cada passo** — sem `observationLimit: 0` ele gasta contexto com o corpo de
todas as observações; a visão barata é `read_graph(observationLimit: 0)`.
- **Chamar `create_entities` com nome existente** — a entidade é ignorada e a observação não entra.
