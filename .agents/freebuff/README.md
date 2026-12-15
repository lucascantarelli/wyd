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
| plano de cada sistema | `planejamento-0.1.0/<sistema>/docs/planos/reorganizacao-em-camadas.md` |
| documentação publicada | `wyd-docs/docs/sistemas/<sistema>/` |
| skills do projeto | `.agents/skills/README.md` |
| prompts de análise | `.agents/prompts/README.md` |
| captura do cliente | `planejamento-0.1.0/wyd-client/docs/planos/programa-de-captura.md` |
| ADRs | `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md` |

Não existe recurso nativo de RAG no Freebuff: `AGENTS.md` é o texto sempre carregado (instruções do
projeto) e os documentos acima são os donos. Não copie número ou regra para cá; aponte o dono.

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
| sub-agente `researcher-web` | pesquisa paralela e leitura externa | não edita arquivo |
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
