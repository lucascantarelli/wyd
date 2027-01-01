# AGENTS.md — WYD 0.1.0 (Rust)

Instruções para agentes de IA e para quem entra no repositório sem contexto. Este arquivo vale para
todo o repositório. Ele **não** repete regra de sistema: aponta o dono.

---

## 1. O que é este projeto

WYD é a reimplementação do MMORPG **WYD2** (distribuído no Brasil pela Ongame) em Rust, PostgreSQL e
Next.js, com launcher Tauri, documentação Zensical e operação em Docker. O alvo é a versão `1.0.0`,
planejada sistema por sistema antes de qualquer implementação.

O repositório é **público** e todo o ferramental precisa caber no gratuito (GitHub Free, runners
hospedados, serviços sem cartão). A branch padrão é `develop`; `main` é release.

---

## 2. Ordem de leitura obrigatória

1. `planejamento-0.1.0/README.md` — índice mestre: o que é cada pasta e qual é o dono de cada fato.
   Depois, `planejamento-0.1.0/wyd-0.1.0.md` — panorama e plano de fases.
2. `planejamento-0.1.0/<sistema>/` — plano do sistema em que você vai trabalhar.
3. Para `wyd-db` (piloto): `wyd-db-0.1.0.md` (plano diretor), `lacunas.md` (registro único de
   lacuna, dono e prazo) e `docs/convencoes.md` (contrato de leitura).

Se o pedido não indicar o sistema, identifique-o antes de escrever qualquer arquivo.

---

## 3. Hierarquia de fontes de verdade

| Nível | Fonte | Como usar | Proibido |
|---|---|---|---|
| 1 | `planejamento-0.1.0/` | decide o que a `0.1.0` é | tratar como rascunho descartável |
| 2 | `lacunas.md` do sistema | dono único de lacuna, decisão pendente e marco | fechar lacuna sem o dono |
| 3 | ADRs aceitos (`docs/arquitetura/adr/`) | decisão estrutural vigente | criar ADR para “documentar” prática sem decisão |
| 4 | `README.md` da raiz | resumo do repositório | usá-lo para contagem ou estado fino |

Regra de ouro: **o nível 1 decide.** Uma hipótese entra como `H`, nunca como fato, e só vira regra
depois de verificada na fonte nova.

---

## 4. Estado atual

| Fato | Estado atual |
|---|---|
| Fase | execução por fatias; **nada em produção** e nenhum serviço no ar |
| Fonte de contagens | `planejamento-0.1.0/wyd-0.1.0.md` §1 e §7; este arquivo não replica contagem |
| Sistemas | a lista está em §6, com o dono de cada sistema e de cada fato |
| `wyd-db` | piloto com schema, migrations, runner e operação documentados; lacunas em `planejamento-0.1.0/wyd-db/lacunas.md` §1 |
| `wyd-protocol` | biblioteca com codec, opcodes, payloads e goldens; handshake de fio ainda não provado por captura |
| `wyd-docs` | site Zensical em `wyd-docs/` (configuração em `wyd-docs/zensical.toml`); build estrito via `make doc-build` |
| `wyd-admin` | API interna com 11 rotas de ação, 3 utilitárias, autenticação, idempotência e testes PostgreSQL |
| `wyd-portal` | Next.js com 19 páginas e 23 rotas de API; domínio em `src/dominio/`, casos de uso em `src/aplicacao/`, adaptadores em `src/adaptadores/`, sessão/argon2/TOTP em `src/auth/` e composição em `src/bootstrap/`; o SQL vive no gateway `wyd-admin` |
| Código Rust | workspace Cargo único na raiz (`ADR-OPS-0001`): 10 pacotes em `crates/` (`wyd-db`, `wyd-admin`, `wyd-server`, `wyd-net`, `wyd-core`, `wyd-sim`, `wyd-bots`, `wyd-protocol`, `wyd-launcher`, `wyd-launcher-ui`), mais a CLI `wyd-captura` em `wyd-client/tools/`, e um `Cargo.lock`; `rust-toolchain.toml` e `Makefile` na raiz |
| `wyd-client` | CLI de captura `wyd-captura` em `wyd-client/tools/` (membro do workspace, 58 testes verdes em 2026-12-26 (54 unitários, 2 de integração e 2 da guarda de 300 linhas), com `contas` gerando/conferindo `contas.seed`/`contas.dev` a partir do `.env`, suporte a duas sessões ECAP em loopbacks distintos e cliente TCP de controle com prazos e erro tipificado); os arquivos do cliente ficam fora do repositório; o `captura executar` da automação cobre `F-login` (recusa), `F-cena`, `F-movimento`, `F-habilidades` e `F-guilda`; capturas de 2026-12-30 em `D:\WYD\capture` (9 completas, 0 aceitas) prontas para segunda leitura, com índice em `D:\WYD\capture\LEIAME.md` |
| CI | `.github/workflows/ci.yml` executa código (reusable `_rust.yml`), banco, documentação, segurança, portal e imagem; `_cobertura.yml` e `_notificar.yml` são reusables; `pages.yml` publica o site em `develop`; `code-stable.yml` sinaliza `stable`; `images.yml` verifica frescor de digest; `release.yml` (tag) e `issue-status.yml` são runs próprios. O detalhe vigente é de `wyd-docs/docs/sistemas/wyd-ops/devops/index.md` |
| Imagem e Compose | GHCR público `ghcr.io/lucascantarelli/wyd-docs` com `:SHA`, `:develop` e `:latest`; Compose com `docker-compose.yml`, `docker-compose.override.yml` e `docker-compose.monitoring.yml`; rollback por tag com `TAG=<sha> docker compose up -d --no-build`. Runtime nginx definitivo e produção seguem pendentes |

