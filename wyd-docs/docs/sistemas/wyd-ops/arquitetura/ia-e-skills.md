# IA, skills e integrações — organização

> Pergunta: "onde vivem os arquivos de IA, skills e integrações, quais ferramentas o agente usa e como ele executa sem citar recurso inexistente?"
> Público: Desenvolvimento e agentes
> Dono: `wyd-ops` (organização) + arquitetura

**Estado:** proposto.

A configuração de cliente não é versionada no repositório; o que existe na árvore e no cliente está descrito abaixo.

## 1. Pastas

| Pasta | Conteúdo | Versionado? |
|---|---|---|
| `.agents/skills/` | 43 `SKILL.md` (18 em `comuns/` e 25 em `wyd-<sistema>/`); o roteador é `.agents/skills/README.md` | sim |
| `.agents/prompts/` | prompts de cenário e o `README.md` de uso | sim |
| `.agents/freebuff/` | `README.md` — índice de consulta do agente (RAG): donos, ferramentas, MCP e limites | sim |
| `.freebuff/` | só `.gitignore` e `project-id`; ignorado pelo git | não |
| `.claude/` | (ausente) — sem skills locais do Claude Code neste repo | n/a |

## 2. Skills disponíveis e quando usar

A árvore tem duas camadas em disco e uma camada na conta. O roteador que responde "qual carregar" é
`.agents/skills/README.md`; a lista fechada que uma página de issue pode declarar é de
`planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md` §3.

| Camada | Conteúdo | Como carregar |
|---|---|---|
| `comuns/` (18) | `executar-issue`, `planejar-sistema`, `projetar-arquitetura`, `escrever-codigo-rust`, `escrever-codigo-python`, `escrever-codigo-nextjs`, `escrever-testes`, `escrever-infra`, `escrever-documentacao`, `auditar-planejamento`, `manter-adr`, `revisar-codigo`, `revisar-documentacao`, `revisar-infra`, `revisar-entrega` e o apoio `usar-memoria`, `pensar-em-etapas`, `usar-ferramentas` | ler o `SKILL.md` inteiro antes do primeiro edit |
| `wyd-<sistema>/` (25) | o artefato daquele sistema (`escrever-migration`, `revisar-schema`, `implementar-tick`, `publicar-pagina`, `operar-ci-e-imagem`…) | ler o `SKILL.md` inteiro, na pasta do sistema que a issue toca |
| conta do usuário (12) | skills cloud conectadas: 4 declaráveis (`finishing-a-development-branch`, `frontend-design`, `skill-creator`, `writing-plans`) e 8 de referência (`documentation-writer`, `excalidraw-diagram-generator`, `github-actions-docs`, `nextjs-app-router-patterns`, `python-testing-patterns`, `rust-async-patterns`, `setup-pre-commit`, `test-driven-development`) | `cloud_read_skill` com o nome exato, sem procurar arquivo no disco |

A lista fechada de declaração tem 19 nomes (15 de disco + 4 cloud) e o dono é
`template-de-issue.md` §3. Regra: skill relevante é carregada **antes** de escrever; skill de sistema
não substitui a comum: `executar-issue` conduz o ciclo e a de sistema diz como fazer o artefato. O
inventário de nomes e carregadores continua em
`planejamento-0.1.0/wyd-ops/docs/planos/verificacao-de-skills-e-integracoes.md` §2.1.

Não há teste automático que prove carga ou contrato de skill. A conferência é leitura e revisão humana
(`revisar-entrega`), com registro no PR.

## 3. Integrações, MCP e ferramentas nativas do Freebuff

Integrações e MCP são ferramentas do agente no cliente, não código de produção: não têm configuração
neste repositório, não entram no CI e não recebem segredo. Segredos ficam em secret do GitHub ou
`.env` local ignorado (`AGENTS.md` §7, §9). Descubra a ação com `search_integration_tools` e execute
com `run_integration_tools`; escrever (comentário, label, mensagem) só com pedido explícito, e escolha
a conta com o dono quando houver mais de uma.

