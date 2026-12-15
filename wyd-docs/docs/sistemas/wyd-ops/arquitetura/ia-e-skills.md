# IA, skills e integrações — organização

> Pergunta: "onde vivem os arquivos de IA, skills e integrações e como o agente deve usá-los?"
> Público: Desenvolvimento e agentes
> Dono: `wyd-ops` (organização) + arquitetura
> Base: `AGENTS.md`; `.agents/README.md`; `.agents/skills/*/SKILL.md`; `.freebuff/project-id`
> Revisado em: 2026-12-01

**Estado:** proposto (2026-11-25; servidores MCP inventariados em 2026-11-27; guia de uso em
2026-11-28; árvore única de skills, memória só no MCP, caminho absoluto do grafo e fonte única da skill
de projeto em 2026-11-29; variável de usuário alinhada ao grafo e reinício provado em 2026-11-30;
revisão consolidada em quatro donos e geração por linguagem em 2026-12-01).

## 1. Pastas

| Pasta | Conteúdo | Versionado? |
|---|---|---|
| `.agents/skills/` | skills do projeto em duas camadas: `comuns/` (ciclo de issue, geração por linguagem, revisão, teste, memória, raciocínio, auditoria, arquitetura e ferramentas) e `wyd-<sistema>/` (o artefato daquele sistema), cada uma com `SKILL.md`; o roteador é `skills/README.md` | sim |
| `.agents/prompts/` | prompts de cenário (`auditoria-de-cenario.md`, `README.md`) | sim |
| `.agents/memory/` | não existe: a memória é o grafo do MCP `server-memory`, fora do repositório | n/a |
| `.freebuff/` | metadados locais (`project-id`); ignorado pelo git | não |
| `.claude/` | (ausente) — sem skills locais do Claude Code neste repo | n/a |

## 2. Skills disponíveis e quando usar

A árvore tem duas camadas. O roteador que responde "qual carregar" é `.agents/skills/README.md`; a
lista fechada que uma página de issue pode declarar e o dono do valor são de `template-de-issue.md` §3.

| Camada | Conteúdo | Como carregar |
|---|---|---|
| `comuns/` | `executar-issue`, `planejar-sistema`, `projetar-arquitetura`, `escrever-codigo-rust`, `escrever-codigo-python`, `escrever-codigo-nextjs`, `escrever-testes`, `escrever-infra`, `escrever-documentacao`, `auditar-planejamento`, `manter-adr`, `revisar-codigo`, `revisar-documentacao`, `revisar-infra`, `revisar-entrega` e o apoio `usar-memoria`, `pensar-em-etapas`, `usar-ferramentas` | ler o `SKILL.md` inteiro antes do primeiro edit |
| `wyd-<sistema>/` | o artefato daquele sistema (`escrever-migration`, `revisar-schema`, `implementar-tick`, `publicar-pagina`, `operar-ci-e-imagem`…) | ler o `SKILL.md` inteiro, na pasta do sistema que a issue toca |
| conta do usuário | skills cloud declaradas (`frontend-design`, `writing-plans`, `skill-creator`, `finishing-a-development-branch`) | `cloud_read_skill` com o nome exato, sem procurar arquivo no disco |

Regra: o agente carrega a skill relevante **antes** de escrever, não depois. Skill de sistema não
substitui a comum: `executar-issue` conduz o ciclo (issue, skills, plano, código, teste, doc, PR, CI e
Slack, revisão, merge, status) e a de sistema diz como fazer o artefato. A revisão tem quatro donos e a
entrega chama a profunda: `revisar-codigo` para diff de código, `revisar-documentacao` para página,
`revisar-infra` para pipeline e sinal, `revisar-entrega` para o merge. Issue templates têm campo
"Skills que o agente deve carregar"; a lista e o inventário são de
`planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md` §3 e
`planejamento-0.1.0/wyd-ops/docs/planos/verificacao-de-skills-e-integracoes.md` §2.1.

## 3. Integrações e servidores MCP (Freebuff)

Nenhuma integração externa (GitHub/Slack) é usada no código hoje; as contas listadas no prompt
inicial são do próprio mantenedor. Se uma frente precisar (ex.: notificação), usar `search_integration_tools`
e registrar a decisão em `decisoes-registradas.md`. Segredos só via secret do GitHub ou `.env` local
ignorado (AGENTS.md §7, §9).

