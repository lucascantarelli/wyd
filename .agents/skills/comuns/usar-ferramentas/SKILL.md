---
name: usar-ferramentas
description: Diz qual ferramenta prova cada tipo de trabalho no WYD — terminal, `make doc-build`, MCP `freebuff-memory` e `freebuff-sequential-thinking`, artefatos e whiteboards do Freebuff, subagentes em paralelo, integrações GitHub/Slack e branch/worktree. Use ao escolher ferramenta, ao provar resultado ou quando outra skill pedir MCP, integração ou fluxo de branch.
---

# Usar ferramentas

Ferramenta é fonte de evidência, não de autoridade. Uma skill não repete configuração de MCP nem lista
de integração: ela diz qual ferramenta prova o quê e delega o contrato para cá. Assim existe um lugar
para corrigir quando a ferramenta muda, e nenhuma skill carrega uma cópia vencida.

## Quando usar

- Antes de usar MCP, integração, subagente ou artefato em uma tarefa.
- Ao decidir como provar um resultado (compilar? rodar? medir? ler o canal?).
- Ao registrar no PR qual ferramenta produziu a evidência.
- Ao criar branch ou worktree para trabalho paralelo ou isolado.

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
   | código Rust/Next/Python | compila, lint, teste | terminal do projeto (`cargo`, `npm`, `python3`) |
   | infra | workflow válido, run, Compose | `gh`, `docker compose`, actionlint (CI) |
   | documentação | forma, links, âncoras, build | `make doc-build` (Zensical `--strict`) |
   | segurança | controle e negação | leitura do diff + teste de negação |
   | performance | antes/depois no mesmo cenário | medição local, não opinião |
   | fluxo de issue | issue, PR, run, board | integração GitHub ou `gh` |
   | notificação | mensagem no canal | integração Slack |
   | memória | retomada entre sessões | MCP `freebuff-memory` (`usar-memoria`) |
   | decomposição | plano revisável | MCP `freebuff-sequential-thinking` (`pensar-em-etapas`) |
 | pesquisa externa | fontes com URL | subagente `researcher-web` via `spawn_agents` |
 | decisão do dono ou escolha entre saídas razoáveis | opções com custo e recomendação | `ask_questions` |
 | rascunho visual | documento, quadro ou diagrama | `artifacts` (doc, whiteboard, design), `inline_visuals` |
   | tela | render e console | `preview` em `127.0.0.1` |

2. **GitHub é leitura primeiro.** `gh issue view`, `gh pr checks`, `gh run view --log-failed` ou a
   integração GitHub. Escrever (comentário, label, PR) é passo da skill de execução, com autorização
 do pedido; quando houver mais de uma conta conectada, pergunte qual antes de agir.
3. **Slack confirma o que o run prometeu.** Verde no `gh` não é mensagem entregue: leia o canal quando
   a issue fecha o ciclo. Enviar mensagem só quando o pedido autorizar.
4. **MCP não é documento.** `freebuff-sequential-thinking` organiza o plano e `freebuff-memory` guarda
   retomada; o fato aprovado vai para a página dona. Nada em `planejamento-0.1.0/` cita número de
 pensamento. Confirme a ferramenta com `search_mcp_tools` e chame com `call_mcp_tool`; se um
 servidor não aparecer, registre a ausência e siga com os documentos.
5. **Memória: ler antes, gravar depois.** `search_nodes`/`open_nodes` no início (`read_graph` com
 `observationLimit: 0` para a visão barata) e `add_observations` no fim, com data e dono. Fato
   vencido é corrigido, não acumulado; segredo nunca entra como observação.
6. **Navegador só quando o pedido é visual.** Render, console e rede para conferir tela com `preview`;
   autorização e contrato se provam no servidor e no teste, não no clique.
7. **Meça antes de afirmar ganho.** Sem baseline no mesmo cenário, o resultado é hipótese. Registre
   comando, ambiente e número.
8. **Uma fonte por alegação.** Se duas fontes divergem (run x canal, build x arquivo), a divergência é
   achado: registre as duas e investigue antes de concluir. `make doc-build` prova forma, links e
 âncoras; **não** prova que o texto está correto.
9. **Use o Freebuff sem virar dono do fato.** `load_tools` antes de chamar ferramenta nativa:
 - `artifacts`: criar/editar doc, slides, sheet, data, whiteboard, design, pdf ou vídeo pelo
 `call_tool`; whiteboard/design exige `load_tools` com o `kind`. Artefato é rascunho de sessão; a
 versão durável fica no repositório (Mermaid ou `.excalidraw` em `wyd-docs/docs/assets/diagramas/`).
 - `inline_visuals`: tabela, fluxo ou gráfico curto na resposta.
 - `preview`: portar o portal local em `127.0.0.1`; não substitui E2E.
 - `sites` e `templates`: não usar neste projeto (site é Zensical/GitHub Pages e a estrutura já
 existe).
 - `spawn_agents`: em paralelo, só `researcher-web` (leitura, até 6 frentes); não edita arquivos. Nomes do CLI/Fast/Projects (`file-picker`, `code-reviewer`, `browser-use`, `thinker-with-files-gemini`, `researcher`, `test-runner`, `git-curator`, `shell-runner`, `project-scout`) não são aceitos nesta instalação Desktop: a sonda de 2027-01-01 com `file-picker` devolveu `Agent "file-picker" is not available to spawn`.
 - `.agents/freebuff/README.md` é o índice RAG; não há RAG nativo no Freebuff.