Contas conectadas nesta instalação: GitHub (`lucascantarelli`, dois perfis) e Slack
(`lucascantarellijpa`). Leitura no GitHub também pode usar `gh` autenticado; Slack confirma o que o
run prometeu — leia o canal antes de afirmar entrega.

A verificação local de documentação é `make doc-build` (Zensical `--strict`: link e âncora). Neste HEAD
o action `docs-check` chama `uv run --frozen wyd-ops gate full`, mas o pacote `wyd-ops` não está na
árvore (removido em `6f0c0e4b`; bloqueio `T-5` em `testes-analise.md` §7/§9): o gate não roda local nem
no CI até a lacuna fechar, e a conferência do contrato de skill é leitura e revisão (`revisar-entrega`).

| Ferramenta | Como usar | Limite |
|---|---|---|
| `artifacts` (`load_tools` → `artifact`) | documento, slides, planilha, dados, whiteboard, design, PDF ou vídeo ao lado do chat; criar/editar pelo `call_tool`; `artifacts` do tipo whiteboard/design exige `load_tools` com o `kind` antes | rascunho de sessão, não fonte de verdade; o fato vai para o arquivo do repositório |
| whiteboard / design | quadro de fluxo e mockup na sessão de arquitetura | versão versionada fica em `.excalidraw` ou Mermaid no documento dono |
| `inline_visuals` | tabela, fluxo, gráfico ou widget curto na resposta | não substitui documento dono |
| `preview` | abrir e operar o portal local em `127.0.0.1` | não publica e não substitui teste E2E |
| `sites` / `templates` | não usar agora: o site é Zensical em GitHub Pages e o projeto já tem estrutura própria | reavaliar só com decisão de hospedagem |
| subagentes (`spawn_agents`) | pesquisa e leitura externa em paralelo; o único `agent_type` disponível nesta instalação Desktop é `researcher-web`, até 6 frentes (sonda de 2027-01-01 com `file-picker` devolveu `Agent "file-picker" is not available to spawn`) | **não** edita arquivo; a escrita é sequencial na sessão principal |
| `freebuff-memory` | grafo de memória: `search_nodes`, `open_nodes`, `read_graph(observationLimit: 0)`, `create_entities`, `add_observations`, `create_relations`, `delete_*` | pista de retomada; documento dono vence; segredo nunca entra |
| `freebuff-sequential-thinking` | `sequentialthinking` para plano de três ou mais passos, com revisão e ramificação | histórico é rascunho da sessão; o plano aprovado vai para página ou PR |
| skills cloud | `cloud_read_skill` com o nome exato | não copiar skill de disco para o cloud; o disco é a fonte única |
| hooks do cliente | configurar em Settings → Hooks (`PreToolUse`/`PostToolUse`); o agente só propõe com `propose_hook` quando o dono pedir | não versionar regra nessa pasta |
| terminal / build | testes, medição e verificação; documentação com `make doc-build` e prévia com `make doc-serve` | CI não é alterado por skill |

**MCP.** Os dois servidores respondem no dispositivo `BritoCantarelli` e são configuração do cliente,
não do repositório:

| Servidor | Ferramenta | Quando usar |
|---|---|---|
| `freebuff-memory` | grafo (ferramentas acima) | ler no início da sessão e gravar o estado no fim (`usar-memoria`) |
| `freebuff-sequential-thinking` | `sequentialthinking` com `thought`, `thoughtNumber`, `totalThoughts`, `nextThoughtNeeded`, `isRevision`/`revisesThought`, `branchFromThought`/`branchId` | decompor tarefa grande em passos revisáveis (`pensar-em-etapas`) |

O grafo do `freebuff-memory` estava vazio antes da revisão do planejamento; o estado
inicial foi gravado num fim de sessão. Grafo vazio num ambiente novo não é prova de defeito: confira a
ferramenta com `search_mcp_tools` e siga pelos documentos se o servidor não estiver disponível.
Conclusão obtida com MCP entra no planejamento pela mesma porta de qualquer outra — documento dono,
marca `V`/`H`/`P` (`AGENTS.md` §5.4).