Servidor MCP é ferramenta do agente, não integração do projeto: não tem configuração neste
repositório, não entra no CI e não recebe segredo. O cliente tem dois servidores disponíveis:

| Servidor | Ferramenta | Quando usar | Limite |
|---|---|---|---|
| `sequential-thinking` | `sequentialthinking` | decompor tarefa grande em passos revisáveis antes de decidir | a decisão aprovada vai para o documento dono, não para o histórico de pensamento |
| `server-memory` | grafo (`create_entities`, `add_observations`, `create_relations`, `search_nodes`, `open_nodes`, `read_graph`, `delete_*`) | memória de trabalho entre sessões: ler no início, gravar no fim (`usar-memoria`) | não é fonte de verdade: o fato vai para o dono em `planejamento-0.1.0/`; segredo nunca entra |

Regra: MCP acelera o trabalho e não substitui evidência. Conclusão obtida com MCP entra no
planejamento pela mesma porta de qualquer outra — documento dono, marca `V`/`H`/`P` e gate
(AGENTS.md §5.4).

## 4. Do zero: carregar a skill, usar o MCP e registrar no PR

Caminho de quem entra novo. O valor de cada campo continua com o dono (`template-de-issue.md` §3 para
a lista de skills, `.github/pull_request_template.md` para o registro); aqui está o uso.

### 4.1 Carregar a skill da issue

Exemplo real — a fatia `WYDOPS-F5` (issue do GitHub), com a fase em `planejamento-0.1.0/wyd-ops/docs/planos/planejamento-do-projeto.md`:

| Campo da página | Valor |
|---|---|
| `skill_principal` | `escrever-infra` |
| `skills_complementares` | `writing-plans` |

Ordem de execução:

0. ler a memória (`search_nodes` no sistema e na issue) antes de qualquer coisa — pista de retomada,
   nunca fonte de verdade;
1. ler o bloco `## Skills` da página ou do formulário da issue — é ele que manda, não a memória de
   quem executa;
2. carregar a principal **inteira**, antes do primeiro edit:
   - skill em disco: ler o `SKILL.md` e os recursos que ele cita —
     `.agents/skills/comuns/escrever-infra/SKILL.md`,
     `.agents/skills/wyd-db/execution/escrever-migration/SKILL.md`;
   - skill cloud: `cloud_read_skill` com o nome exato (`writing-plans`), sem procurar arquivo no
     disco — ela vive na conta, não no repositório;
3. só usar complementar quando a página declarar: aqui `writing-plans` entra porque fechar a fatia é
   plano de várias etapas;
4. editar. Skill lida depois do edit é skill não usada.

```bash
# skill em disco: o arquivo inteiro, não um trecho
cat.agents/skills/comuns/escrever-infra/SKILL.md
cat.agents/skills/wyd-db/execution/escrever-migration/SKILL.md
```

O gate não prova carga de skill: `wyd-ops/tests/test_skill_contract.py` cobra a lista, os formulários
e o bloco do PR; a prova de execução é o diff mais o registro da §4.4 (AGENTS.md §7, Etapa 2.1).

### 4.2 `sequential-thinking` — plano que se revisa

Configuração é do cliente, não do repositório: nada em `.freebuff/`, `.agents/` ou workflow. O
servidor de referência roda por `npx`, e o bloco abaixo serve a qualquer cliente MCP (no cliente do
Freebuff ele já aparece disponível — confirme com `search_mcp_tools` antes de configurar):

```json
{
  "mcpServers": {
    "sequential-thinking": {
      "command": "npx",
      "args": ["-y", "@modelcontextprotocol/server-sequential-thinking"]
    }
  }
}
```

No Windows, alguns clientes exigem `cmd` com
`args: ["/c", "npx", "-y", "@modelcontextprotocol/server-sequential-thinking"]` no lugar de `npx`
direto.

Uso: a ferramenta é `sequentialthinking`, um passo por chamada, com `thought`, `thoughtNumber`,
`totalThoughts` e `nextThoughtNeeded`. Para reconsiderar um passo, `isRevision` + `revisesThought`;
para explorar alternativa sem apagar a linha principal, `branchFromThought` + `branchId`.

Quando vale: trabalho com três ou mais passos dependentes — fechar fatia, decidir contrato, mexer em
workflow. Sequência típica para `WYDOPS-F5`:

