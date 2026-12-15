# AGENTS.md — WYD 0.1.0 (Rust)

Instruções para agentes de IA e para quem entra no repositório sem contexto. Este arquivo vale para
todo o repositório. Ele **não** repete regra de sistema: aponta o dono.

**Estado:** planejamento fechado em **2026-12-15** (oito planos aceitos em `planejamento-0.1.0/checklist-aceite-donos.md`; revisão em `planejamento-0.1.0/revisao-do-planejamento-2026-12-15.md`) e execução por fatias pronta para a fase `0`; **nada em produção**. Medições de **2026-11-19**, **2026-12-04** e **2026-12-15**; estado dos sistemas recontado em **2026-12-04** e conferido em **2026-12-15**; CI, imagem e job do portal comprovados em **2026-12-04** (PR #336).

---

## 1. O que é este projeto

WYD é a reimplementação do MMORPG **WYD2** (distribuído no Brasil pela Ongame) em Rust, PostgreSQL e
Next.js, com launcher Tauri, documentação Zensical e operação em Docker. O alvo é a versão `1.0.0`,
planejada sistema por sistema antes de qualquer implementação.

O repositório é **público** e todo o ferramental precisa caber no gratuito (GitHub Free, runners
hospedados, serviços sem cartão). A branch padrão é `develop`; `main` é release.

---

## 2. Ordem de leitura obrigatória

1. `planejamento-0.1.0/README.md` — índice mestre: o que é cada pasta, qual é o dono de cada fato e
   o que mudou na limpeza de 2026-12-14. Depois, `planejamento-0.1.0/wyd-0.1.0.md` — panorama medido
   e plano de fases.
2. `planejamento-0.1.0/<sistema>/` — plano do sistema em que você vai trabalhar.
3. Para `wyd-db` (piloto): `wyd-db-0.1.0.md` (plano diretor), `lacunas.md` (registro único de
   lacuna, dono e prazo) e `docs/convencoes.md` (contrato de leitura).
4. Referência, nunca fonte: `deprecated/`, `deprecated/docs/wyd/` e o projeto Go
   [w2pp-OpenWYD](https://github.com/Jean1dev/w2pp-OpenWYD).

Se o pedido não indicar o sistema, identifique-o antes de escrever qualquer arquivo.

---

## 3. Hierarquia de fontes de verdade

| Nível | Fonte | Como usar | Proibido |
|---|---|---|---|
| 1 | `planejamento-0.1.0/` | decide o que a `0.1.0` é | tratar como rascunho descartável |
| 2 | `lacunas.md` do sistema | dono único de lacuna, decisão pendente e marco | fechar lacuna sem o dono |
| 3 | ADRs aceitos (`docs/arquitetura/adr/`) | decisão estrutural vigente | criar ADR para “documentar” o legado |
| 4 | `deprecated/`, `deprecated/docs/wyd/`, `w2pp-OpenWYD` | entender comportamento e defeito | copiar texto, número, DDL, regra ou estrutura |
| 5 | `README.md` da raiz | resumo do repositório, reescrito em 2026-12-03 | usá-lo para contagem ou estado fino |

Regra de ouro: **o nível 4 inspira, o nível 1 decide.** Material do legado entra como hipótese `H`,
nunca como fato, e só vira regra depois de reverificado na fonte nova.

---

## 4. Estado medido (2026-12-04)

| Fato | Medição |
|---|---|
| Fase | planejamento e execução por fatias; **nada em produção** e nenhum serviço no ar |
| Sistemas | a lista está em §6, que cita o dono; o estado de planejamento de cada um e as contagens por sistema estão em `planejamento-0.1.0/wyd-0.1.0.md` §1 e §7 |
| `wyd-db` | piloto parcial; arquivos, páginas com cabeçalho e migrations documentadas em `planejamento-0.1.0/wyd-0.1.0.md` §1; os ADRs aceitos deste sistema estão no índice de `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md` §2 |
| `wyd-protocol` | 2º piloto aberto; teto de páginas em `planejamento-0.1.0/wyd-protocol/wyd-protocol-0.1.0.md` §4, escritas e lacunas em `planejamento-0.1.0/wyd-0.1.0.md` §1 e `planejamento-0.1.0/wyd-protocol/lacunas.md` §1; nenhum ADR |
| `wyd-docs` | site Zensical 0.1.5 em `wyd-docs/` (config em `wyd-docs/zensical.toml`): páginas montadas e censo por estado em `wyd-docs-0.1.0.md` §9.1, build estrito e verificação verdes; lacunas com estado e dono em `planejamento-0.1.0/wyd-docs/lacunas.md` §1 |
| Lacunas do `wyd-db` | registradas por estado em `planejamento-0.1.0/wyd-db/lacunas.md` §1 |
| Código Rust | workspace Cargo único na raiz (`ADR-OPS-0001`, executado em 2026-12-04): **11 pacotes** (10 em `crates/` + `wyd-client/tools`) e **um** `Cargo.lock`; versão e versões de dependências em `[workspace.package]`/`[workspace.dependencies]`: `wyd-db` (lib + 9 alvos de teste: `sistema_pg`, `reversibilidade_pg`, `runner_pg`, `provision_pg`, `sistema_sessoes`, `sistema_stack_caps`, `contrato_migrations`, `contrato_api_migrate`, `contrato_api_provision`), `wyd-launcher` (manifesto, verificação, patch, canon, assinatura, `serverlist.bin`/`sn.bin`, `Config.bin` do jogo e abertura do `WYD.exe`) e `wyd-launcher-ui` (janela Tauri: página inicial estática, menu de configuração e botão Jogar); `wyd-admin` com comportamento (11 rotas de ação, 3 utilitárias; 108 testes de lib e 76 cenários PG); `wyd-server` expõe `/health`, `/ready`, `/serv00.htm`, a sonda UDP, `POST /internal/v1/control` (kick/broadcast com token, ack e auditoria), o ECAP (`wyd-capture-endpoint`) e o peer de A1 (`wyd-peer-a1`); `wyd-net` (F1–F4) tem transporte Tokio, sessão única, limites, backpressure, reconexão e métricas; `wyd-core` (F1–F4) tem tick/ECS, cena, combate, classes, IA, skills e quests; `wyd-sim` (F1–F3) tem fórmulas puras de dano, acerto, drop, economia, movimento, regeneração e progressão; `wyd-bots` (F1–F3) tem QA de processo, carga e convivência; `wyd-protocol` tem codec, opcodes e payloads gerados, mas **nenhum handshake provado por captura** (`LPRT-03`/`LPRT-06`); `wyd-client/` **não existe na árvore** (medido em 2026-12-15; a CLI `wyd-captura` descrita nos planos de captura precisa ser restaurada) e `wyd-ops/src/` também não existe — restam `wyd-ops/scripts/` e os Dockerfiles; `deprecated/crates/` segue **ignorado pelo git** (contagem em `planejamento-0.1.0/wyd-0.1.0.md` §1.4) |
| `wyd-portal` | Next.js com as fatias F0–F11 entregues (F0 `#160`; F1–F11 `#161`–`#171`; PR #336): 19 páginas e 22 rotas de API; domínio em `wyd-portal/src/dominio/`, casos de uso em `src/aplicacao/`, adaptadores (HTTP, gateway e cliente do `wyd-admin`) em `src/adaptadores/`, sessão/argon2/TOTP em `src/auth/` e composição em `src/bootstrap/`; nenhum `pg` em `src/` — o SQL vive no gateway `wyd-admin`. E2E contra PostgreSQL real, com o `wyd-admin` real e um gravador de chamadas: `test:e2e:assuntos` (9 arquivos por assunto), `test:e2e:planejamento` (F1–F11) e `tests/e2e/fronteira-papel.mjs` (`npm --prefix wyd-portal run test:e2e:fronteira`, papel `wyd_portal` provado pelo `42501`); carga de 10 mil anúncios **não** exercitada |
| Raiz | `Cargo.toml` de workspace com membros explícitos e `default-members` sem a janela Tauri; **um** `Cargo.lock`; `rust-toolchain.toml` (1.100.1) e `Makefile` com alvos de workspace |
| GitHub | público, `develop` padrão, Projects habilitado; o inventário de issues, o board `WYD 1.0.0`, as views e os campos medidos estão em `planejamento-0.1.0/wyd-ops/docs/github-mapping.md` §7 |
| CI | `.github/workflows/ci.yml` roda **um run por evento** com os estágios de código (fmt, clippy, teste, teste dos scripts Node e `gate-code`), banco (`gate-db`), documentação (`gate-docs`), segurança (audit/deny, `npm audit`, dependency-review, actionlint e `gate-security`), portal (`portal / F1–F11`: `npm ci`, typecheck, build Next.js, `db-prepare.sh e2e`, série aplicada como `wyd_migrator`, conferência dos grants de `wyd_portal` (`INSERT` em `portal`, sem `USAGE` em `game`), compilação do `wyd-admin` e dois E2E contra PostgreSQL 17 com o `wyd-admin` real (`planejamento.mjs` e `npm --prefix wyd-portal run test:e2e:fronteira`)) e imagem (matriz das quatro imagens, fora da agenda semanal), com um único job `notificar resultado` no fim; `pages.yml` (GitHub Pages, só push de `develop` e dispatch), `code-stable.yml` (sinal diário com `stable`), `images.yml` (frescor de digest), `release.yml` e `issue-status.yml` são runs próprios. Estágios por `needs`, sete actions em `.github/actions/`, check obrigatório no `gate-*` e não na matriz. O smoke da imagem do portal bate em `/api/health` com `DATABASE_URL`/`SESSION_SECRET`; a home lê pelo gateway `wyd-admin`, não pelo banco. Estado real e o que falta em `wyd-docs/docs/sistemas/wyd-ops/devops/index.md` |
| Imagem e Compose | Primeira publicação real em **2026-11-26** pelo run `45827609542` (commit `0c4a612`): GHCR público `ghcr.io/lucascantarelli/wyd-docs` com `:SHA`, `:develop` e `:latest`, provenance SLSA v1 e SBOM SPDX; smoke HTTP 200 no CI. O Compose tem **três** arquivos: `docker-compose.yml` (todos os serviços, sem `build:`, valores do `.env`), `docker-compose.override.yml` (automático: `build:`, `:dev`, `restart: "no"`) e `docker-compose.monitoring.yml` (opt-in, perfil `monitoring`); não existe mais `docker-compose.dev.yml`. o rollback por tag (`TAG=<sha> docker compose up -d --no-build`) foi exercitado contra `f271caa` e `0c4a612`, servindo HTTP 200 sem build. Runtime nginx definitivo e produção continuam pendentes; decisão e medição em `planejamento-0.1.0/wyd-ops/plano-imagem-e-compose-do-site.md` |
| Cliente | `wyd-client/files/`, ignorado pelo git; contagem, tamanho e hash do binário medidos em `planejamento-0.1.0/wyd-client/registro-do-cliente.md` (2026-11-22) |

Números vivem em `planejamento-0.1.0/wyd-0.1.0.md` §1, com comando e data. Não replique contagem em
outro documento: cite a seção.

---

## 5. Invariantes que não se negociam

1. **Planejar antes de codar.** Nenhum arquivo de código, migration ou teste nasce antes de a página
   que o descreve estar `aceita` e o gate do sistema fechar. O `deprecated` é o contraexemplo.
2. **Legado não é verdade.** Nada de `deprecated/` entra por cópia ou paráfrase. Se o dado não foi
   reverificado no planejamento novo, é `H`.
3. **ADR só existe quando uma decisão foi tomada.** O índice lista os ADRs aceitos, com estado e data,
   em `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md`; esta seção não repete a contagem. Não transforme
   prática do legado em ADR e não numere decisão futura. Decisão sem “sim” do dono é `proposta`, não
   `aceito`. Todo ADR aceito aponta para a issue que o coloca em vigor, na linha `**Implementação:**`, e a
   issue cita o ADR de volta (2026-12-06); decisão já no código fecha a issue como concluída, decisão
   pendente a mantém aberta.
4. **Toda afirmação carrega evidência:** `V` (verificado por comando/arquivo, com data), `H`
   (hipótese, com o ID da lacuna que a fecha) ou `P` (planejado). Presente do indicativo sem `V` é
   erro de escrita.
5. **Um fato, um dono.** Número, regra e DDL moram em um arquivo; os demais citam. Se duas páginas
   podem divergir sobre o mesmo número, uma está errada por construção.
6. **`planejamento-0.1.0/` é documentação.** Não crie `.sql`, `.rs`, `.ts`, `.py` nem script
   executável dentro dela. Artefato executável nasce na pasta real do projeto, na raiz; qual pasta, qual sistema é dono e quais arquivos ficam na raiz por exigência de ferramenta estão em
`planejamento-0.1.0/wyd-0.1.0.md` §8 e na página autoritativa operacional
`wyd-docs/docs/sistemas/wyd-ops/estrutura-de-pastas-e-modulos.md` §2.4 — não repita a tabela aqui. A
verificação é a leitura da árvore contra §2.4; o gate que conferia isso foi removido em 2026-12-14
(`ADR-OPS-0023`).
7. **Segredo nunca aparece.** DSN, token, hash, senha e PIN são descritos por tipo e lugar. Não leia
   `.env`, não cole valor em documento, log, issue ou chat.
8. **Não decida pelo time.** Melhoria, padrão novo, mudança de arquitetura, de escopo ou de
   nomenclatura é proposta com alternativas; implementar só depois de aprovação explícita.
9. **Não escreva fora do pedido.** Não crie issue, label, milestone, board, commit, push, deploy,
   release ou mensagem no GitHub/Slack sem pedido explícito. Análise e pesquisa não autorizam escrita.
10. **Estrutura antes de código.** A árvore de pastas de código e de testes é planejada por sistema
    antes do primeiro arquivo. Mudança de fronteira entre sistemas exige decisão registrada.

---

## 6. Os sistemas

Cada pasta de `planejamento-0.1.0/` é um sistema e tem planejamento próprio: dashboard
`<sistema>-0.1.0.md`, `docs/` e `lacunas.md`, inclusive `wyd-ops`. **A lista dos sistemas, a
responsabilidade de cada um e as contagens por pasta têm dono**:
`wyd-docs/docs/sistemas/wyd-ops/estrutura-de-pastas-e-modulos.md` §3 (fronteira e mapa por módulo),
`planejamento-0.1.0/wyd-0.1.0.md` §1 e §7 (contagens e estado) e `<sistema>/lacunas.md` §1 (lacunas).
Esta seção não repete a tabela; a árvore reservada de cada pasta é §2 do documento de estrutura, e
onde mora cada artefato é §8 do panorama. **Abertura inicial** (2026-11-22) significou fronteira,
contratos e lacunas nomeadas; hoje há páginas `aceitas` em todos os sistemas, o `wyd-admin` entregou a
fase 1 e `wyd-net`, `wyd-core`, `wyd-sim`, `wyd-bots`, `wyd-server` e `wyd-portal` têm fatias
implementadas. Isso **não** significa sistema completo: handshake de fio, produção e release continuam
fora (`V`, 2026-12-04).

Publicação no site é ato à parte: **arquitetura aprova** o sistema novo (nome, fronteira e pasta em
`planejamento-0.1.0/`); **documentação publica**. Decisão de 2026-11-19
(`LPDOC-08`, fechada em `planejamento-0.1.0/wyd-docs/lacunas.md`).

Dependência de leitura entre sistemas: `wyd-protocol` → `wyd-net` → `wyd-core` → `wyd-server`;
`wyd-db` serve `wyd-server`, `wyd-portal` e `wyd-admin`; `wyd-ops` opera todos. O mapa vigente —
grafo, contratos com dono e estado, o que já pode ser ligado e as ondas de execução — é
`planejamento-0.1.0/wyd-0.1.0.md` §7 (2026-11-22); esta frase não é dona da dependência.

---

## 7. Fluxo de trabalho

### Etapa 0 — Entender e medir

Leia o panorama e o dashboard do sistema. Meça antes de afirmar:

```bash
git status --short --branch
find planejamento-0.1.0 -type f | sort
grep -rl '^> Pergunta:' wyd-docs/docs/sistemas/wyd-db --include='*.md' | wc -l
grep -rlE 'ADR-DB-[0-9]{4}' planejamento-0.1.0 --include='*.md'
```

### Etapa 1 — Planejar

Escreva no sistema dono. Use a skill `planejar-sistema` para abrir sistema novo e
`auditar-planejamento` para revisar o que existe. Não crie padrão novo: siga o molde de `wyd-db` e as
regras de `wyd-docs/docs/sistemas/wyd-db/convencoes.md`.

### Etapa 2 — Validar

Toda página nova passa pelo gate de aceite do sistema. O formato — cabeçalho, linha de estado,
evidência em toda afirmação, links, dono — e a lista do que reprova uma página são de
`wyd-docs/docs/sistemas/wyd-db/convencoes.md` §Cabeçalho de página, §Marcações de evidência e §O que
reprova uma página (`wyd-db-0.1.0.md` §10 aponta as mesmas seções); esta etapa cita, não recopia.

Página publicada no site passa também pelo build do Zensical: `make doc-build` roda
`zensical build --clean --strict` em `wyd-docs/` e reprova link quebrado e âncora inexistente. Os
passos e o que o CI executa estão em `wyd-docs/docs/sistemas/wyd-ops/estrutura-de-pastas-e-modulos.md`
§6 (Como verificar); esta etapa não repete o comando.

### Etapa 2.1 — Skills, MCP e integrações (obrigatório)

O agente carrega o que o projeto já definiu antes de escrever:

1. **Skill da issue primeiro.** O `skill_principal` da página (ou do formulário) é o ponto de entrada;
   as skills do projeto ficam em `.agents/skills/` — comuns em `comuns/`, de sistema em
   `wyd-<sistema>/` — e são lidas inteiras (`SKILL.md` e os recursos que ele cita). O roteador é
   `.agents/skills/README.md`. Skill listada mas não carregada é defeito de execução.
2. **Memória e raciocínio vêm do MCP, não de arquivo.** `V`, 2026-12-14: **dois servidores MCP
configurados, e os dois responderam** — `freebuff-memory` e `freebuff-sequential-thinking`
(comando, saída e data de cada um na Etapa 2.3). Em 2026-12-15 `read_graph` devolveu grafo vazio;
`ia-e-skills.md` ainda cita `server-memory`/`C:\Users\Canta\wyd-memory.jsonl` (divergência registrada na
revisão de 2026-12-15). Leia `freebuff-memory` antes de executar
   (`search_nodes`, `open_nodes`, `read_graph`) e grave o estado no fim (`add_observations`,
   `usar-memoria`); use `freebuff-sequential-thinking` (`sequentialthinking`) para plano com várias
   etapas (`pensar-em-etapas`). Nenhum dos dois substitui arquivo no repositório: decisão mora no
   planejamento, não na memória do servidor.
3. **Integração em vez de cópia.** Issue, PR, release, milestone e mensagem passam pelas integrações
   (GitHub, Slack) ou pelo `gh` já autenticado; o agente nunca cola conteúdo de issue à mão quando a
   API responde. O desfecho do run chega pelo job de notificação no Slack: leia o canal em vez de
   inferir do `gh`.
4. **Ciclo de issue em uma skill.** `executar-issue` cobre identificar a issue no GitHub, carregar as
   skills, planejar, implementar, provar, documentar, abrir PR, acompanhar CI e Slack, revisar, fazer
   merge e atualizar issue e board. Não recrie o fluxo por fora dela.
5. **Registro na entrega.** O PR registra skill e integração usados (seção própria do template);
sem esse registro a revisão não sabe se a regra foi aplicada. O servidor MCP não entra no PR: o
inventário medido da Etapa 2.3 é o dono desse fato, e o estado de trabalho mora no grafo.
6. **Pergunta com opções.** `ask_questions` serve à decisão do dono e também à escolha entre duas
   saídas razoáveis (formato de relatório, ordem de leitura, divisão de uma tarefa). A opção
   recomendada vem primeiro e a descrição diz o custo de cada uma.

**Skills em atraso (2026-12-14).** As skills de `.agents/skills/` descrevem o planejamento anterior.
Não atualize nenhuma enquanto os oito planejamentos não fecharem: a atualização é entrega própria, com
o roteador e a tabela de carregadores de `verificacao-de-skills-e-integracoes.md` §2.1 no mesmo commit.
Falta nessa entrega uma skill de relatório antes/depois — padrão de antes e depois literal, prova por
`git diff --no-index` fora da árvore — para o mesmo retrabalho não voltar.

Não há gate que prove carga de skill — a prova é o registro no PR e o resultado no diff. O gate de
documentação que morava em `wyd-ops/src/wyd_ops/gate` foi removido em 2026-12-14 (`ADR-OPS-0023`).

### Etapa 2.2 — Paralelismo da sessão (obrigatório)

Cada resposta é uma viagem de ida e volta. O agente junta numa só resposta tudo o que não precisa do
resultado da chamada anterior.

**Em paralelo, na mesma resposta:**

- leitura de 5 a 15 arquivos por chamada de `read_files`;
- `code_search` e `glob` juntos, com todos os nomes, erros e caminhos prováveis de uma vez;
- edições em arquivos diferentes;
- processo longo (servidor, gate, build) em segundo plano enquanto o resto é lido;
- terminal visível ao dono, separado dos comandos do agente;
- `read_thread_context` da conversa citada, para reaproveitar decisão já tomada;
- comando que só lê: `git status`, `git diff`, contagem, conferência de citação.

**Nunca em paralelo:**

- gate, teste e build: são **um** comando só, na árvore pronta, com o código de retorno preservado;
- `commit`, `push`, deploy e publicação: mudam estado e são sequenciais;
- a verificação do que acabou de ser editado: depende da edição;
- a decisão do dono: a execução para até `ask_questions` voltar respondida.

Regra de fechamento: a mesma resposta traz as edições e a checagem que as cobre, com o código de retorno
de cada checagem. Checagem que passou não se repete; a prova é o comando e a saída, não o adjetivo.

### Etapa 2.3 — Canais de paralelismo (inventário medido)

O que existe nesta instalação, medido em **2026-12-14**, com a prova de cada canal:

| Canal | Onde está | Prova medida | Escreve arquivo? |
|---|---|---|---|
| `spawn_agents` | ferramenta do cliente Freebuff | o único `agent_type` aceito é `researcher-web`; a chamada com `code-editor` devolveu `Agent "code-editor" is not available to spawn` | **não** |
| agente `researcher-web` | mesma ferramenta | a sonda respondeu com as ferramentas dele: `web_search`, `read_url`, `multi_tool_use.parallel`; nenhuma cria, edita ou apaga arquivo | **não** |
| skills do projeto | `.agents/skills/` — 43 `SKILL.md` (18 em `comuns/`, 25 em `<sistema>/`), roteador em `.agents/skills/README.md` | `find .agents/skills -name SKILL.md \| wc -l` = 43 | **não** (é instrução da sessão atual, não processo separado) |
| MCP | `freebuff-memory` (`npx -y @modelcontextprotocol/server-memory D:\mcp-memory`) e `freebuff-sequential-thinking` (`npx -y @modelcontextprotocol/server-sequential-thinking`), ambos no dispositivo `BritoCantarelli` | **funcionam**: `read_graph` com `observationLimit: 0` devolveu `{"entities": [], "relations": []}` — o grafo está **vazio** — e `sequentialthinking` com 1 passo devolveu `thoughtHistoryLength: 1`, `isError: false` | **não** (o grafo é dado do agente, fora do repositório) |
| CLI externo de agente | `PATH` | `command -v` vazio para `claude`, `codex`, `gemini`, `aider`, `cursor-agent`, `codebuff` e `freebuff` | **não instalado** |
| hook de sessão | Settings → Hooks do cliente; `.freebuff/hooks/` **não existe** na árvore (medido em 2026-12-15) | hook dispara na sessão (`PreToolUse`/`PostToolUse`), não é sub-sessão | **não** |
| comando em segundo plano | `process start` / `run_terminal_command` com `BACKGROUND` | roda processo do sistema, mas a edição de arquivo é regra da Etapa 4 (`write_file`/`str_replace`) | **não** para editar arquivo |

**Conclusão medida:** nenhum canal desta instalação edita arquivo em paralelo. Hoje o paralelismo é o
da Etapa 2.2 — muitas chamadas de leitura e edição na mesma resposta —, e o trabalho de escrita é
sequencial na sessão principal. Os dois servidores MCP respondem, mas não editam arquivo: não são canal
de escrita. Não existe `claude` nem sub-sessão de agente que possa ser delegada.

**Receita para quando o canal existir.** No dia em que `spawn_agents` aceitar um tipo que escreve (ou
houver CLI de agente no `PATH`), divida por **escopo de arquivo disjunto**, até 6 frentes:

| Frente | Escopo | Entrega |
|---|---|---|
| F1 | `planejamento-0.1.0/wyd-db/**` | contagens da série e nomes antigos, com arquivo:linha |
| F2 | `wyd-docs/docs/**` | links quebrados, página órfã e ADR fora do índice |
| F3 | `planejamento-0.1.0/wyd-*/**` (exceto `wyd-db`) | ADR e página obsoleta |
| F4 | `GAP_INVENTORY.md`, `LIMPEZA-*.md`, `README.md` da raiz | registro e pendência |
| F5 | `crates/**`, `wyd-portal/**` | segunda prova no código novo |
| F6 | `.github/**`, `wyd-ops/**` | CI e gate |

Regras da receita: duas frentes nunca editam o mesmo arquivo; cada frente devolve lista `arquivo:linha`
com o que mudou; a sessão principal reconcilia e roda **uma** checagem final, sequencial.

Regra de registro: quem usa sub-agente diz no PR (ou no registro da entrega) quantos agentes rodaram e
qual frente cada um cobriu; agente sem entrega registrada conta como não usado.

### Etapa 3 — Registrar decisão

Decisão estrutural: proposta → aprovação do dono → ADR com contexto, decisão, consequências,
alternativas e **como verificar** → linha fechada em `lacunas.md` com data e evidência. Decisão que
não muda schema, fronteira ou operação não é ADR: fica no documento dono, com ID.

### Etapa 4 — Implementar

Só depois do gate de planejamento. Código novo nasce com teste (TDD), roda o gate do sistema e
mantém a documentação dona atualizada na mesma entrega. Uma issue por vez, sem refatoração fora do
escopo.

---

## 8. Testes

- A política de teste — pirâmide e níveis, limiar de cobertura, alvo E2E por sistema e anti-padrões
  proibidos — é de `planejamento-0.1.0/wyd-ops/docs/planos/estrategia-de-testes.md` §2, §6 e §8. O
  agente lê a seção e aplica; não recria o critério aqui.
- Dado de teste tem factory, sem id mágico, `sleep` como sincronização ou estado global entre testes
  (centralização em §4 do mesmo plano). O dono da estratégia de `wyd-db` é `docs/guia-teste/`.

---

## 9. GitHub, CI e operações

- **Público e gratuito.** Runners padrão do GitHub são gratuitos e ilimitados em repositório
  público; **não** use runner self-hosted em job que executa código de pull request — o próprio
  GitHub desaconselha em repositório público.
- **Hooks do agente.** Regra que precisa valer em toda edição é hook, não lembrete: um `PostToolUse` que
  roda `git diff --check` depois de cada edição pega espaço e marcador de conflito na hora; um
  `PreToolUse` que barra escrita fora da pasta pedida pega erro de escopo antes do arquivo existir. O
  agente propõe o hook, o dono aprova e ele vale na sessão. Hook complementa o `.pre-commit-config.yaml`
  e o gate; não os substitui.
- **Hooks locais.** `.pre-commit-config.yaml` roda higiene de texto (espaço no fim, newline final,
  YAML/JSON, marcador de conflito) e os alvos `rust-fmt`, `next-fmt`, `rust-lint`, `next-lint`,
  `next-typecheck`, `rust-build` e `next-build`. `default_install_hook_types` inclui `pre-push`, mas
  nenhum hook declara esse estágio: `ruff`, `shellcheck` e o gate rodam no CI, não no hook.
  Instalação, uma vez por clone: `pre-commit install`. Hook não substitui gate.
- **Onde mora o quê.** Orquestração de CI (permissão, `if:`, env, ordem, artefato) em
  `.github/workflows/` e `.github/actions/*/action.yml`. O CLI Python `wyd-ops/src/wyd_ops/` e seus
  testes **não existem mais** na árvore (medido em 2026-12-15; a limpeza de 2026-12-14 removeu o gate e
  o build do site passou a ser nativo do Zensical); o que resta em `wyd-ops/` são os Dockerfiles e
  `wyd-ops/scripts/` (inclusive `wyd-ops/scripts/notificacao/*.mjs`). Composite não duplica regra.
- **Documentação valida sozinha.** `make doc-build` roda `zensical build --clean --strict` em
  `wyd-docs/`: link quebrado e âncora inexistente reprovam o build. Não há gate de documentação desde
  2026-12-14 — o pacote `wyd-ops/src/wyd_ops/gate` foi removido por `ADR-OPS-0023`, e a verificação de
  fato (caminho citado, alvo de teste, contagem) passou a ser leitura com evidência.
- CI é feito de workflows por domínio e actions compostas em `.github/actions/`, com permissões
  mínimas, actions fixadas e cache. O estado real (workflows, gates obrigatórios, cache, limites do
  plano gratuito e transição de issues) está em `wyd-docs/docs/sistemas/wyd-ops/devops/index.md`;
  `full-workflow.yml` não existe desde 2026-11-26.
- O site é montado pelo **Zensical** e se configura por `wyd-docs/zensical.toml`: tema, Markdown,
  busca e `strict`. Não reintroduza o arquivo de configuração do MkDocs: ele não existe mais no
  repositório. O site monta a si mesmo com `make doc-build` / `make doc-serve` (Zensical nativo, sem
  script Python do projeto); o plano da troca está em
  `planejamento-0.1.0/wyd-docs/docs/planos/migracao-para-zensical.md`.
- Segredos só em secret do GitHub ou `.env` local ignorado; nunca em workflow, log ou documento.
- Deploy, release, push e criação de recurso no GitHub exigem pedido explícito.
- Free tier de hospedagem serve para desenvolvimento/homologação, **nunca** para produção de jogo:
  os planos gratuitos hibernam, expiram ou têm compute insuficiente.

---

## 10. Manutenção deste arquivo

Atualize quando um fato medido mudar (sistema planejado, ADR aceito, CI funcionando, issue criada),
sempre com data. Não copie tabela de outro documento: aponte o dono. Este arquivo é normativo para
agentes; divergência entre ele e o planejamento é defeito a corrigir aqui.
