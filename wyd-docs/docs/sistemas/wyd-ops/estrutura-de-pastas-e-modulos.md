# Estrutura de pastas e mapa de documentação por módulo

> Pergunta: "onde mora cada artefato do projeto, qual sistema é dono dele e qual documento detalha cada módulo?"
> Público: Arquitetura, desenvolvimento e agentes
> Dono: `wyd-ops` (layout físico); cada sistema é dono de sua pasta e de seus módulos

**Estado:** proposto. Esta é a **página autoritativa operacional** do layout: o §8 do panorama também descreve o layout; onde os dois divergirem, vale esta página,
porque é a leitura da árvore contra §2.4 que a mantém. Ela não cria pasta, código, issue ou requisito novo.

## 1. Regra de ouro

`planejamento-0.1.0/` é só documentação (`AGENTS.md` §5, item 6). Artefato executável mora na pasta real
do projeto, na raiz. A árvore de §2 é a **árvore medida**; a regra por tipo de artefato
está em §2.4 e o verificador em §6.

- Pasta com `.gitkeep` é **reservada**, não implementada; `.gitkeep` só é aceito nas pastas de §2.4.
- `src/`, `specs/` e `prompts/` só nascem onde o dono abriu uma pergunta própria.
- `skills/` existe em **todo** sistema (decisão do dono): cada pasta tem
  `skills/README.md` como roteador e as skills daquele sistema, no molde de `wyd-db`
  (`§5.14`/`§6.19` do plano diretor). Skill de sistema não é cloud skill por definição: ela é lida pelo
  caminho e só entra na lista fechada de `skill_principal` quando também for registrada como cloud
  skill.
- Nenhum `.rs`, `.sql`, `.ts`, `.py`, `.sh` ou script executável entra em `planejamento-0.1.0/`.
- Script de CI, imagem e política de dependência moram em `wyd-ops/`, não na raiz: `wyd-ops/scripts/`
  (incluindo `ci/`), `wyd-ops/*.Dockerfile` e `wyd-ops/deny.toml`.
- Mudança de fronteira entre sistemas exige decisão registrada (`AGENTS.md` §5, item 10).

## 2. Estrutura reservada e implementada

### 2.1 Raiz

```text
.
├── .agents/ # README, prompts/ e skills/
├── .github/ # workflows/, actions/, ISSUE_TEMPLATE/, CODEOWNERS (caminho fixo)
├── .vscode/ # settings, launch, tasks e extensions (descoberta da IDE)
├── crates/<sistema>/ # crate Rust por sistema; 10 crates
├── wyd-client/tools/              # CLI Rust wyd-captura; membro do workspace
├── planejamento-0.1.0/            # só documentação (panorama, status e 13 sistemas)
├── wyd-docs/ # site Zensical: páginas publicadas e tema
├── wyd-ops/                       # dono de imagem, scripts, política e smoke tests
│ ├── *.Dockerfile # wyd-docs, wyd-server, wyd-admin, wyd-db e wyd-portal
│   ├── deny.toml                  # política do cargo-deny
│ └── scripts/ # db-init.sh, monitoring/ e notificacao/
├── wyd-portal/                    # Next.js: src/app + módulos do plano; tests/ e public/; tsconfig.json e next.config.mjs no topo
├── docker-compose.yml             # raiz por descoberta: todos os serviços, sem build:
├── docker-compose.override.yml    # automático: build, tag `:dev` e restart de dev
├── docker-compose.monitoring.yml  # opt-in: Prometheus, Loki, Alloy e Grafana
├── .dockerignore # raiz por contexto do Docker
├── Makefile                       # fachada de comandos (make doc-build, doc-serve, cargo, npm)
├── rust-toolchain.toml            # descoberta do cargo/rustc
└── AGENTS.md, README.md, LICENSE, .env.example (modelo único de ambiente), .gitignore, .gitattributes, .pre-commit-config.yaml
```

A raiz **não** tem `scripts/`, `deny.toml` nem Dockerfile. `wyd-client/tools/` contém a CLI `wyd-captura`; o planejamento do cliente fica em `planejamento-0.1.0/wyd-client/` e os arquivos do cliente ficam fora do repositório.

### 2.2 Planejamento por sistema