---

## 5. Invariantes que não se negociam

1. **Planejar antes de codar.** Nenhum arquivo de código, migration ou teste nasce antes de a página
   que o descreve estar `aceita` e o aceite do sistema fechar.
2. **Fonte atual é a verdade.** Dado sem verificação no especificação atual é hipótese `H`.
3. **ADR só existe quando uma decisão foi tomada.** O índice lista os ADRs aceitos vigentes em
   `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md`; esta seção não repete a contagem. Decisão
   sem “sim” do dono é `proposta`, não `aceito`. ADR substituído sai do índice e da árvore.
4. **Toda afirmação carrega evidência:** `V` (verificado por comando ou arquivo), `H`
   (hipótese, com o ID da lacuna que a fecha) ou `P` (planejado). Presente do indicativo sem `V` é
   erro de escrita.
5. **Um fato, um dono.** Número, regra e DDL moram em um arquivo; os demais citam. Se duas páginas
   podem divergir sobre o mesmo número, uma está errada por construção.
6. **`planejamento-0.1.0/` é documentação.** Não crie `.sql`, `.rs`, `.ts`, `.py` nem script
   executável dentro dela. Artefato executável nasce na pasta real do projeto, na raiz; qual pasta, qual sistema é dono e quais arquivos ficam na raiz por exigência de ferramenta estão em
`planejamento-0.1.0/wyd-0.1.0.md` §8 e na página autoritativa operacional
`wyd-docs/docs/sistemas/wyd-ops/estrutura-de-pastas-e-modulos.md` §2.4 — não repita a tabela aqui. A
verificação é a leitura da árvore contra §2.4.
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
onde mora cada artefato é §8 do panorama. **Abertura inicial** significou fronteira,
contratos e lacunas nomeadas; hoje há páginas `aceitas` em todos os sistemas, o `wyd-admin` entregou a
fase 1 e `wyd-net`, `wyd-core`, `wyd-sim`, `wyd-bots`, `wyd-server` e `wyd-portal` têm fatias
implementadas. Isso **não** significa sistema completo: handshake de fio, produção e release continuam
fora.

Publicação no site é ato à parte: **arquitetura aprova** o sistema novo (nome, fronteira e pasta em
`planejamento-0.1.0/`); **documentação publica**. Decisão
(`LPDOC-08`, fechada em `planejamento-0.1.0/wyd-docs/lacunas.md`).

Dependência de leitura entre sistemas: `wyd-protocol` → `wyd-net` → `wyd-core` → `wyd-server`;
`wyd-db` serve `wyd-server`, `wyd-portal` e `wyd-admin`; `wyd-ops` opera todos. O mapa vigente —
grafo, contratos com dono e estado, o que já pode ser ligado e as ondas de execução — é
`planejamento-0.1.0/wyd-0.1.0.md` §7; esta frase não é dona da dependência.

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