10. **Registre no PR.** Skills carregadas, integrações tocadas e como foi verificado (comando ou
 ferramenta, não adjetivo). Ver os campos reais em `.github/pull_request_template.md`.
11. **Respeite o limite.** Sem segredo em argumento, log, issue, artifact ou chat; sem push, deploy ou
    mensagem externa sem pedido; sem instalar ferramenta global para uma tarefa isolada.

## Ferramentas

| Ferramenta | Papel | Limite |
|---|---|---|
| `freebuff-sequential-thinking` (`sequentialthinking`) | plano com revisão e ramificação | rascunho da sessão |
| `freebuff-memory` | memória entre sessões | pista; documento dono vence |
| `artifacts` / `inline_visuals` | rascunho visual na sessão | não é fonte de verdade |
| `preview` | conferir tela local | não substitui teste de servidor |
| `spawn_agents` (`researcher-web`) | pesquisa paralela | somente leitura; não edita; demais agentes do CLI/Fast/Projects não existem aqui |
| `ask_questions` | decisão do dono ou escolha entre opções | recomendada primeiro; para a execução até a resposta |
| `propose_hook` | oferecer hook de sessão | só quando o dono pedir; não substitui checagem |
| integração GitHub | issue, PR, run, board | escrito só no fluxo da issue e com pedido |
| integração Slack | notificação do CI | leitura antes de afirmar entrega |
| `search_mcp_tools` / `search_integration_tools` | descobrir ferramenta disponível | catálogo, não prova |
| terminal (`cargo`, `npm`, `python3`, `make`) | compilar, testar, medir, buildar docs | saída e código de retorno reais |
| `.agents/skills/` + `cloud_read_skill` | instrução de execução | citar o dono, não virar verdade |

Configuração de MCP é do cliente, não do repositório; o inventário fica em
`wyd-docs/docs/sistemas/wyd-ops/arquitetura/ia-e-skills.md` §3. Skills cloud são 12 conectadas, 4
declaráveis (`finishing-a-development-branch`, `frontend-design`, `skill-creator`, `writing-plans`).

## Branch e worktree

- **Branch:** saia de `develop`; nome `feat/<issue>-<slug>` ou `fix/<issue>-<slug>`; um assunto por
 commit; nunca commit direto em `develop`. Commit e push só com pedido explícito (`AGENTS.md` §5.9).
- **Worktree:** use quando houver mais de um agente ou precisar trocar de branch sem esconder
 alterações. Primeiro faça commit ou stash da árvore suja — worktree novo não herda alterações não
 commitadas nem arquivos ignorados.

```bash
 git worktree add -b feat/<issue>-<slug> ../wyd-<slug> develop
 git worktree list
 git worktree remove ../wyd-<slug> # após merge ou abandono
```

- Cada worktree tem `target/`/`node_modules/` próprios e precisa do seu `.env`; banco, portas e Docker
 continuam compartilhados se você não os isolar. A mesma branch não abre em dois worktrees.
- Não crie worktree sobre árvore suja sem antes resolver o estado atual; registre no PR qual worktree
 ou branch foi usado.

## Como verificar

| Alegação | Prova |
|---|---|
| ferramenta existe | `search_mcp_tools` / `search_integration_tools` consultados |
| resultado medido | comando, saída e ambiente |
| notificação entregue | mensagem lida no canal |
| memória atualizada | `add_observations` com data ao fim |
| sem segredo | busca no que foi registrado |
| integração usada | campo correspondente no template do PR |

## Quando parar e perguntar

- A ferramenta exige conta, permissão, instalação ou custo novo.
- O dado é de conta pessoal e o pedido não autorizou acesso.
- A ação externa escreve, publica, envia ou apaga.
- A única prova possível é humana (cliente, servidor de jogo, teste do dono).

## Armadilhas

- **Configurar MCP dentro de skill**: duas fontes e nenhum controlo versionado.
- **Dizer "testei"** sem comando e sem saída.
- **Tratar memória como fonte de verdade.**
- **Afirmar notificação** sem ler o canal.
- **Usar navegador** para provar autorização que só o servidor prova.
- **Colar token ou DSN** em argumento, log, issue, artifact ou memória.
- **Esquecer que worktree não herda `.env`** nem dependências instaladas.