1. escopo: o que a fatia entrega e o que fica fora, lido da página;
2. dono: qual documento guarda a decisão que sobrar;
3. prova: qual comando fecha o DoD;
4. revisão: o passo 2 apontou o dono errado → `isRevision: true`, `revisesThought: 2`.

Limite: o histórico de pensamento é rascunho da sessão. O plano aprovado vai para a página ou o PR;
nada em `planejamento-0.1.0/` cita "pensamento 3" como evidência.

### 4.3 `server-memory` — memória entre sessões

Também é configuração do cliente. O grafo é um arquivo `.jsonl` local, **fora do repositório** — nunca
em `planejamento-0.1.0/` nem em `.agents/`. Não existe mais arquivo de memória no repositório: a
memória é o grafo.

Caminho em uso na máquina do mantenedor (V, 2026-11-29):

| Item | Valor |
|---|---|
| grafo | `C:\Users\Canta\wyd-memory.jsonl` |
| configuração | `~/.agents/mcp.json` → `mcpServers.server-memory.env.MEMORY_FILE_PATH` (o cliente exibe esse caminho) |
| por que absoluto | o servidor roda por `npx` e o diretório de trabalho é o pacote (`_npx\<hash>\node_modules\@modelcontextprotocol\server-memory\dist`); caminho relativo resolve contra essa pasta, não contra o repositório nem contra o perfil do usuário |
| variável de usuário | `HKCU\Environment\MEMORY_FILE_PATH` com o mesmo valor absoluto — fallback herdado por processo novo, para o caminho não depender do `env` do config |

`MEMORY_FILE_PATH` relativo é a falha que já custou uma sessão: a escrita morre com
`ENOENT...\dist\.agents\memory.lock` e a leitura devolve grafo vazio, como se a memória nunca
tivesse sido usada. **Grafo vazio em projeto já executado é configuração errada, não grafo novo.**
Corrigido o valor, reinicie o cliente ou reconecte o servidor: a especificação é lida na subida e a
conexão em curso continua com o valor antigo, mesmo que o processo do servidor seja relançado.

**Regra de manutenção (V, 2026-11-30):** o caminho canônico aparece em duas camadas e as duas têm de
apontar para o **mesmo** arquivo — o `env` de `~/.agents/mcp.json` (aplicado pelo cliente ao filho) e a
variável de usuário `MEMORY_FILE_PATH` no ambiente do Windows (`HKCU\Environment`), herdada por todo
processo novo. O `env` do config vence quando presente; a variável de usuário é o fallback para o filho
que subir sem ele. Valores divergentes não dão erro: cada camada abre um grafo diferente e a memória
"desaparece" sem aviso. Conferir com `reg query HKCU\Environment /v MEMORY_FILE_PATH` e comparar com o
bloco `env` do config antes de culpar o grafo.

**O pacote respeita o caminho; a falha é do elo do cliente** (V, 2026-11-29 — sonda própria subindo
`node …\server-memory\dist\index.js` por stdio e chamando `search_nodes("WYD")` e `read_graph`):

| `MEMORY_FILE_PATH` no processo | `read_graph(observationLimit: 0)` |
|---|---|
| `C:\Users\Canta\wyd-memory.jsonl` (o do grafo) | **5** entidades e **4** relações |
| caminho deliberadamente errado (`…\Temp\wyd-probe-errado\memory.jsonl`) | 0 entidades |
| variável ausente | 0 entidades |

O servidor lê exatamente o caminho que recebe e não tem fallback para o grafo do perfil: grafo vazio
no cliente significa que a variável não chegou ao processo, não que o pacote ignore o caminho. Duas
consequências práticas: `search_nodes("WYD")` **não** serve de sonda de configuração — ele casa nome,
tipo e observação, e devolveu 3 das 5 entidades com o grafo inteiro carregado; a sonda é
`read_graph(observationLimit: 0)`, que conta entidade e relação. E, no cliente do Freebuff, a
especificação aprovada fica em `~/.freebuff/mcp.json` (`launchHash`, `manifestHash`, `generation`) e é
distribuída aos processos filhos na subida do orquestrador: relançar só o servidor herda a antiga, e
fechar a janela não troca o orquestrador — sair pelo ícone da bandeja (**Quit**) é o que o troca.