Toda página nova passa pelo critério de aceite do sistema. O formato — cabeçalho, linha de estado,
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
2. **Memória e raciocínio vêm do MCP, não de arquivo. Dois servidores MCP
configurados, e os dois responderam** — `freebuff-memory` e `freebuff-sequential-thinking`
(inventário na Etapa 2.3). A documentação está alinhada
(`ia-e-skills.md` §3–§4); o grafo é pista, não fonte. Leia `freebuff-memory` antes de executar
   (`search_nodes`, `open_nodes`, `read_graph`) e grave o estado no fim (`add_observations`); use
   `freebuff-sequential-thinking` (`sequentialthinking`) para plano com várias etapas — tudo em
   `usar-mcp`. Nenhum dos dois substitui arquivo no repositório: decisão mora no planejamento, não
   na memória do servidor.
3. **Integração em vez de cópia.** Issue, PR, release, milestone e mensagem passam pelas integrações
   (GitHub, Slack) ou pelo `gh` já autenticado; o agente nunca cola conteúdo de issue à mão quando a
   API responde. O desfecho do run chega pelo job de notificação no Slack: leia o canal em vez de
   inferir do `gh`.
4. **Ciclo de issue em uma skill.** `executar-issue` cobre identificar a issue no GitHub, carregar as
   skills, planejar, implementar, provar, documentar, abrir PR, acompanhar CI e Slack, revisar, fazer
   merge e atualizar issue e board. Não recrie o fluxo por fora dela.
5. **Registro na entrega.** O PR registra skill e integração usados (seção própria do template);
sem esse registro a revisão não sabe se a regra foi aplicada. O servidor MCP não entra no PR: o
inventário da Etapa 2.3 é o dono desse fato, e o estado de trabalho mora no grafo.
6. **Pergunta com opções.** `ask_questions` serve à decisão do dono e também à escolha entre duas
   saídas razoáveis (formato de relatório, ordem de leitura, divisão de uma tarefa). A opção
   recomendada vem primeiro e a descrição diz o custo de cada uma.

**Skills alinhadas.** As skills de `.agents/skills/` e `ia-e-skills.md` foram
atualizadas ao disco: MCP `freebuff-memory`/`freebuff-sequential-thinking`, ferramentas Freebuff e fluxo
de branch/worktree (`usar-ferramentas`).
Segue recomendada uma skill de relatório antes/depois — padrão de antes e depois literal, prova por
`git diff --no-index` fora da árvore — para o mesmo retrabalho não voltar.

A prova de carga de skill é o registro no PR e o resultado no diff.

### Etapa 2.2 — Paralelismo da sessão (obrigatório)

Cada resposta é uma viagem de ida e volta. O agente junta numa só resposta tudo o que não precisa do
resultado da chamada anterior.

**Em paralelo, na mesma resposta:**

- leitura de 5 a 15 arquivos por chamada de `read_files`;
- `code_search` e `glob` juntos, com todos os nomes, erros e caminhos prováveis de uma vez;
- edições em arquivos diferentes;
- processo longo (servidor, build, checagem) em segundo plano enquanto o resto é lido;
- terminal visível ao dono, separado dos comandos do agente;
- `read_thread_context` da conversa citada, para reaproveitar decisão já tomada;
- comando que só lê: `git status`, `git diff`, contagem, conferência de citação.

**Nunca em paralelo:**

- checagem, teste e build: são **um** comando só, na árvore pronta, com o código de retorno preservado;
- `commit`, `push`, deploy e publicação: mudam estado e são sequenciais;
- a verificação do que acabou de ser editado: depende da edição;
- a decisão do dono: a execução para até `ask_questions` voltar respondida.

Regra de fechamento: a mesma resposta traz as edições e a checagem que as cobre, com o código de retorno
de cada checagem. Checagem que passou não se repete; a prova é o comando e a saída, não o adjetivo.

### Etapa 2.3 — Canais de paralelismo (inventário medido)

O que existe nesta instalação, com a prova de cada canal:

| Canal | Onde está | Prova medida | Escreve arquivo? |
|---|---|---|---|
| `spawn_agents` | ferramenta do cliente Freebuff | o único `agent_type` aceito é `researcher-web`; a chamada com `code-editor` devolveu `Agent "code-editor" is not available to spawn` e a sonda de 2027-01-01 com `file-picker` devolveu `Agent "file-picker" is not available to spawn` | **não** |
| agente `researcher-web` | mesma ferramenta | a sonda respondeu com as ferramentas dele: `web_search`, `read_url`, `multi_tool_use.parallel`; nenhuma cria, edita ou apaga arquivo | **não** |
| skills do projeto | `.agents/skills/` — 39 `SKILL.md` (17 em `comuns/`, 22 em `<sistema>/`), roteador em `.agents/skills/README.md` | `find .agents/skills -name SKILL.md \| wc -l` = 39 | **não** (é instrução da sessão atual, não processo separado) |
| MCP | `freebuff-memory` e `freebuff-sequential-thinking`, ambos no dispositivo `BritoCantarelli` | **funcionam**: `read_graph` com `observationLimit: 0` devolveu 24 entidades e 14 relações em 2027-01-01 (o grafo estava vazio em 2026-12-15) e `sequentialthinking` com 1 passo devolveu `thoughtHistoryLength: 1`, `isError: false` | **não** (o grafo é dado do agente, fora do repositório) |
| CLI externo de agente | `PATH` | `command -v` vazio para `claude`, `codex`, `gemini`, `aider`, `cursor-agent`, `codebuff` e `freebuff` | **não instalado** |
| hook de sessão | Settings → Hooks do cliente | hook dispara na sessão (`PreToolUse`/`PostToolUse`), não é sub-sessão | **não** |
| comando em segundo plano | `process start` / `run_terminal_command` com `BACKGROUND` | roda processo do sistema, mas a edição de arquivo é regra da Etapa 4 (`write_file`/`str_replace`) | **não** para editar arquivo |

**Conclusão medida:** nenhum canal desta instalação edita arquivo em paralelo. Hoje o paralelismo é o
da Etapa 2.2 — muitas chamadas de leitura e edição na mesma resposta —, e o trabalho de escrita é
sequencial na sessão principal. Os dois servidores MCP respondem, mas não editam arquivo: não são canal
de escrita. Não existe `claude` nem sub-sessão de agente que possa ser delegada.

**Receita para quando o canal existir.** No dia em que `spawn_agents` aceitar um tipo que escreve (ou
houver CLI de agente no `PATH`), divida por **escopo de arquivo disjunto**, até 6 frentes:

| Frente | Escopo | Entrega |
|---|---|---|
| F1 | `planejamento-0.1.0/wyd-db/**` | contagens da série e nomes divergentes, com arquivo:linha |
| F2 | `wyd-docs/docs/**` | links quebrados, página órfã e ADR fora do índice |
| F3 | `planejamento-0.1.0/wyd-*/**` (exceto `wyd-db`) | ADR fora do índice e página sem dono |
| F4 | `GAP_INVENTORY.md` e `README.md` da raiz | registro e pendência |
| F5 | `crates/**`, `wyd-portal/**` | segunda prova no código novo |
| F6 | `.github/**`, `wyd-ops/**` | CI e imagens |

Regras da receita: duas frentes nunca editam o mesmo arquivo; cada frente devolve lista `arquivo:linha`
com o que mudou; a sessão principal reconcilia e roda **uma** checagem final, sequencial.

Regra de registro: quem usa sub-agente diz no PR (ou no registro da entrega) quantos agentes rodaram e
qual frente cada um cobriu; agente sem entrega registrada conta como não usado.

### Etapa 3 — Registrar decisão

Decisão estrutural: proposta → aprovação do dono → ADR com contexto, decisão, consequências,
alternativas e **como verificar** → linha fechada em `lacunas.md` com evidência. Decisão que
não muda schema, fronteira ou operação não é ADR: fica no documento dono, com ID.

### Etapa 4 — Implementar

Só depois do aceite do planejamento. Código novo nasce com teste (TDD), roda os testes e o build de
documentação e mantém a documentação dona atualizada na mesma entrega. Uma issue por vez, sem refatoração fora do
escopo.