```text
planejamento-0.1.0/
├── wyd-0.1.0.md                   # panorama; §8 registra a origem do layout
├── checklist-aceite-donos.md         # relatório consolidado e índice de artefatos
├── <sistema>/                     # 13 pastas de sistema
│   ├── <sistema>-0.1.0.md         # dashboard e plano diretor
│   ├── lacunas.md                 # dono único de lacuna (exceto wyd-ops)
│   ├── inventario-*.tsv           # evidência de captura/inventário (hoje: wyd-client)
│   ├── docs/
│   │   ├── arquitetura/           # fronteira, contratos, componentes, ADRs
│   │   ├── specs/                 # requisitos, contratos, fluxos, estados
│   │   ├── planos/                # testes, dados, qualidade, riscos, execução e fatias
│   │   ├── roadmap/               # fases, DoD e fatias por issue
│   │   └── modulos.md             # índice de módulos (onde existe)
│   ├── src/.gitkeep               # reservado; nasce com a página aceita
│   ├── prompts/.gitkeep           # só wyd-db, onde a pergunta própria já foi aberta
│ └── skills/README.md # roteador de skills do sistema
└── wyd-ops/
    ├── docs/                      # propostas, prioridade, imagem/Compose, ADR global e planos
    └── src/.gitkeep
```

Não há `.gitkeep` na raiz de um sistema: o dashboard já mantém a pasta. `planejamento-0.1.0/` não
recebe `.sql`, `.rs`, `.ts`, `.py`, `.sh`, manifesto, Dockerfile nem Compose; um plano novo nasce em
`<sistema>/docs/planos/` e uma fatia de produção em `<sistema>/docs/planos/fatia-*.md`.

### 2.3 Rust e testes

```text
crates/<sistema>/
├── Cargo.toml # manifesto próprio; workspace Cargo único na raiz (ADR-OPS-0001)
├── Cargo.lock                     # lock único do workspace, versionado
├── src/
│   ├── lib.rs                     # API pública
│   ├── main.rs                    # composição, quando o crate tem binário
│   └── <módulo>.rs                # um módulo por responsabilidade do plano
├── tests/                         # contrato, sistema e fixtures (quando existirem)
└── migrations/                    # somente wyd-db
```

### 2.4 Regra por tipo de artefato

| Artefato | Lugar previsto | Regra e dono |
|---|---|---|
| plano, dashboard, lacuna, ADR, fatia | `planejamento-0.1.0/<sistema>/` | Markdown/TSV de planejamento; a raiz do planejamento só tem o panorama e o status. Dono: o sistema. |
| evidência e captura | `planejamento-0.1.0/<sistema>/` (`inventario-*.tsv`, `docs/`); binário fora do repositório | Evidência versionada é texto/tabela; binário capturado é ignorado e descrito por hash. Não vira script. Dono: o sistema que mede; captura do cliente em `planejamento-0.1.0/wyd-client/`, análise de build/dependência em `wyd-ops/`. |
| script de CI, banco ou issues | `wyd-ops/scripts/` (CI em `ci/`, relatório do run em `notificacao/`) | Só `wyd-ops`; a raiz não tem `scripts/`. Lógica e formato em `.mjs`; shell só orquestra. Dono: `wyd-ops`. |
| política de dependência | `wyd-ops/deny.toml` | `cargo deny --config wyd-ops/deny.toml`; não fica na raiz. Dono: `wyd-ops`. |
| config de IDE | `.vscode/` na raiz | `settings.json`, `launch.json`, `tasks.json` e `extensions.json`; descoberta da IDE. Dono: `wyd-ops` (experiência de desenvolvimento). |
| Dockerfile de serviço | `wyd-ops/<serviço>.Dockerfile` | Quatro: docs, server, admin e portal; nenhum Dockerfile dentro de `wyd-*` ou crate. Dono: `wyd-ops`. |
| Compose | raiz (`docker-compose*.yml`) | Base com todos os serviços, override automático de dev (build, `:dev`, `restart: "no"`) e monitoramento opt-in; `dockerfile:` sempre aponta para `wyd-ops/`. Dono: `wyd-ops`. |
| código de crate | `crates/<sistema>/` | `Cargo.toml`, `src/` e `tests/`; `migrations/` só no `wyd-db`; o `Cargo.lock` é o da raiz. Dono: o sistema. |
| código do portal | `wyd-portal/src/app` e `src/<módulo>` | Módulos do plano (`auth`, `banco`, `bff`, `admin`, `cache`, `componentes`, `monitoramento`, `observabilidade`); testes em `tests/` (`acessibilidade`, `contrato`, `e2e`, `integracao`, `unidade`). Componente usado por mais de uma rota mora em `src/componentes/`; `src/app/_components/` fica só com componente de uma rota — a pasta com `_` não vira rota. No topo, só `next.config.mjs`, `package*.json`, `tsconfig.json`, `biome.json`, `vitest.config.ts`, `playwright.config.ts` e `AGENTS.md`; `next-env.d.ts`, `*.tsbuildinfo` e `.env.local` são gerados e ignorados — o modelo de ambiente é o `.env.example` da raiz; crie `wyd-portal/.env.local` manualmente. Dono: `wyd-portal`. |
| dados, migration e seed | `crates/wyd-db/migrations/*.sql` | SQL é artefato do `wyd-db`, nunca de `planejamento-0.1.0/`; seed segue a mesma série. Dono: `wyd-db`. |
| site | `wyd-docs/` | `docs/`, `zensical.toml` e `redirects.tsv`; o build estrito é `make doc-build`. Dono: `wyd-docs`. |
| cliente e ferramenta de captura | `planejamento-0.1.0/wyd-client/` e `wyd-client/tools/` | planejamento na pasta do sistema; CLI Rust `wyd-captura` versionada e membro do workspace; arquivos do cliente ficam fora do git. Dono: `wyd-client`. |
| automação Python do cliente | `wyd-client/automacoes/` (`pyproject.toml`, `uv.lock`, `.python-version`, `src/wyd_automacao/`, `tests/`) | decisão de 2026-12-24 (PY-4, plano `migracao-automacao-python.md`); distribuição `wyd-automacao`; única automação do cliente (o legado `.ps1`/`executar.sh`/`client/` foi removido na F7); empacotável em wheel e instalável no Windows; evidências fora do git. Dono: `wyd-client`. |