## 4. Uso prático: skill, MCP, PR e worktree

### 4.1 Carregar a skill da issue

Exemplo real de chamada é a fatia `WYDOPS-F5` (issue do GitHub): `skill_principal` =
`escrever-infra`, `skills_complementares` = `writing-plans`.

Ordem de execução:

0. ler a memória (`freebuff-memory`: `search_nodes` no sistema e na issue, `open_nodes` nos nomes
   exatos) — pista de retomada, nunca fonte de verdade;
1. ler o bloco `## Skills` da página ou do formulário da issue — é ele que manda, não a memória de
   quem executa;
2. carregar a principal **inteira**, antes do primeiro edit:
   - skill em disco: ler `.agents/skills/comuns/escrever-infra/SKILL.md` e os recursos que ele cita;
   - skill cloud: `cloud_read_skill` com o nome exato (`writing-plans`), sem procurar arquivo no disco;
3. só usar complementar quando a página declarar: aqui `writing-plans` entra porque fechar a fatia é
   plano de várias etapas;
4. editar. Skill lida depois do edit é skill não usada.

### 4.2 `freebuff-sequential-thinking` — plano que se revisa

Não há configuração no repositório: o servidor é do cliente e já aparece conectado. Confirme com
`search_mcp_tools` antes de usar. A ferramenta é `sequentialthinking`, um passo por chamada, com
`thought`, `thoughtNumber`, `totalThoughts` e `nextThoughtNeeded`. Para reconsiderar um passo,
`isRevision: true` + `revisesThought`; para explorar alternativa sem apagar a linha principal,
`branchFromThought` + `branchId`.

Quando vale: trabalho com três ou mais passos dependentes — fechar fatia, decidir contrato, mexer em
workflow. Sequência típica para `WYDOPS-F5`: escopo; dono do fato; prova do DoD; revisão do passo 2
com `isRevision`. Limite: o histórico de pensamento é rascunho da sessão. O plano aprovado vai para a
página ou o PR; nada em `planejamento-0.1.0/` cita "pensamento 3" como evidência.

### 4.3 `freebuff-memory` — memória entre sessões

O grafo vive no servidor MCP do cliente, **fora do repositório** — não existe arquivo de memória em
`.agents/` nem `planejamento-0.1.0/`. Onde o arquivo do grafo fica e como o cliente o sobe é
configuração do cliente, não fato versionado nesta página.

**Protocolo (`usar-memoria`), obrigatório em execução de issue:**

1. **Ler antes.** `search_nodes` com o sistema e a issue; `open_nodes` nos nomes exatos; `read_graph`
 com `observationLimit: 0` é a visão barata (nome, tipo, contagem), sem corpo.
2. **Nome estável.** `projeto:WYD`, `sistema:wyd-db`, `issue:243`, `pr:243`,
   `skill:executar-issue`, `decisao:ADR-OPS-0001`. Nome por sessão cria duplicata.
3. **Observação atômica com data e dono.** Uma frase, um fato; exemplo:
   `: skills do disco alinhadas ao estado real; dono do fluxo é ia-e-skills.md §4`.
4. **Relação em voz ativa.** `create_relations` (`pertence a`, `bloqueia`, `substitui`); as duas
 pontas precisam existir.
5. **Corrigir, não acumular.** Fato vencido: `delete_observations` na linha antiga e
   `add_observations` na nova.
6. **Gravar no fim.** Issue, PR, commit, checagem, o que ficou aberto e o próximo passo.

Limite: observação não é fonte de verdade. Se a memória divergir da página, a página vence e a
observação é corrigida; token, DSN, hash de jogador ou senha nunca entram como observação. Se o
servidor não responder, siga com os documentos e registre que a memória não foi lida.

### 4.4 Registro no PR

O template `.github/pull_request_template.md` tem a seção **Skills carregadas (e integrações)** com
quatro campos: `Skill obrigatória da issue`, `Complementares usadas`, `Integrações usadas` e
`Como foi verificado`. Preencha os quatro; se o template ganhar campo de MCP, siga o dono do template.
`nenhum`/`nenhuma` é resposta válida — campo vazio não é.