---

## 8. Testes

- A política de teste — pirâmide e níveis, limiar de cobertura, alvo E2E por sistema e anti-padrões
  proibidos — é de `planejamento-0.1.0/wyd-ops/docs/planos/estrategia-de-testes.md` §2, §6 e §8. O
  agente lê a seção e aplica; não recria o critério aqui.
- Dado de teste tem factory, sem id mágico, `sleep` como sincronização ou estado global entre testes
  (centralização em §4 do mesmo plano). O dono da estratégia de `wyd-db` é `docs/guia-teste/`.
- **Banco local.** Todo teste que usa PostgreSQL roda no PostgreSQL local já atualizado (Compose
  `db`, base `wyd` ou cópia local no mesmo servidor para alvos destrutivos), com DSNs exportados do
  `.env` por variável de ambiente (`WYD_DB_TEST_URL`/`WYD_DB_TEST_DSN`, `WYD_ADMIN_TEST_URL`,
  `WYD_DB_URL_ADMIN`, `WYD_SERVER_TEST_URL`, `DATABASE_URL`). Não suba ambiente descartável para
  provar o fluxo local, não aponte `down/up`/`TRUNCATE` para o `wyd` de desenvolvimento e nunca copie
  DSN ou senha para comando, documento, log ou relatório. Testes de processo do `wyd-admin` e E2E
  portal→admin rodam seriais (`RUST_TEST_THREADS=1`) e com `WYD_SERVER_CONTROL_URLS` fora do
  ambiente quando herdado inválido; o E2E real do portal usa a base local separada (`wyd_test`).
- **Infra local é a infra de teste.** Use o Compose/banco local já disponível (`docker compose ps`
  mostra os serviços saudáveis, banco `wyd`, portal em `127.0.0.1:3000` e canais em `7101`/`8281`);
  não suba servidor, relay, base ou contêiner temporário para provar fluxo.
- **Fluxo real sempre pela automação.** Teste de fluxo do cliente 7662, captura, relay, restart,
  visibilidade e login roda pelos comandos `wyd-automacao` em `wyd-client/automacoes/` (CLI do
  pacote, não script avulso, PowerShell/Python solto ou `WYDLauncher.exe` chamado à mão). Se faltar
  suporte na automação para o fluxo ou para a infra local, implemente o recurso na própria
  automação e documente o comando; não contorne com script temporário.
- **Disco local: use a unidade D:.** Arquivo de build, teste, log, captura e diagnóstico mora em
  `D:`, que tem espaço sobrando; a unidade `C:` guarda o sistema e a imagem do WSL e não pode encher.
  No WSL, `~/.cargo/config.toml` aponta `target-dir` para `/mnt/d/wyd-build/target` e   `TMPDIR` para `/mnt/d/wyd-build/tmp`; no Windows, `D:\WYD` e `D:\wyd-client` já são o padrão. No WSL, o
  shell de login exporta `TMPDIR` em DrvFs e o capture do pytest fica lento ou falha nesse mount; os
  alvos Python do Makefile (`py-test`, `py-test-windows`, `py-cov`) trocam `TMPDIR`/`--basetemp` para
  `/var/tmp/wyd-pytest` (ext4, fora do repositório) e removem o resíduo ao final. Nada de build,
  log, dump ou executável de diagnóstico em `C:`, em `%TEMP%` do Windows ou em `/tmp` do WSL. Ao
  fim de build, teste ou captura, apague o resíduo (diretório `target/`, temporários, dumps, logs e
  binários de diagnóstico) antes de encerrar a tarefa; resíduo que sobra é limpo na hora, não no fim
  do dia.
