# Freebuff — índice de consulta do agente (RAG do projeto)

> Pergunta: "o que o agente deve ler antes de agir, quais ferramentas do Freebuff existem e como usar cada uma neste projeto?"
> Público: agentes de IA que trabalham no repositório WYD
> Dono: `wyd-ops` (organização) + arquitetura

**Estado:** aceito.

Em caso de divergir de `AGENTS.md` ou do documento dono, vale o dono.

## 1. Ordem de leitura (RAG)

| Assunto | Dono |
|---|---|
| regras do repositório e invariantes | `AGENTS.md` |
| estado atual e pendências | `planejamento-0.1.0/GAP_INVENTORY.md` |
| aceite dos oito planos e decisões | `planejamento-0.1.0/checklist-aceite-donos.md` |
| plano de cada sistema | `planejamento-0.1.0/README.md` §1 (índice mestre dos planos e fases) |
| documentação publicada | `wyd-docs/docs/sistemas/<sistema>/` |
| skills do projeto | `.agents/skills/README.md` |
| prompts de análise | `.agents/prompts/README.md` |
| captura do cliente | `planejamento-0.1.0/wyd-client/docs/planos/programa-de-captura.md` |
| ADRs | `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md` |

Não existe recurso nativo de RAG no Freebuff: `AGENTS.md` é o texto sempre carregado (instruções do
projeto) e os documentos acima são os donos. Não copie número ou regra para cá; aponte o dono.

A verificação local de documentação é `make doc-build` (Zensical `--strict`: link e âncora). O gate de
domínios do `wyd-ops` (`gate full`, chamado pelo action `docs-check`) não está disponível nesta árvore
porque o pacote `wyd-ops` foi removido no commit `6f0c0e4b`; o bloqueio é `T-5` em `testes-analise.md`
§7/§9 e `GAP_INVENTORY.md` §Revisão de 2026-12-23. Não escreva que `make doc-build` valida skills,
layout ou lacunas até o gate voltar.

## 2. Ferramentas nativas do Freebuff neste projeto

| Ferramenta | Uso recomendado | Limite / cuidado |
|---|---|---|
| `artifact` (doc, slides, sheet, data, whiteboard, design) | resumo de revisão, quadro de decisão, whiteboard de fluxo | não é fonte de verdade; o fato vai para o arquivo do repo |
| `inline_visuals` (`openui`) | fluxo/tabela/gráfico curto na resposta | não substitui documento dono |
| `preview` | mostrar portal local rodando (`127.0.0.1`) | não publica; não substitui E2E |
| `sites` | não usar agora: o site é GitHub Pages + Zensical | produção fora da `0.1.0` |
| `templates` | não usar: o projeto tem estrutura própria | — |
| integrações GitHub e Slack | leitura e ações pedidas pelo dono | escrever só com pedido explícito; registrar no PR |
| MCP `freebuff-memory` | ler no início (se vazio, gravar estado no fim) | não é fonte de verdade |
| MCP `freebuff-sequential-thinking` | plano de 3+ passos dependentes | histórico é rascunho |
| sub-agente `researcher-web` | pesquisa paralela e leitura externa | nesta instalação Desktop é o único `agent_type` aceito por `spawn_agents`; sonda de 2027-01-01 com `file-picker` devolveu `Agent "file-picker" is not available to spawn`; não edita arquivo |
| `ask_questions` | decisão do dono ou escolha entre saídas razoáveis | recomendada primeiro com custo; a execução para até a resposta |
| `propose_hook` | oferecer hook de sessão (`PreToolUse`/`PostToolUse`) | só quando o dono pedir; hook não substitui checagem |
| `computer` | ver e controlar apps na tela do usuário | só pelo pedido; não mover mouse/teclado sem autorização |
| `terminal` | painel visível ao dono, separado dos comandos do agente | não é canal de edição nem de checagem |
| `sound` | sons e voz para mídia | não é fonte de verdade |
| skills do projeto | `.agents/skills/` e roteador `.agents/skills/README.md` | fonte única no disco; não copiar para o cloud |
| skills cloud | 12 conectadas; 4 declaráveis (`finishing-a-development-branch`, `frontend-design`, `skill-creator`, `writing-plans`); 8 de referência | carregar com `cloud_read_skill`; não copiar para o repo |
| branch e worktree | `usar-ferramentas` §Branch e worktree: branch sai de `develop`; worktree exige árvore limpa/stash | registro no PR; não isola banco, portas nem Docker |

Documentação pública: `docs.freebuff.page/artifacts`, `/whiteboards-and-designs`, `/projects`,
`/templates`, `/websites`, `/sites`, `/integrations`, `/mcp-servers`, `/project-rules`,
`/working-with-the-agent`; `freebuff.com/docs/skills`.

## 3. Regra de uso

1. ler o dono antes de editar (skill da issue primeiro, conforme `AGENTS.md` §7);
2. usar ferramenta nativa para rascunhar e revisar, nunca para substituir o arquivo dono;
3. registrar no PR ou na entrega quais skills, MCP e integrações foram usados;
4. não gravar segredo em observation de memória, artifact ou chat.