**Diagnóstico fechado no lado do arquivo** (V, 2026-11-29): o grafo foi conferido sem passar pelo
cliente — 9 linhas, 5 entidades e 4 relações, toda linha parseável, toda relação apontando entidade
que existe, prefixos `projeto:`/`skills:`/`mcp:`/`issue:` presentes, nenhum texto de segredo, nenhum
`.lock` vizinho e nenhum grafo concorrente no perfil (`~\memory.json`, `~\.agents\memory.json`) nem no
pacote. O `mtime` do arquivo (11:17) é anterior ao último spawn do servidor (12:19), prova de que o
processo em curso não leu nem gravou o grafo.

**Resolvido em 2026-11-30 (V):** com o reinício autorizado, a árvore do app foi derrubada e
relançada pelo Agendador de Tarefas, que cria o processo com o ambiente atualizado do usuário. O filho novo
(`node … dist/index.js`, 21:23) subiu com `MEMORY_FILE_PATH` e `read_graph(observationLimit: 0)` passou a
devolver as 5 entidades e 4 relações: o grafo nunca esteve perdido, o processo em curso é que tinha
subido antes da correção do config. Escrita provada no arquivo real, sem resíduo: `create_entities` de
uma sonda levou o grafo de 2.757 para 3.004 bytes, `open_nodes` a devolveu e `delete_entities` trouxe o
arquivo de volta a 2.757 bytes, com `read_graph` fechando em 5 entidades e 4 relações. Nenhum
`memory.jsonl` nasceu no caminho relativo antigo nem no cache do `npx`.

**Escrita provada na cópia** (V, 2026-11-29): a mesma sonda exercitou o caminho de gravação apontando
`MEMORY_FILE_PATH` para uma **cópia** do grafo em `%TEMP%` (descartável, já removida), sem tocar no
arquivo do projeto. `create_entities` de uma entidade de teste levou a cópia de 2.424 para 2.583 bytes
e 10 linhas, `open_nodes` devolveu a entidade criada e `delete_entities` trouxe o arquivo de volta a
2.424 bytes e 9 linhas — byte a byte igual ao original —, com `read_graph(observationLimit: 0)`
fechando em 5 entidades e 4 relações. O `wyd-memory.jsonl` real ficou em 2.424 bytes, com o mesmo
`mtime` antes e depois: **criar, reler e apagar funciona sem resíduo quando o caminho chega ao
processo**. Do lado do arquivo não fica nada em aberto; o pendente é o elo do cliente (parágrafo
acima). O real cresceu depois disso (2.467 bytes) nas correções das observações de branch e de faixa
do gate, não por causa da sonda.

```json
{
  "mcpServers": {
    "server-memory": {
      "command": "npx",
      "args": ["-y", "@modelcontextprotocol/server-memory"],
      "env": { "MEMORY_FILE_PATH": "C:\\Users\\Canta\\wyd-memory.jsonl" }
    }
  }
}
```

Em outra máquina, troque o valor pelo perfil de quem executa; o que não pode é ser relativo.

**Dono do fato:** esta seção. `usar-memoria` e as demais páginas citam este caminho e este motivo; não
repetem o valor (AGENTS.md §5.5).

Ferramentas: `create_entities`, `add_observations`, `create_relations`, `search_nodes`, `open_nodes`,
`read_graph` (caro — só quando precisar do grafo todo), `delete_entities`, `delete_observations` e
`delete_relations`.

Protocolo (`usar-memoria`), obrigatório em execução de issue:

1. **Ler antes.** `search_nodes` com o sistema e a issue; `open_nodes` nos nomes exatos.
2. **Nome estável.** `projeto:WYD`, `sistema:wyd-db`, `issue:243`, `pr:243`, `skill:executar-issue`,
   `decisao:ADR-OPS-0010`. Nome por sessão cria duplicata.
3. **Observação atômica com data e dono.**
   `2026-11-29: skills unificadas em.agents/skills; dono do fluxo é ia-e-skills.md §4`.
4. **Relação em voz ativa.** `create_relations` (`pertence a`, `bloqueia`, `substitui`).
5. **Corrigir, não acumular.** Fato vencido: `delete_observations` na linha antiga e
   `add_observations` na nova.
6. **Gravar no fim.** Issue, PR, commit, checks, o que ficou aberto e o próximo passo.