**Exceções de raiz** são só as que a ferramenta descobre: `.github/`, `.vscode/`, `.agents/`,
`docker-compose*.yml`, `.dockerignore`, `Makefile`, `rust-toolchain.toml` e os arquivos de
repositório (`README`, `AGENTS`, `LICENSE`, `.gitignore`, `.gitattributes`, `.env.example`,
`.pre-commit-config.yaml`).

### 2.5 Portal: por que `src/app`

O plano genérico de D-04 em `wyd-0.1.0.md` §8.7 desenhou `app/` na raiz do portal; a árvore real do
Next.js 16 e o plano de componentes do `wyd-portal` usam `src/app` e `src/<módulo>`. Esta página
resolve o conflito em favor da árvore real: **`wyd-portal/src/app`**, com os módulos de §2.4, e
`tests/` na raiz do portal.

**Sintaxe de rota não é pasta errada:** em `src/app`, `conta/[secao]` é **um** segmento
obrigatório e `mercado/[[...secao]]` é zero ou mais segmentos opcionais; `_components` começa com `_` e
por isso não vira rota. Renomear essas pastas muda URL pública, então é decisão de produto, não de
organização.

**Componente compartilhado fora da rota:** os 9 arquivos de
`wyd-portal/src/app/_components/` foram para `wyd-portal/src/componentes/`, e as 9 importações
`@/app/_components/…` viraram `@/componentes/…`. `npm run typecheck`, `npm run lint` e
`npm run format:check` passam depois da mudança. `src/app/admin/_components/` continua como está: ali
o componente é privado de uma rota. O `docker-compose.override.yml` e `wyd-ops/wyd-portal.Dockerfile` já
apontam para `wyd-portal/`; o Dockerfile continua em `wyd-ops/`, não no portal.

## 3. Mapa de documentação por módulo

