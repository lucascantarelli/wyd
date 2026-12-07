---
name: usar-ferramentas
description: Diz qual ferramenta prova cada tipo de trabalho no WYD — MCP, integração GitHub/Slack, terminal, navegador e medição — e como registrar a evidência sem duplicar configuração em cada skill. Use ao escolher ferramenta, ao provar resultado ou quando outra skill pedir MCP, integração ou monitoramento.
---

# Usar ferramentas

Ferramenta é fonte de evidência, não de autoridade. Uma skill não repete configuração de MCP nem lista de
integração: ela diz qual ferramenta prova o quê e delega o contrato para cá. Assim existe um lugar para
corrigir quando a ferramenta muda, e nenhuma skill carrega uma cópia vencida.

## Quando usar

- Antes de usar MCP, integração ou navegador em uma tarefa.
- Ao decidir como provar um resultado (compilar? rodar? medir? ler o canal?).
- Ao registrar no PR qual ferramenta produziu a evidência.
- Quando uma skill de execução ou revisão aponta "ferramentas" e você precisa do contrato.

## Quando não usar

- A ferramenta já está no passo da skill de trabalho: siga o passo.
- A tarefa é decidir arquitetura ou conteúdo: a ferramenta só ajuda a medir, não decide.

## Pré-requisitos

- `search_mcp_tools` e `search_integration_tools` consultados antes de dizer que algo não existe.
- Saber se o dado é público, do repositório ou de conta pessoal: conta pessoal só com autorização.
- Nome do que se quer provar escrito em uma frase.

## Passos

1. **Escolha pelo tipo de prova**, não pela ferramenta disponível:

   | Trabalho | Prova mínima | Ferramenta |
   |---|---|---|
   | código Rust/Python/Next | compila, lint, teste | terminal do projeto |
   | infra | workflow válido, run, Compose | `gh`, `docker compose`, actionlint |
   | documentação | forma, link, build | `make gate-fast` / `make gate` |
   | segurança | controle e negação | leitura do diff + teste de negação |
   | performance | antes/depois no mesmo cenário | medição local, não opinião |
   | fluxo de issue | issue, PR, run, board | integração GitHub |
   | notificação | mensagem no canal | integração Slack |
   | memória | retomada entre sessões | MCP `server-memory` |
   | decomposição | plano revisável | MCP `sequential-thinking` |
   | tela | render e console | navegador do preview |

2. **GitHub é leitura primeiro.** `gh issue view`, `gh pr checks`, `gh run view --log-failed`. Escrever
   (comentário, label, PR) é passo da skill de execução, com autorização do pedido.
3. **Slack confirma o que o run prometeu.** Verde no `gh` não é mensagem entregue: leia o canal quando a
   issue fecha o ciclo. Enviar mensagem só quando o pedido autorizar.
4. **MCP não é documento.** `sequential-thinking` organiza o plano e `server-memory` guarda retomada; o
   fato aprovado vai para a página dona. Nada em `planejamento-0.1.0/` cita número de pensamento.
5. **Memória: ler antes, gravar depois.** `search_nodes` no início e `add_observations` no fim, com data e
   dono. Fato vencido é corrigido, não acumulado; segredo nunca entra como observação.
6. **Navegador só quando o pedido é visual.** Render, console e rede para conferir tela; autorização e
   contrato se provam no servidor e no teste, não no clique.
7. **Meça antes de afirmar ganho.** Sem baseline no mesmo cenário, o resultado é hipótese. Registre
   comando, ambiente e número.
8. **Uma fonte por alegação.** Se duas ferramentas divergem (run x canal, gate x build), a divergência é
   achado: registre as duas e investigue antes de concluir.
9. **Registre no PR.** Skill obrigatória, complementar, MCP usado, integração tocada e como foi
   verificado — nome de comando ou ferramenta, não adjetivo.
10. **Respeite o limite.** Sem segredo em argumento, log, issue ou chat; sem push, deploy ou mensagem
    externa sem pedido; sem instalar ferramenta global para uma tarefa isolada.

## Ferramentas

| Ferramenta | Papel | Limite |
|---|---|---|
| `sequential-thinking` | plano com revisão e ramificação | rascunho da sessão |
| `server-memory` | memória entre sessões | pista; documento dono vence |
| integração GitHub | issue, PR, run, board | escrito só no fluxo da issue |
| integração Slack | notificação do CI | leitura antes de afirmar entrega |
| `search_integration_tools` | descobrir ação disponível | catálogo, não prova |
| terminal | compilar, testar, medir, gate | saída e código de retorno reais |
| navegador/preview | conferir tela e console | não substitui teste de servidor |

Configuração de MCP é do cliente, não do repositório; o inventário fica em
`wyd-docs/docs/sistemas/wyd-ops/arquitetura/ia-e-skills.md` §3.

## Como verificar

| Alegação | Prova |
|---|---|
| ferramenta existe | `search_mcp_tools`/`search_integration_tools` consultados |
| resultado medido | comando, saída e ambiente |
| notificação entregue | mensagem lida no canal |
| memória atualizada | `add_observations` com data ao fim |
| sem segredo | busca no que foi registrado |
| integração usada | nome no registro do PR |

## Quando parar e perguntar

- A ferramenta exige conta, permissão, instalação ou custo novo.
- O dado é de conta pessoal e o pedido não autorizou acesso.
- A ação externa escreve, publica, envia ou apaga.
- A única prova possível é humana (cliente, servidor de jogo, teste do dono).

## Armadilhas

- **Configurar MCP dentro de skill**: duas fontes e nenhum gate olhando.
- **Dizer "testei"** sem comando e sem saída.
- **Tratar memória como fonte de verdade.**
- **Afirmar notificação** sem ler o canal.
- **Usar navegador** para provar autorização que só o servidor prova.
- **Colar token ou DSN** em argumento, log ou issue.