Exemplo — o que a sessão seguinte precisa para retomar `WYDOPS-F5`:

```json
{
  "entities": [{
    "name": "WYDOPS-F5",
    "entityType": "fatia",
    "observations": [
      "skill_principal: escrever-infra",
      "DoD: make gate verde e cobertura onde aplicável",
      "dono do estado: planejamento-0.1.0/wyd-ops/docs/planos/planejamento-do-projeto.md"
    ]
  }]
}
```

Limite: observação não é fonte de verdade. Se a memória divergir da página, a página vence e a
observação é corrigida; token, DSN, hash de jogador ou senha nunca entram como observação.

### 4.4 Registro no PR

O template do PR tem a seção **Skills carregadas (e MCP/integrações)**; preencha os cinco campos.
`nenhum`/`nenhuma` é resposta válida — campo vazio não é. Exemplo do mesmo `WYDOPS-F5`:

```markdown
## Skills carregadas (e MCP/integrações)

- **Skill obrigatória da issue:** `escrever-infra`
- **Complementares usadas:** `writing-plans` — plano da fatia antes do primeiro edit
- **MCP usado:** sequential-thinking — quatro passos de escopo, dono e prova; server-memory — nenhum
- **Integrações usadas:** GitHub (issue #N, PR #N, run do CI) e Slack (mensagem do canal)
- **Como foi verificado:** `make doc-build` verde no run e mensagem do canal lida
```

Regras do registro:

- o nome da skill é o da lista fechada, com a mesma grafia do bloco `## Skills` da página;
- MCP é o servidor realmente chamado, não o que estava disponível;
- integração é a que foi tocada (GitHub, Slack, GHCR) — não a que existe na conta;
- "como foi verificado" nomeia comando ou ferramenta; "testei localmente" não é prova.

`test_pr_template_exige_registro_da_skill` garante que a seção e o campo "Skill obrigatória da issue"
continuam no template; o conteúdo é conferido por pessoa na revisão do PR.

### 4.5 Checklist de quem entra novo

- [ ] leu `AGENTS.md` §7, Etapa 2.1, e sabe que skill vem antes do edit;
- [ ] conferiu que as skills cloud respondem a `cloud_read_skill` e que as de disco abrem em
      `.agents/skills/comuns/` e `.agents/skills/wyd-<sistema>/`;
- [ ] `search_mcp_tools` mostra `sequential-thinking` e `server-memory`; se faltar, configurou no
      cliente — não no repositório;
- [ ] leu a memória no início e gravou o estado no fim (`usar-memoria`);
- [ ] rodou `make doc-build` antes do primeiro push (o `pre-push` já o executa);
- [ ] preencheu a §4.4 no PR.

### 4.6 Fonte única da skill de projeto (2026-11-29)

A skill de projeto mora em `.agents/skills/` e é lida **do disco**, pelo roteador
`.agents/skills/README.md`. O cloud guarda só a skill que **não existe no repositório** — hoje as 12
genéricas, das quais 4 são declaráveis: `finishing-a-development-branch`, `frontend-design`,
`skill-creator` e `writing-plans`. `documentation-writer`, `github-actions-docs` e
`python-testing-patterns` continuam no cloud como referência citada dentro de `escrever-documentacao`,
`escrever-infra` e `escrever-testes`, mas não são declaráveis: tinham dono duplicado.

O motivo é medido: o espelho das 30 skills de então (2026-11-29) no cloud produziu **5 defeitos de
transcrição em 22 gravações** em 2026-11-29 e **nenhum gate pode conferi-lo** — o cloud está fora do
repositório, então a cópia divergiu em silêncio (4 divergências corrigidas, 5 nunca comparadas). Com
duas fontes, o agente pode carregar a cópia velha no lugar do arquivo atual, e a transcrição manual
não tem como ser verificada pelo projeto.

O que decorre da regra:

- skill nova do projeto nasce em `.agents/skills/` e **não** é copiada para o cloud;
- corrigir skill é editar o `SKILL.md`, no mesmo PR que muda o comportamento, sem um segundo lugar
  para atualizar;
- se algum dia a skill precisar existir fora do repositório, a cópia tem de ser **gerada** do disco,
  nunca transcrita à mão — hoje não existe gerador, e é por isso que o espelho manual foi abandonado;
