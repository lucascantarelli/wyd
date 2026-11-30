---
name: usar-memoria
description: Lê e grava a memória do projeto no MCP server-memory — entidade, observação atômica e relação — para a sessão seguinte retomar sem reinvestigar. Use no início de qualquer execução e no fim, antes de encerrar a tarefa.
---

# Usar memória

A memória do agente é um grafo no MCP `server-memory` (entidades, relações e observações). Ela
substitui os arquivos locais de memória: não existe mais `.agents/memory/` versionado nem ignorado.
Memória é **pista de retomada**, não fonte de verdade — o fato mora no documento dono.

## Quando usar

- **Sempre no início** de uma execução: issue, sistema, decisão ou retomada de PR.
- **Sempre no fim**, antes de encerrar: o que foi feito, o que ficou aberto, qual o próximo passo.
- Ao descobrir fato durável que a próxima sessão vai precisar (armadilha, caminho, decisão).

## Pré-requisitos

- `search_mcp_tools` confirma `server-memory` disponível; se não estiver, registre o bloqueio e siga
  com os documentos — nada no projeto depende do MCP para funcionar.
- Saber o sistema e o número da issue/PR, que dão o nome das entidades.

## Passos

1. **Leia antes de agir.** Comece pela visão barata: `read_graph` com `observationLimit: 0` — devolve
   nome, tipo e a contagem de observações de cada entidade, sem o corpo — e siga com `open_nodes` nos
   nomes que interessam. `search_nodes` casa nome, tipo **e** observação: entidade que não cita a
   palavra não volta (buscar `WYD` perde `issue:243`), então para pegar a família inteira consulte pelo
   prefixo do nome (`projeto:`, `sistema:`, `issue:`, `mcp:`). `read_graph` sem `observationLimit` só
   quando precisar do grafo inteiro — cresce com o uso e é caro.
2. **Nomeie a entidade por tipo e chave estável.** `projeto:WYD`, `sistema:wyd-db`,
   `issue:243`, `pr:243`, `skill:executar-issue`, `decisao:ADR-OPS-0010`. Nome inventado por sessão
   cria duplicata e o grafo perde utilidade.
3. **Grave observação atômica, com data e dono.** Uma frase, um fato:
   `2026-11-29: skills movidas para .agents/skills; dono do fluxo é ia-e-skills.md §4`.
   Sem data, sem dono ou com três fatos na mesma linha, a observação envelhece sem avisar.
4. **Ligue com relação em voz ativa.** `create_relations` com `relationType` como
   `pertence a`, `bloqueia`, `substitui`, `depende de`. Relação sem as duas pontas existentes não
   entra.
5. **Corrija em vez de acumular.** Fato que mudou: `add_observations` com a nova data e
   `delete_observations` na linha vencida. Memória com duas verdades é pior que memória vazia.
6. **Nunca grave segredo.** DSN, token, hash de jogador, senha e PIN ficam fora; descreva tipo e lugar.
7. **Feche a sessão com o estado real.** No fim: issue, PR, commit, checks, o que ficou aberto e o
   próximo passo. Se nada mudou, não invente observação.

## Onde mora o grafo

O grafo é um `.jsonl` fora do repositório; caminho, configuração e motivo de o caminho ter de ser
absoluto têm dono em `wyd-docs/docs/sistemas/wyd-ops/arquitetura/ia-e-skills.md` §4.3 — esta skill
cita, não repete.

Aviso operacional: escrita com `ENOENT` em `memory.lock` e leitura devolvendo grafo vazio em projeto
já executado são configuração errada, não grafo novo — confira `MEMORY_FILE_PATH` antes de recriar
entidade e reinicie o cliente depois de corrigir. O valor canônico e o motivo de ser absoluto são da
§4.3; a regra é que o `env` do config do cliente e a variável de usuário `MEMORY_FILE_PATH`
(ambiente do Windows) apontem para o **mesmo** arquivo — camadas divergentes abrem grafos diferentes
e a memória "desaparece" sem erro. Confira as duas antes de concluir que o grafo foi perdido;
relançar só o servidor não basta, o cliente lê a especificação na subida.

## Modelo mínimo do grafo

| Entidade | Tipo | Observações que valem |
|---|---|---|
| `projeto:WYD` | projeto | fase, branch padrão, dono dos números |
| `sistema:wyd-db` | sistema | estado de planejamento, crate, dashboard dono |
| `issue:243` | issue | título, sistema, skill principal, estado atual |
| `pr:243` | pull request | branch, checks, merge, o que ficou pendente |
| `skill:executar-issue` | skill | caminho do `<skill>/SKILL.md`, quando carregar |
| `decisao:ADR-*` | decisão | ID, dono, data e o que ela fecha |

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