```markdown
## Skills carregadas (e integrações)

- **Skill obrigatória da issue:** `escrever-infra`
- **Complementares usadas:** `writing-plans` — plano da fatia antes do primeiro edit
- **Integrações usadas:** GitHub (issue #N, PR #N, run do CI) e Slack (mensagem do canal lida)
- **Como foi verificado:** `make doc-build` verde; MCP `freebuff-sequential-thinking` usado no plano
```

Regras do registro:

- o nome da skill é o da lista fechada, com a mesma grafia do bloco `## Skills` da página;
- integração é a que foi tocada (GitHub, Slack) — não a que existe na conta;
- "como foi verificado" nomeia comando ou ferramenta; "testei localmente" não é prova;
- MCP realmente chamado pode ser citado no campo de verificação ou no comentário da issue.

### 4.5 Checklist de quem entra novo

- [ ] leu `AGENTS.md` §7 e sabe que skill vem antes do edit;
- [ ] `cloud_read_skill` responde às skills cloud declaradas e `.agents/skills/comuns/` abre em disco;
- [ ] `search_mcp_tools` mostra `freebuff-memory` e `freebuff-sequential-thinking`; se faltar,
      registrou no cliente — não no repositório;
- [ ] leu a memória no início e gravou o estado no fim (`usar-memoria`);
- [ ] rodou `make doc-build` antes de abrir o PR (não há hook `pre-push` configurado);
- [ ] escolheu branch/worktree conforme §4.7 e preencheu a §4.4 no PR.

### 4.6 Fonte única da skill de projeto

A skill de projeto mora em `.agents/skills/` e é lida **do disco**, pelo roteador
`.agents/skills/README.md`. O cloud guarda as 12 skills genéricas conectadas; 4 são declaráveis
(`finishing-a-development-branch`, `frontend-design`, `skill-creator`, `writing-plans`) e 8 são
referência. Skill nova do projeto nasce em `.agents/skills/` e **não** é copiada para o cloud; corrigir
skill é editar o `SKILL.md` no mesmo PR que muda o comportamento.

Skill nova de sistema entra no roteador e na tabela de carregadores de
`verificacao-de-skills-e-integracoes.md` §2.1 no mesmo PR — é leitura/revisão, não verificação automática.
As skills do disco refletem os nomes reais dos MCPs e as ferramentas Freebuff efetivamente usáveis.

### 4.7 Branch e worktree

- A branch padrão é `develop`; `main` é release. Crie a branch de trabalho a partir de `develop`:
 `feat/<issue>-<slug>` ou `fix/<issue>-<slug>`. Nunca faça commit direto em `develop`.
- Um assunto por commit; commit e push só com pedido explícito (`AGENTS.md` §5.9). Merge por PR com
 `mergeStateStatus = CLEAN`; nada de force-push.
- **Worktree** vale quando há mais de um agente ou quando é preciso trocar de branch sem `git stash`.
 Crie no mesmo sistema de arquivos do repositório:

```bash
 git worktree add -b feat/<issue>-<slug> ../wyd-<slug> develop
 git worktree list
 git worktree remove ../wyd-<slug> # depois do merge ou do abandono
```

- Worktree novo não herda alterações não commitadas, `.env` nem pastas ignoradas (`target/`,
 `node_modules/`). Antes de criar, faça commit ou stash da árvore suja; depois, instale dependências e
 escolha portas/Docker próprios se o ambiente concorrente colidir. A mesma branch não abre em dois
 worktrees; conflitos de merge continuam possíveis — isolar arquivos não isola banco, portas nem
 Docker.
- O restante do fluxo único está em `usar-ferramentas` e `executar-issue`.

## 5. O que esta página não cobre

- Conteúdo de cada skill (ler o `SKILL.md` de cada uma).
- Configuração do cliente Freebuff, do grafo de memória ou das integrações (vive no cliente).
- Lista fechada de nomes e o dono do valor: `template-de-issue.md` §3.
- Verificação de skills e integrações: `verificacao-de-skills-e-integracoes.md`.