| Sistema | Módulo/área | Documento dono | Evidência de organização |
|---|---|---|---|
| Todos | fronteira e componentes | `docs/arquitetura/componentes.md` | auditoria §2: 13 organizados |
| `wyd-db` | provisionamento, repositórios, filas, observabilidade, segurança, baseline | `docs/modulos.md` + `docs/arquitetura/*` | 17 RF + 13 RNF; testes |
| `wyd-ops` | ci, imagem, ambiente, monitoramento, segredos, deploy, verificações, dashboard | `docs/modulos.md` | 7 RF + 5 RNF; contratos O1–O5 aprovados |
| `wyd-core` | tick, ECS, combate, cena, IA | `docs/modulos.md` | 88 RF + 23 RNF |
| `wyd-client` | captura, direitos, inventário, patch | `docs/modulos.md` | 7 RF + 5 RNF |
| `wyd-bots` | bots de QA, carga e convivência | `docs/modulos.md` | 6 RF + 5 RNF |
| `wyd-docs` | site, tema, publicação | `docs/modulos.md` | 7 RF + 5 RNF |
| `wyd-net` | transporte, sessão, rate-limit, hardening | `docs/arquitetura/componentes.md`, `docs/specs/requisitos.md` | 8 RF + 6 RNF |
| `wyd-server` | composição, ECAP, peer de captura | `docs/arquitetura/componentes.md`, `docs/specs/requisitos.md` | 7 RF + 6 RNF |
| `wyd-sim` | fórmulas, curvas, simulações | `docs/arquitetura/componentes.md`, `docs/specs/requisitos.md` | 11 RF + 7 RNF |
| `wyd-protocol` | pacotes, opcodes, offsets, goldens | `docs/arquitetura/componentes.md`, `docs/specs/requisitos.md` | 6 RF + 6 RNF |
| `wyd-launcher` | patch, manifesto, configuração do jogo e updater | `docs/arquitetura/componentes.md`, `docs/specs/requisitos.md` | 10 RF + 5 RNF |
| `wyd-admin` | administração, controle HTTP, custódia | `docs/arquitetura/componentes.md`, `docs/specs/requisitos.md` | 15 RF + 5 RNF |
| `wyd-portal` | BFF, login, cadastro, armaria, mercado | `docs/arquitetura/componentes.md`, `docs/specs/requisitos.md` | 33 RF + 10 RNF |

Seis sistemas já têm `docs/modulos.md` detalhado (`wyd-db`, `wyd-ops`, `wyd-core`, `wyd-client`,
`wyd-bots`, `wyd-docs`). Os sete restantes usam `componentes.md` como documento de módulo — ali estão
responsabilidade, API, invariantes, dependências, testes e risco — e `requisitos.md` para o critério de
aceite. Não há `modulos.md` duplicado nesses sete: a página adicional só nasce quando houver pergunta
própria que `componentes.md` não responda.

### 3.1 Indexação e skills

- Todo `docs/index.md` tem um **Mapa de páginas** que torna alcançável cada página de `docs/`; página
  nova entra no mapa da pasta e no índice, ou a verificação de órfãos falha.
- Os quatro templates de `.github/ISSUE_TEMPLATE/` exigem `skill_principal` em lista fechada. A lista,
  a distinção entre skill em disco e cloud e o dono do valor são da §3 de `template-de-issue.md`; esta
  página não a republica. Skill complementar é opcional e usa a mesma lista. As skills em disco ficam
  em `.agents/skills/`, com as comuns em `comuns/` (execução de issue, revisão, teste, memória e
  raciocínio, auditoria e abertura de sistema) e as de sistema em `wyd-<sistema>/`; o roteador é
  `.agents/skills/README.md`. A revisão de skills lê a lista da §3 do template e a compara com o campo
  `skill_principal` dos quatro formulários nas duas direções; a mesma lista confere o bloco `## Skills`
  das páginas, então skill válida no formulário não pode reprovar a página.
- As skills de `wyd-db` que não entram na lista fechada (`revisar-schema`, `provar-schema`) são lidas
  pelo caminho em `.agents/skills/wyd-db/`: valem dentro do `wyd-db`, e o roteador de
  `skills/README.md` diz quando usar cada uma (requisito e onda em `planejar-sistema`; dado de teste
  em `provar-schema`).
- A revisão confere a regra de dono: roadmap que nomeia a skill, citação que não resolve e página sem
  `**Dono do valor:**` reprovam com arquivo e linha.
- **Fase, dependência, DoD e fora de escopo da fatia são da página da issue, não do roadmap.**
  `roadmap.md` e `fases.md` mantêm só a ordem, o risco e as regras de fatiamento; a tabela de fatias
  cita a página (com `§Skills`) e não repete célula `Fase`, `Requisitos`, `Depende de`, `Entrega`,
  `DoD` ou `Fora`. `index.md` é catálogo: não repete fila, fase, prioridade, bloqueio nem estado —
  aponta o campo da página. A mesma revisão reprova a célula repetida, a página de fatia não citada pelo
  roadmap e o roadmap cujo link de `§Skills` não resolve.