- a remoção dos 30 espelhos correu a 5 por rodada e **fechou em 2026-11-29**: **30 removidos** e
  **0 restantes**; o cloud ficou só com as 12 genéricas, conferidas por `list` a cada rodada;
- **skill nova de sistema entra na tabela dos carregadores no mesmo PR**: toda skill de disco fora da
  lista fechada é recurso interno e precisa de linha em `Skill | Carregador nomeado` na §2.1 de
  `verificacao-de-skills-e-integracoes.md` (`planejamento-0.1.0/wyd-ops/docs/planos/verificacao-de-skills-e-integracoes.md`), senão
  o gate `skills` reprova (`recursos_internos`, 2026-11-29). Sem carregador nomeado a skill existe no
  disco e não chega a agente nenhum;
- **skill cloud com recurso empacotado não se edita por `save`** (V, 2026-11-29, sonda em skill
  descartável): `save` sem o campo `files` **substitui** a skill e deixa `resources` vazio — o arquivo
  empacotado é apagado, não preservado. Vale para as 12 genéricas: `skill-creator` tem 17 arquivos
  (`scripts/`, `agents/`, `references/`, `assets/`, `eval-viewer/`) e `excalidraw-diagram-generator`
  tem 15. Regra que precisa ser cumprida pelo agente não mora nessas skills: mora aqui e no roteador
  `.agents/skills/README.md`, que são versionados e o gate lê. Editar uma delas exige reenviar todos
  os arquivos na mesma chamada ou usar a interface do produto.

**Onde o `skill-creator` mora — decidida em 2026-11-29: A** (dono: `wyd-ops`, aceite do dono em
2026-11-29): a skill fica no cloud, com os 17 arquivos dela, e a regra do projeto vive só aqui e no
roteador. Nenhum arquivo é movido por esta decisão. Os motivos:

1. o repositório não versiona ferramenta de terceiro: seriam ~100 KB de scripts Apache-2.0 para
   carregar, atribuir e atualizar a cada versão do autor;
2. cópia local somada à cópia cloud é exatamente o defeito que esta seção fechou — duas fontes, e a
   velha vence em silêncio porque nenhum gate olha o cloud;
3. a regra que o projeto precisa é de uma frase, e já tem onde ser lida **antes** de criar skill (o
   roteador) e onde ser cobrada **depois** (`recursos_internos`).

A alternativa B — casa no repositório em `.agents/skills/comuns/skill-creator/`, editável e coberta
pelo gate — fica registrada como compatível e passa a valer se: (a) a skill precisar de instrução
específica do WYD que não caiba em uma frase, ou (b) o uso offline ou no CI exigir a skill dentro do
clone. Quando isso acontecer, a cópia entra no repositório e a versão cloud é apagada no mesmo ato —
nunca as duas convivendo.

**Leitura do `skill-creator` para espelhar (V, 2026-11-29, segunda tentativa): trunca.** As instruções
(`SKILL.md`) vieram inteiras, do frontmatter `name: skill-creator` ao fecho "Good luck!"; dos **17**
arquivos empacotados, **11** chegaram — e `scripts/improve_description.py` veio cortado no meio, dentro
da string do prompt. **6** não chegaram: `scripts/package_skill.py`, `scripts/quick_validate.py`,
`scripts/run_eval.py`, `scripts/run_loop.py`, `scripts/utils.py` e `scripts/__init__.py`. A leitura
devolve a skill como documento único, então não existe pedido de arquivo isolado: o corte é por tamanho
de resposta, não por erro, e a primeira tentativa parou no mesmo tipo de lugar. O espelho em
`.agents/skills/comuns/skill-creator/` **só sai quando a skill for exportada em disco** (pasta local
apontada ou clone com a skill) — daí a cópia é fiel, o gate `caminhos_citados` confere os caminhos e a
§4.6 passa a apontar fonte única. Copiar os 11 recebidos está fora de questão: sem `run_loop.py`,
`run_eval.py` e `utils.py`, que as instruções mandam executar, o espelho orientaria rodar comandos que
não existem nele.

## 5. O que esta página não cobre

- Conteúdo das skills (ler o `SKILL.md` de cada uma).
- Skills cloud: gerenciadas na conta, não no repo.
- Lista fechada de nomes e o dono do valor: `template-de-issue.md` §3.
- Verificação do contrato: `verificacao-de-skills-e-integracoes.md`.
