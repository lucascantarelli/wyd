---
name: usar-mcp
description: Usa os MCPs do projeto — lê e grava a memória em freebuff-memory (entidade, observação atômica, relação) e decompõe trabalho em etapas revisáveis em freebuff-sequential-thinking — para retomar sem reinvestigar e planejar sem perdicão. Use no início e no fim de toda execução e quando a tarefa tiver três ou mais etapas dependentes.
---

# Usar MCP

Os dois servidores MCP são caderno de trabalho, não fonte de verdade: o fato mora no documento dono.
`freebuff-memory` guarda a retomada entre sessões; `freebuff-sequential-thinking` organiza o plano com
revisão e ramificação.

## Quando usar

- **Memória, sempre:** no início da execução (issue, sistema, decisão, retomada de PR) e no fim, antes
  de encerrar.
- **Raciocínio:** trabalho com três ou mais etapas dependentes, escopo ainda confuso, causa desconhecida
  ou decisão com trade-off em que voltar atrás no meio é provável. Tarefa de um passo não pede MCP.

## Pré-requisitos

- `search_mcp_tools` confirma `freebuff-memory` (`read_graph`, `open_nodes`, `search_nodes`,
  `create_entities`, `add_observations`, `create_relations`, `delete_*`) e
  `freebuff-sequential-thinking` (`sequentialthinking`); a chamada é por `call_mcp_tool`.
- Se um servidor não responder, registre o bloqueio e siga com os documentos: nada no projeto depende
  do MCP para funcionar.
- Saber o sistema e o número da issue/PR (dão o nome das entidades) e o objetivo em uma frase.

## Passos — memória

1. **Leia antes de agir.** `read_graph` com `observationLimit: 0` é a visão barata (nome, tipo,
   contagem). Siga com `open_nodes` nos nomes que interessam. `search_nodes` casa nome, tipo **e**
   observação: consulte pelo prefixo (`projeto:`, `sistema:`, `issue:`). `read_graph` sem
   `observationLimit` só quando precisar do grafo inteiro — cresce com o uso e é caro.
2. **Nomeie por tipo e chave estável.** `projeto:WYD`, `sistema:wyd-db`, `issue:243`, `pr:243`,
   `skill:executar-issue`, `decisao:ADR-OPS-0001`. Nome inventado por sessão cria duplicata.
3. **Grave observação atômica, com dono.** Uma frase, um fato:
   `skill:usar-mcp — dono do fluxo é ia-e-skills.md §4.3`. Sem dono ou com três fatos na mesma linha,
   a observação fica ambígua.
4. **Ligue com relação em voz ativa.** `create_relations` com `pertence a`, `bloqueia`, `substitui`,
   `depende de`; as duas pontas precisam existir.
5. **Corrija em vez de acumular.** Fato vencido: `add_observations` com a linha nova e
   `delete_observations` na antiga. `create_entities` não atualiza entidade existente; para apagar
   entidade, `delete_entities`.
6. **Nunca grave segredo.** DSN, token, hash de jogador, senha e PIN ficam fora; descreva tipo e lugar.
7. **Feche a sessão com o estado real.** Issue, PR, commit, checks, o que ficou aberto e o próximo
   passo. Se nada mudou, não invente observação.

## Passos — raciocínio em etapas

1. **Estime o total.** `totalThoughts` é estimativa inicial; ajuste para cima ou para baixo.
2. **Um passo, uma decisão.** `thought` curto: o que se sabe, o que se decide e o que isso muda.
3. **Revise em vez de reescrever a história.** Passo errado: `isRevision: true` +
   `revisesThought: <n>`. Um texto novo esconde o erro de quem retoma.
4. **Ramine alternativa.** `branchFromThought` + `branchId` compara caminhos sem apagar a linha
   principal; escolha com critério explícito (escopo, custo, prova).
5. **Feche com prova.** O último passo diz qual comando ou arquivo prova a decisão;
   `nextThoughtNeeded: false` só quando isso existir.
6. **Escreva o resultado fora do MCP.** Plano aprovado vai para o comentário da issue, o PR ou a página
   dona. Nada em `planejamento-0.1.0/` cita "pensamento 3" como evidência.

### Sequência típica de uma issue

1. Escopo: o que a issue entrega e o que fica fora, lido da página.
2. Dono: qual documento guarda o fato que a mudança toca.
3. Skills: qual `<skill>/SKILL.md` ler inteiro antes do primeiro edit.
4. Prova: qual comando fecha o DoD.
5. Risco: o que pode quebrar em outro sistema.
6. Revisão: se o passo 2 estava errado, `isRevision` + `revisesThought: 2`.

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

## Como verificar

| Alegação | Prova |
|---|---|
| memória lida antes | `read_graph` com `observationLimit: 0` no começo e `open_nodes` nos nomes da família |
| memória atualizada no fim | `add_observations` com data e próximo passo |
| sem duplicata | `search_nodes` antes de `create_entities`; entidade existente recebe observação |
| sem segredo | nenhuma observação com valor de credencial |
| memória não contradiz o repo | página dona aberta quando a observação e o arquivo divergirem |
| plano revisável | sequência de `sequentialthinking` com números e revisões |
| plano virou artefato | comentário da issue, PR ou página dona com as etapas |
| decisão tem prova | último passo nomeia comando/arquivo e ele foi executado |
| alternativa considerada | `branchFromThought`/`branchId` quando havia trade-off |

## Quando parar e perguntar

- A memória contradiz o documento dono: a página vence e a observação é corrigida. Se a divergência
  for sobre decisão, pare e pergunte ao dono.
- O grafo está indisponível: siga com os documentos e registre que a memória não foi lida.
- A decisão é do dono (arquitetura, escopo, nomenclatura, custo): pare no passo que identificou isso.
- O plano depende de dado que não existe medido: vira lacuna, não passo inventado.

## Armadilhas

- **Usar memória ou pensamento como fonte de verdade** em PR, issue ou documento.
- **Gravar credencial** ou dado de jogador.
- **Sessão que termina sem gravar nada** — a próxima recomeça do zero.
- **`read_graph` inteiro a cada passo** — a visão barata é `observationLimit: 0`.
- **`create_entities` com nome existente** — a entidade é ignorada e a observação não entra.
- **Usar o MCP para reescrever o pedido** em dez passos sem decidir nada.
- **Guardar o plano só no histórico** e não no comentário/PR.
- **Ramo aberto sem escolha** — duas alternativas vivas confundem a execução.