- A revisão de contagens mede páginas de issue, fatias e páginas escritas em **todos** os dashboards e
em `checklist-aceite-donos.md`: citação de página de issue é
conferida contra o `docs/roadmap/` do próprio sistema (ou o total, no status), `N fatias` contra as
páginas de fatia (`wyd-admin` conta IDs `ADM-nn` do roadmap, exceção declarada) e `N páginas
escritas` e `N páginas no wyd-db` contra as páginas `.md` do sistema nomeado. A revisão reprova, nos 13 dashboards, `N tabelas`/`N arquivos` fora da série e `site passa com N
páginas`.
- A verificação alcança também a estrutura e o censo de páginas: `N páginas em `docs/ e cada item `**N na
raiz**` / `**N em `<pasta>/`**` (soma conferida contra a contagem recursiva da pasta), `(N sistemas)`
contra os `*/src/.gitkeep`, `docs/modulos.md em N sistemas` contra os arquivos existentes, e `N páginas
de módulo` só passa com o marcador `planejadas` — o `docs/src/` não existe e a contagem é meta, não
medida. Citação de estado do GitHub (board, issues abertas) não é número corrente: traz a fonte, a data
da leitura e a declaração de que a verificação não a mede.
- Duas frases do status têm regra própria: `os N restantes` (na linha de `docs/modulos.md`) confere
com (sistemas com dashboard) − (arquivos `docs/modulos.md`), e `todos os N planos declaram` confere com
os `plano-de-testes.md` que citam CI, cobertura e monitoramento. `0 órfãos` e percentual de
alcançabilidade não são medidos por verificação nenhuma, então afirmá-los reprova.
- Também têm regra: `plano-de-testes.md` (número de sistemas com arquivos existentes), `N por
  fatia` (total menos as do `wyd-db`) e `N páginas de domínio` (`dicionario-dados/dominio-*.md`).
- Inventário de docs: `alvos/*.md (N páginas)` confere com `specs/alvos/` e `specs/*.md (N páginas)`
  com `specs/` do sistema; contagens de páginas por arquivo em `docs/` conferem com `planejadas`
  quando a pasta ainda não existe. Linha de árvore (com `▲`) e a tabela de ondas (coluna
  **Arquivos**, declarada composição planejada) ficam fora.
- A revisão também cobra a prova do ledger: toda lacuna marcada como fechada precisa citar um artefato existente que trate do item (documento, teste, ADR, migration ou pergunta registrada). As somas publicadas em tabela (linha por sistema e linha `**Total**`) e em fórmula `N = a + p + f + e` devem refletir a medição de fechadas e bloqueadas.
- **Arquivo de IA cita o fato normativo, não o publica.** `AGENTS.md` e as skills de
  `.agents/skills/` não repetem o comando de build, a lista/contagem de sistemas, contagem de ADR, de
  migration/tabela/seed, o limiar de cobertura nem o formato do cabeçalho: cada um tem dono aqui (§2,
  §6), em `wyd-0.1.0.md` §1, no índice de ADRs, em `plano-migrations.md` §3, em
  `estrategia-de-testes.md` §6 e em `wyd-db/docs/convencoes.md` §Cabeçalho de página. A mesma revisão
  reprova a linha que republicar o valor, com arquivo e linha.
- `docs/planos/plano-de-testes.md` de cada sistema declara CI, cobertura e monitoramento com comando
  ou artefato verificável; não há seção vazia nem limiar inventado.

## 4. Cruzamento com a auditoria

| Achado da auditoria | Onde está | Efeito no layout |
|---|---|---|
| 13 sistemas organizados (12 plenos + `wyd-ops` com CI parcial) | `auditoria-de-organizacao.md` §2 | §2.2 e §3 refletem esse veredito |
| `wyd-ops` tem contratos aprovados e CI parcial | `auditoria-de-organizacao.md` §2-§3 | não declarar `wyd-ops` pleno; a implementação permanece |
| 11 sistemas não tinham RF/RNF antes da segunda passada | `auditoria-de-organizacao.md` §3 | §3 lista RF/RNF medidos por sistema |
| `wyd-db` e `wyd-admin` são a referência | `auditoria-de-organizacao.md` §2 | usar como molde, não como cópia |
| `wyd-ops` abriu dashboard, requisitos, teste e roadmap | `wyd-ops-0.1.0.md`; `docs/lacunas.md` | contratos O1–O5 aprovados; aplicação de `Q-OPS-2` continua pendente |

## 5. Cruzamento com a especificação