- **WSL: execute dentro da distro.** Rode comando Linux direto no shell do WSL quando a sessão
  tiver terminal dentro da distro; `wsl.exe` é só para quem está num terminal do Windows. Nesse
  caso, use uma chamada por script em vez de muitos comandos avulsos:
  `wsl.exe -d archlinux --cd /home/lucas/repositorios/wyd -- bash -lc 'bash /mnt/d/wyd-build/tmp/<script>.sh'`,
  com o script em `D:` (sem CRLF), sem `cd ... &&` empilhado e sem aspas aninhadas; o código de
  retorno é o do comando Linux. Serviço que escuta em `127.0.0.1` no WSL aparece em `localhost` no
  Windows pelo encaminhamento padrão (`wslrelay`); porta já ocupada por ele (ex.: `8281`) exige
  outro IP de loopback no lado Windows (`127.0.0.2:8281` no ECAP). A imagem da distro mora em
  `D:\wsl\archlinux`; `wsl --shutdown` com o workspace aberto em `\\wsl.localhost` reinicia a
  distro na hora.
- **Limites de ambiente.** Alvos que exigem cluster sem papéis (`provision_pg`) são registrados como
  bloqueio/condição de ambiente; não altere o banco de desenvolvimento nem o CI para contornar.
  `reversibilidade_pg` roda em transação com `ROLLBACK` na base local preparada, sem recriar base.
  Teste que exige cliente 7662 real só conta como executado com evidência do cliente; o que não
  rodou é listado.

---

## 9. GitHub, CI e operações

- **Público e gratuito.** Runners padrão do GitHub são gratuitos e ilimitados em repositório
  público; **não** use runner self-hosted em job que executa código de pull request — o próprio
  GitHub desaconselha em repositório público.
- **Hooks do agente.** Regra que precisa valer em toda edição é hook, não lembrete: um `PostToolUse` que
  roda `git diff --check` depois de cada edição pega espaço e marcador de conflito na hora; um
  `PreToolUse` que barra escrita fora da pasta pedida pega erro de escopo antes do arquivo existir. O
  agente propõe o hook, o dono aprova e ele vale na sessão. Hook complementa o `.pre-commit-config.yaml`
  e as checagens; não as substitui.
- **Hooks locais.** `.pre-commit-config.yaml` roda higiene de texto (espaço no fim, newline final,
  YAML/JSON, marcador de conflito) e os alvos `rust-fmt`, `next-fmt`, `rust-lint`, `next-lint`,
  `next-typecheck`, `rust-build` e `next-build`. `default_install_hook_types` inclui `pre-push`, mas
  nenhum hook declara esse estágio: `ruff`, `shellcheck` e as checagens do CI rodam no CI, não no hook.
  Instalação, uma vez por clone: `pre-commit install`. Hook não substitui checagem.
- **Onde mora o quê.** Orquestração de CI (permissão, `if:`, env, ordem, artefato) em
  `.github/workflows/` e `.github/actions/*/action.yml`. O que resta em `wyd-ops/` são os Dockerfiles e
  `wyd-ops/scripts/` (inclusive `wyd-ops/scripts/notificacao/*.mjs`). Composite não duplica regra.
- **Documentação valida sozinha.** `make doc-build` roda `zensical build --clean --strict` em
  `wyd-docs/`: link quebrado e âncora inexistente reprovam o build. A verificação de fato (caminho
  citado, alvo de teste, contagem) é leitura com evidência.
- CI é feito de workflows por domínio e actions compostas em `.github/actions/`, com permissões
  mínimas, actions fixadas e cache. O estado real (workflows, checks obrigatórios, cache, limites do
  plano gratuito e transição de issues) está em `wyd-docs/docs/sistemas/wyd-ops/devops/index.md`;

- O site é montado pelo **Zensical** e se configura por `wyd-docs/zensical.toml`: tema, Markdown,
  busca e `strict`. O site monta a si mesmo com `make doc-build` / `make doc-serve` (Zensical nativo, sem
  script Python do projeto).

- Segredos só em secret do GitHub ou `.env` local ignorado; nunca em workflow, log ou documento.
- Deploy, release, push e criação de recurso no GitHub exigem pedido explícito.
- Free tier de hospedagem serve para desenvolvimento/homologação, **nunca** para produção de jogo:
  os planos gratuitos hibernam, expiram ou têm compute insuficiente.

---

## 10. Manutenção deste arquivo

Atualize quando um fato mudar (sistema planejado, ADR aceito, CI funcionando, issue criada). Não copie
tabela de outro documento: aponte o dono. Este arquivo é normativo para agentes; divergência entre ele
e o planejamento é defeito a corrigir aqui.