| Seção de especificação | O que define | Onde refletir |
|---|---|---|
| `wyd-0.1.0.md` §8.1 | `planejamento-0.1.0/` é só documentação | §1 |
| `wyd-0.1.0.md` §8.2 | artefato, lugar e dono | §2.1-§2.3 |
| `wyd-0.1.0.md` §8.3 | arquivos de raiz exigidos pela ferramenta | §2.1 |
| `wyd-0.1.0.md` §8.4 | pastas reservadas | §2.2-§2.3 |
| `wyd-0.1.0.md` §8.5 | o que não criar por analogia | §1 e §2.3 |
| `wyd-0.1.0.md` §8.7 | organização de código, testes e operação | §2.3 e §3 |
| `AGENTS.md` §5 | invariantes, ADR, segredo, estrutura antes de código | §1 e §6 |
| `AGENTS.md` §6 | sistemas e estado de planejamento | §3 |
| `AGENTS.md` §8-§9 | testes, CI e operação | §2.3 e §6 |

## 6. Como verificar

A verificação é a leitura da árvore contra §2.4. A leitura varre a árvore de trabalho (incluindo
`.next/`, `.tmp/`, `.freebuff/` e os arquivos do cliente fora do repositório, e reprova com
`caminho: motivo`:

```bash
make doc-build       # monta o site; link quebrado e âncora inexistente reprovam
make doc-serve       # prévia local do site, com recarga
make rust-test-unit # testes unitários do workspace
```

O que o check exige, além da zona de cada arquivo:

- os 10 crates com `Cargo.toml`, `Cargo.lock` e `src/lib.rs`; `main.rs` em server/admin/signer;
  `migrations/` no `wyd-db`;
- portal com `package.json`, lock, `src/app/page.jsx` e `layout.jsx`; site com `docs/` e
  `zensical.toml`;
- os `wyd-ops/*.Dockerfile`, os scripts em `wyd-ops/scripts/` e `deny.toml`;
- todo `dockerfile:` do Compose aponta para arquivo existente e o Compose base não tem `build:`;
- scripts de operação vivem em `wyd-ops/scripts/`, sem pasta `scripts/` na raiz;
- `.vscode/`: os quatro JSONC parseiam sem chave repetida, cada chave de `settings.json` tem
  origem (nativa do VS Code ou contribuída por extensão de `extensions.json`) e cada task/launch
  aponta para alvo vivo (`make <alvo>` do `Makefile`, `crates/<crate>`, `[[test]]` do crate, e o
  `pickString` de crate igual aos crates portáteis, sem o `UI_EXCLUIDA`).

O modelo de ambiente é verificado pelo domínio `ambiente`: todo nome que o código lê (`env::var`,
constantes `*_ENV`, `process.env`, `os.environ`) está no `.env.example` da raiz e entre crases no
`README.md`; todo nome do modelo é lido por código, Compose, workflow ou script; e não existe
segundo `.env.example` em subpasta.

Conferências manuais complementares:

```bash
# 1. nenhum artefato executável dentro do planejamento (saída vazia)
find planejamento-0.1.0 -type f \( -name '*.rs' -o -name '*.sql' -o -name '*.ts' \
  -o -name '*.py' -o -name '*.sh' \)

# 2. Dockerfiles do projeto, todos em wyd-ops/
find wyd-ops -maxdepth 1 -name '*.Dockerfile'

# 3. workflows atuais
ls .github/workflows

# 4. templates declaram skill existente
grep -A12 'id: skill_principal' .github/ISSUE_TEMPLATE/*.yml
ls .agents/skills
```

## 7. Decisões e perguntas abertas

- `wyd-ops` tem os contratos O1–O5 aprovados; a implementação continua pendente, então ele
  não é declarado pleno.
- Criar issue, milestone, board, commit, push ou deploy continua sendo ato explícito do usuário.
- Nenhum número de censo ou contagem foi alterado por esta página.
- A implementação da árvore de `src/` e das specs de teste continua subordinada à página `aceita` e ao
  critério de aceite do sistema (`AGENTS.md` §5, item 1).

## 8. Definition of Done

Esta página fecha quando:

1. o layout de §8 do panorama estiver refletido sem duplicação conflitante;
2. o mapa de módulos apontar para o documento dono de cada sistema;
3. os links internos e âncoras passarem no build estrito;
4. a auditoria e as seções de especificação estiverem citadas por nome e seção;
5. nenhuma pasta ou código tiver sido criado por esta página.
