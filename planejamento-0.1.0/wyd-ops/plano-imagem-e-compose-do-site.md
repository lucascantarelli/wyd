# Imagem do site e `docker compose` do projeto — plano e decisão

> Pergunta: "quem constrói a imagem do site, quem a publica e como o Compose a consome?"
> Público: quem opera, arquitetura e quem edita o site
> Dono: frente `wyd-ops`
> Base: `docs/arquitetura/adr/adr-ops-0002-hospedagem-producao.md` (runtime é Compose); `docs/arquitetura/adr/adr-ops-0003-arquitetura-hibrida-de-workflows.md` (só `run:` e action própria); `wyd-docs-0.1.0.md` §9.1
> Revisado em: 2026-11-26

**Estado:** decidido pelo dono em **2026-11-22** (pedido de parar de reconstruir o site à mão e ter
o Compose consumindo a imagem), revisto em **2026-11-23** no ponto 6 e em **2026-11-26** para
Buildx/cache/atestados e para remover o `build:` do Compose base. A implementação acompanha esta
página: `wyd-ops/wyd-docs.Dockerfile`, `docker-compose.yml`, `docker-compose.override.yml`,
`docker-compose.monitoring.yml`, `.dockerignore` e o job `imagem-docs` de `.github/workflows/ci.yml`.

**Revisão de 2026-12-09 (decidida pelo dono no pedido da missão):** o Compose passou a ter **três
arquivos** — base com todos os serviços, override de desenvolvimento e monitoramento — e o antigo
`docker-compose.dev.yml` foi absorvido pelo override. Usuário, senha, banco, portas e DSN do PostgreSQL
vêm do `.env` (modelo `.env.example`), não de literal em serviço.

## 1. Problema

O site era construído por comando manual em container a cada verificação, e o repositório não tinha
Compose nenhum. Duas consequências: o build dependia da máquina de quem opera, e não existia artefato
reproduzível — `docker compose up` não subia nada.

## 2. Decisão

1. **O CI constrói a imagem, não a estação.** Um job dedicado (hoje `imagem-docs`, no `ci.yml`) roda o mesmo build
   do gate e publica a imagem.
2. **O registro é o GHCR**, imagem `ghcr.io/lucascantarelli/wyd-docs`, com `SHA` sempre, `develop` em
   `develop` e `latest` em `develop`; no release 0.1.0 a política migra para `main`.
3. **O Compose consome a imagem publicada no arquivo base.** O serviço `docs` não tem `build:` no
   base; o build da árvore de trabalho fica no override de desenvolvimento.
4. **Buildx oficial.** Login e cache usam as actions oficiais de setup do Buildx e de build-push, pinadas por commit, com cache `type=gha` e atestados de provenance/SBOM no push; login usa `GITHUB_TOKEN` em `run:`.
   (A citação anterior trazia os nomes das actions como se fossem caminhos deste repositório; não são — as actions vivem no GitHub, não na árvore.)
5. **O servidor é o do Python**, `http.server`, sem nginx: o site é estático e não precisa de mais
   uma peça para manter.
6. **O caminho da imagem publicada é o arquivo base; o build da árvore é o override.** O Compose base
   referencia `${WYD_DOCS_TAG:-latest}` — a tag que o CI empurra — e **não** tem `build:`. O override,
   carregado automaticamente, troca a imagem para `:dev`, adiciona `build:` e `pull_policy: build` e
   fixa `restart: "no"`, então o build local **não sobrescreve** a imagem publicada. Quem quer a
   imagem publicada usa só o base (`docker compose -f docker-compose.yml ...`): `make docs-up` faz
   `pull` e `up --no-build`; `make rollback` faz o mesmo com a tag indicada, para nunca construir a
   árvore sob uma tag antiga. Produção não roda na máquina de desenvolvimento; `:latest` é consumida
   onde o site é servido. O job `imagem-docs` publica somente em `develop` enquanto `main` estiver
   arquivada (ADR-OPS-0012).
7. **O gate de documentação roda pelo Compose, atrás de perfil e sem montar o site durante o build
   da imagem gate.** O override acrescenta `gate` (perfil `gate`), que executa os testes dos verificadores e o CLI `wyd-ops gate full` (montagem, Zensical, links e todos os
   domínios) em um comando. Seu alvo Dockerfile `gate`
   instala dependências e copia fontes, mas não faz a montagem; assim o comando a executa uma única
   vez. `docker compose --profile gate run --rm gate` valida a árvore de trabalho e sai com o código
   do último verificador; sem
   `--profile gate` o serviço não entra no `up` nem em `docker compose config`. A comparação medida do
   protótipo está em §6; gate verde e contagem permanecem em §5 (dono da contagem:
   `wyd-docs-0.1.0.md` §9.1).

## 3. O que esta decisão **não** faz

| Fora | Dono |
|---|---|
| publicar o site em host de produção | deploy real é decisão separada (`ADR-OPS-0002`, válido a partir da `1.1.0`, e `ADR-OPS-0007`) |
| servir o portal Next.js pelo Compose | `wyd-portal` |
| publicar o site no GitHub Pages | `pages.yml`, inalterado por esta entrega |
| fixar `latest` por digest no Compose | fica `WYD_DOCS_TAG` como override; digest é próximo passo se houver necessidade |

## 4. Arquivos e responsabilidade

| Arquivo | Responsabilidade |
|---|---|
| `wyd-ops/wyd-docs.Dockerfile` | estágio `gate` instala dependências e copia fontes; `build` deriva de `gate` e executa `wyd-ops docs build` (montagem em `build.py` + Zensical); runtime só com `site/` e `python -m http.server` |
| `docker-compose.yml` | base com **todos** os serviços (`docs`, `gate`, `db`, `db-test`, `db-init`, `server-canal-1`, `server-canal-2`, `gateway`, `portal`), sem `build:`; portas, volumes, rede `wyd` e perfis declarados uma vez; todo valor de ambiente vem do `.env` (`POSTGRES_*`, `WYD_DB_PORT`, `WYD_*_PORT`, `WYD_SERVER_CONTROL_TOKEN`) |
| `docker-compose.override.yml` | carregado automaticamente; **só sobrescreve** o que é de dev: `build:` de cada Dockerfile, tag `:dev`, `pull_policy: build` e `restart: "no"`. Não declara serviço novo |
| `docker-compose.monitoring.yml` | **opt-in** (`-f`) e perfil `monitoring`: Prometheus, Loki, Alloy e Grafana na mesma rede `wyd`, portas em loopback, volumes próprios |
| `.dockerignore` | mantém fora do contexto `.git`, `deprecated/`, `wyd-client/` (567 MB), `**/site`, `**/.build`, `.venv`, `.env` |
| job `imagem-docs` de `.github/workflows/ci.yml` | Buildx com cache GHA, fumaça HTTP 200, push no GHCR (só `develop`) e provenance/SBOM no push |

### 4.1 Dockerfiles — auditoria de 2026-12-09

| Dockerfile | Estágios | Runtime | Usuário | Sonda | Veredito |
|---|---|---|---|---|---|
| `wyd-ops/wyd-docs.Dockerfile` | 3 (`gate` → `build` → runtime) | `python:3.15-slim` por digest; só `site/`, sem pip nem fontes | `site` (uid 10001) | HTTP 200 em `/` | correto: `dist-upgrade` para CVE corrigível, build estrito no estágio `build` |
| `wyd-ops/wyd-db.Dockerfile` | 2 (`build` Rust → runtime Debian) | `debian:bookworm-slim` + `postgresql-client` | `wyd` (uid 10001), `HOME=/tmp` | nenhuma (encerra) | correto: o script só lê `/migrations`, `/seeds` e o binário, e escreve só em `/tmp`; nenhum volume precisa de dono |
| `wyd-ops/wyd-admin.Dockerfile` | 2 | Debian slim + `ca-certificates` | `wyd` (uid 10001) | `--health` | correto |
| `wyd-ops/wyd-server.Dockerfile` | 2 | Debian slim, sem `ca-certificates` | `wyd` (uid 10001) | `--health` | correto: não há cliente TLS hoje; entra quando o elo mTLS existir (ADR-OPS-0022) |
| `wyd-ops/wyd-portal.Dockerfile` | 3 (`deps` → `build` → runtime) | `node:26-alpine` por digest; `standalone` + `static` + `public` | `wyd` | `fetch('/')` | correto: `npm ci` só no build; runtime sem `node_modules` de dev |

Comum aos cinco: `FROM` por digest, imagem oficial, estágio de build descartado e `HEALTHCHECK`
onde há processo de longa duração.

**Correção de 2026-12-09 — cache e usuário não-root:**

| Medida | Onde | Efeito |
|---|---|---|
| Cache do BuildKit para dependência | `cargo registry`, `cargo git` e `target` nos três Dockerfiles Rust; `.cache/uv` no `docs`; `.npm` e `.next/cache` no portal | rebuild não baixa de novo o que não mudou; o binário final sai do próprio mount, porque o mount vive até o fim daquele estágio |
| Usuário não-root no one-shot | `wyd-db`: `useradd --system --uid 10001` + `USER wyd` + `HOME=/tmp` | o `db-init.sh` chama `wyd-db` e `psql` contra o banco da rede; não grava em `/migrations`, `/seeds` nem na raiz, então o uid 10001 basta. `HOME=/tmp` evita a busca de `~/.pgpass` num uid sem home |
| Sem mudança nos demais | `docs`, `admin`, `server` e `portal` já rodavam como `site`/`wyd` | nenhum volume do Compose é montado nesses serviços, então não há permissão a ajustar |

**Correção de 2026-12-09 — CVE da base preso no cache de camada:**

O run `48283666168` (PR #479) reprovou `construir e publicar`, `wyd-server` e `wyd-admin` no passo
`Vulnerabilidades da imagem`, e o mesmo aconteceu no run de `develop` em `7b8bd26d` (`48276248936`).
O Trivy achou CVE HIGH **com correção publicada** que o `apt-get upgrade` não aplicou: `libc6`
`2.41-12+deb13u5` com `2.41-12+deb13u6` disponível (`CVE-2026-136270`, imagem do site) e
`2.36-9+deb12u14` com `u15` no Debian do `admin`; mais `util-linux` `2.38.1-5+deb12u3` com
`2.38.1-5+deb12u4` (`CVE-2026-53613`). A causa não é a instrução do Dockerfile: a camada
`RUN apt-get update && apt-get upgrade` tem chave estável e vinha do cache `type=gha`, então o índice
lido era o do primeiro build e o pacote corrigido nunca entrava na imagem.

| Medida | Onde | Efeito |
|---|---|---|
| estágio de runtime nomeado | `AS runtime` nos cinco Dockerfiles | deixa excluir **só** o runtime do cache |
| `no-cache-filters` no build | `.github/actions/imagem/action.yml` (entrada `sem-cache-estagio`) e as duas chamadas do `ci.yml` | `apt-get`/`apk` leem o arquivo do dia em cada build; compilação e download continuam em cache |

Custo: só a camada de runtime refaz o `apt-get`/`apk` a cada build. A linha de base do job é a do run
reprovado de 2026-12-09: `construir e publicar` 53 s, `admin` 2m58s e `server` 1m58s, com o Trivy
como último passo.

**Inviável de propósito, com prova:**

- **`gate` continua root.** O serviço roda `pytest` e o gate sobre a árvore copiada, e os dois escrevem
  cache no próprio código (`__pycache__`, `.pytest_cache`). Rodar como não-root exigiria `chown -R` da
  árvore — cópia de ~1 GB no build — para ganhar um container de desenvolvimento que nunca é publicado.
  O `gate` não é serviço de runtime: o estágio `runtime` da imagem continua com `USER site`.
- **`db` e `db-test` usam a imagem oficial `postgres`.** O entrypoint oficial larga o privilégio para o
  usuário `postgres` depois de preparar o `PGDATA`; fixar `user:` no Compose quebraria a inicialização
  do volume. A imagem é oficial e pinada por digest.
- **Monitoramento (`prometheus`, `loki`, `alloy`, `grafana`) usa a imagem oficial de cada projeto**, que
  já define o próprio usuário (ou `nobody`) no Dockerfile. Trocar isso por `user:` local quebraria os
  caminhos de dados dessas imagens; não há Dockerfile do projeto neles.

**Medição da correção (`V`, 2026-12-09):**

| Medida | Comando | Resultado |
|---|---|---|
| build das cinco imagens do projeto | `docker compose --profile gate build gate`; `docker compose --profile stack build docs gateway portal server-canal-1`; `docker compose --profile db build db-init` | exit 0 nas três chamadas |
| usuário de runtime | `docker inspect <imagem> --format '{{.Config.User}}'` | `wyd` em `server`, `gateway`, `portal` e `db-init`; `site` em `wyd-docs:dev`; vazio (root) em `wyd-docs:gate`, como justificado acima |
| one-shot sem privilégio | `COMPOSE_PROJECT_NAME=wydprova WYD_DB_PORT=55433 docker compose --profile db up -d --wait db` e `run --rm db-init` | banco **healthy**; `apply: 6 passo(s)`, `migrate: 37 aplicada(s)`; `psql` contou 37 linhas no `schema_migrations`; `down -v` saiu 0 |
| cache do BuildKit | rebuild de `docs`, `portal`, `gateway` e `server` no mesmo dia | 26 camadas `CACHED` no log; nenhum erro de `--mount`, o que confirma BuildKit no Compose e no build do CI (build-push-action) |

**Tempo de rebuild com e sem cache mount (`V`, 2026-12-09):** as cinco imagens do
projeto, uma execução por caso, `docker build --no-cache`, Docker Desktop no Windows.
"Quente" = Dockerfile da árvore, com o mount; "frio" = cópia em `/tmp` sem nenhum
mount (a árvore não foi alterada para medir).

| Imagem (`V`) | Quente (s) | Frio (s) | Diferença |
|---|---:|---:|---:|
| `db` (`db-init`) | 371 | 281 | +90 (+32%) |
| `admin` | 350 | 358 | −8 (−2%) |
| `server` | 243 | 241 | +2 (+1%) |
| `docs` | 133 | 135 | −2 (−2%) |
| `portal` | 197 | 183 | +14 (+8%) |

Nenhuma imagem mostrou ganho de tempo. Duas ficaram no ruído, `db` e `portal`
pioraram. O motivo já apareceu no teste anterior: o download que o mount evita é
curto (o registro e o npm já estavam em cache de rede) e o mount em si custa I/O no
disco virtual do Docker Desktop. O `COPY . .` também renova o mtime de todo o
código, então o `cargo` recompila o workspace mesmo com cache quente.

O mount do `target` (removido nesta mesma entrega) custava +61 s no `server`; o
`.next/cache` custava +16 s no `portal`. Ficaram só `cargo registry`, `cargo git`
e `~/.npm`, que não escrevem no mount durante a compilação.

Conclusão: o mount é **neutro a ligeiramente negativo** no tempo total desta
máquina. Ele continua porque o objetivo é não baixar dependência de novo (build sem
rede), não ganhar tempo. Diferenças abaixo de ~10% são ruído: uma execução por caso.

O **dono do layout** é `planejamento-0.1.0/wyd-0.1.0.md` §8: ele diz, para cada tipo de artefato,
onde mora, qual sistema responde e por que esses arquivos ficam na raiz (Compose, override,
`.dockerignore` e `.github/workflows/`). Esta página não repete a tabela — só lista os arquivos desta entrega. Nenhum
deles pode ser copiado para `planejamento-0.1.0/wyd-ops/`: aquela árvore é documentação
(`AGENTS.md` §5, item 6).

## 5. Como verificar (DoD)

```bash
# 1. build local equivalente ao do CI, com as mesmas tags (SHA, develop e latest)
SHA=$(git rev-parse HEAD)
MSYS_NO_PATHCONV=1 docker buildx build --load -f wyd-ops/wyd-docs.Dockerfile \
  -t ghcr.io/lucascantarelli/wyd-docs:$SHA \
  -t ghcr.io/lucascantarelli/wyd-docs:develop \
  -t ghcr.io/lucascantarelli/wyd-docs:latest .

# 2. o Compose padrão sobe a partir dessa imagem, sem construir
MSYS_NO_PATHCONV=1 docker compose up -d docs
curl -fsS -o /dev/null -w '%{http_code}\n' http://127.0.0.1:8000/
curl -fsS http://127.0.0.1:8000/ | grep -o '<title>[^<]*</title>'

# 3. gate de documentação em um comando (montagem, build e verificação)
MSYS_NO_PATHCONV=1 docker compose --profile gate config  # gate.build.target deve ser gate
MSYS_NO_PATHCONV=1 docker compose --profile gate run --rm -T gate
# esperado: exit 0 e a linha "verificação: … ok (N fontes verificadas)" — contagem em
# wyd-docs-0.1.0.md §9.1
```

### 5.1 Medição de 2026-11-23 (`V`)

Host de desenvolvimento, Docker 29.9.2, árvore sem alteração durante as medições. Cada linha é o
comando executado, não a expectativa.

| Passo | Resultado medido |
|---|---|
| build com as três tags (passo 1) | exit **0**, **17 s**, imagem `sha256:f3b15499d90f…`, **194 329 433 bytes**; `:latest`, `:develop` e `:<sha>` apontam para o mesmo id |
| fumaça do workflow, passo por passo: `docker run -d --name docs-smoke -p 8123:8000`, laço de `curl` e `docker rm -f` | `run` exit 0; **HTTP 200 na 2ª tentativa** de 30 — a 1ª devolveu `Empty reply from server` porque o servidor ainda subia, que é justamente o que o laço do job cobre; `rm` exit 0 |
| páginas servidas pelo container | `find /site -name '*.html' \| wc -l` = **269**, igual ao "269 páginas" do gate |
| `docker compose config --services` sem perfil | `docs` — o `gate` não vaza para o `up` |
| `docker compose up -d docs` | exit 0, **sem construir**; a imagem do container é `sha256:f3b15499d90f…` (a do passo 1); HTTP **200**; `<title>WYD 0.1.0 — documentação oficial · WYD 0.1.0</title>`; 269 HTML |
| `docker compose -f docker-compose.yml -f docker-compose.dev.yml up -d docs --build` (comando de então; hoje é `docker compose up -d docs --build`, porque o override carrega sozinho) | exit 0, imagem `:dev` (`sha256:027efb023d40…`), `restart: no`, HTTP 200; `down` exit 0 |
| `docker compose pull docs` | exit **1**: `Image ghcr.io/lucascantarelli/wyd-docs:latest error from registry: denied` — o pacote não existe; só fica verde depois da primeira publicação |
| `docker compose --profile gate run --rm -T gate` | exit **0**: `verificação: 269 páginas, links, âncoras, navegação e sintaxe ok (267 fontes verificadas)` |

**DoD do workflow, cumprido em 2026-11-26:** a primeira execução em `develop` terminou verde,
empurrou `:<sha>`, `:develop` e `:latest` e `docker compose pull docs` baixou a imagem sem construir.
A tabela acima é a medição histórica de 2026-11-23; a prova de produção está em §5.2. O job não tem
passo manual: Buildx constrói/publica, o smoke usa `docker run` e `curl` e a política de push é
decidida pela branch.

### 5.2 Primeira publicação e rollback (`V`, 2026-11-26)

O PR [#205](https://github.com/lucascantarelli/wyd/pull/205) foi integrado em `develop` (`0c4a612`).
A execução real do job de imagem (então `docs-image`) foi o run [`45827609542`](https://github.com/lucascantarelli/wyd/actions/runs/45827609542),
com os quatro checks obrigatórios verdes no PR.

| Passo | Resultado medido |
|---|---|
| `docs-image` em `develop` | exit **0** em 50 s; `:0c4a612…`, `:develop` e `:latest` no GHCR |
| `docker compose pull docs` | exit **0**; imagem `ghcr.io/lucascantarelli/wyd-docs:0c4a612…` baixada do registry |
| Atestados | manifesto de atestação com **SBOM SPDX** e **provenance SLSA v1**; digest atual `sha256:462029e…` |
| `make rollback TAG=f271caab…` | pull + `up --no-build` exit **0**; HTTP **200**; digest `sha256:f789081…` |
| `make rollback TAG=0c4a612a…` | pull + `up --no-build` exit **0**; HTTP **200**; digest `sha256:462029e…` |

O rollback usou duas imagens já publicadas no GHCR, sem construir a árvore local. O runtime nginx
definitivo e o deploy de produção continuam fora desta prova.

### 5.3 Perfil `stack` e monitoramento (`V`, 2026-12-09)

Host de desenvolvimento, Docker 29.9.3, árvore sem alteração durante a medição. Cada linha é o
comando executado e a resposta lida, não a expectativa.

Nenhum valor fixo de Postgres nos três arquivos: `grep -n 'postgres://' docker-compose*.yml` devolve
três linhas, e as três montam o DSN de `${POSTGRES_USER}`, `${POSTGRES_PASSWORD}` e `${POSTGRES_DB}`;
`docker-compose.override.yml` não tem credencial nem variável — só `build:`, tag `:dev` e
`restart: "no"`.

| Passo | Resultado medido |
|---|---|
| `docker compose --profile db up -d --wait db` e `run --rm db-init` | banco **healthy**; `apply: 0 passo(s)` e `migrate: 0 aplicada(s), 37 pulada(s)` em volume já migrado; `db-init` exit **0** |
| `up -d --build` com os perfis `stack` e `monitoring` e os três arquivos | exit **0**; dez containers: `db`, `db-init` (exit 0), `server-canal-1`, `server-canal-2`, `gateway`, `portal`, `docs`, `prometheus`, `loki`, `alloy`, `grafana` |
| `gateway` | `GET 127.0.0.1:7600/health` **200** `{"status":"ok"}`; `GET /ready` **200** `{"pronto":true}`; healthcheck do Compose **healthy** |
| `server-canal-1` | `GET 127.0.0.1:7101/serv00.htm` **200** (`00`); `GET 127.0.0.2:7101/health` **200** `{"ok":true}`; `GET /ready` **200** `{"pronto":true}`; **healthy** |
| `server-canal-2` | `GET 127.0.0.3:7102/health` **200** `{"ok":true}`; `GET /ready` **200** `{"pronto":true}`; **healthy** |
| `portal` antes da correção | `GET 127.0.0.1:3000/` **500** e `GET /api/health` **503** `{"error":"banco indisponível"}`; o log repetia `Error: variável de ambiente ausente: DATABASE_URL`; status **unhealthy**. O serviço declarava só `NODE_ENV`, então o contrato da imagem não chegava ao container |
| `portal` depois da correção (`DATABASE_URL` e `SESSION_SECRET` no serviço, healthcheck em `/api/health`) | `GET /api/health` **200** `{"ok":true,"service":"wyd-portal"}`; `GET /` **200**; healthcheck **healthy** |
| `prometheus` | `GET 127.0.0.1:9090/-/healthy` **200** `Prometheus Server is Healthy.`; `/api/v1/targets` com três alvos `up`: `prometheus localhost:9090`, `wyd-server server-canal-1:9898`, `wyd-server server-canal-2:9899` |
| `docs` no mesmo `up` | **healthy** |
| `grafana` | `GET 127.0.0.1:3001/api/health` **200** (`13.3.2`); `/api/frontend/settings` com `anonymousEnabled: true`; `/api/search?type=dash-db` **200** `[]` e `/api/datasources` **200** (Prometheus e Loki) sem credencial; `/api/user` **401** é o esperado do usuário anônimo, que não tem ID |
| `loki` | primeira sonda `/ready` **503** `Ingester not ready: waiting for 15s after being ready`; as três seguintes `ready`; `loki_ring_members{name="ingester",state="ACTIVE"} 1`; `/loki/api/v1/status/buildinfo` `3.7.11` |
| `alloy` | `failed to create source, skipping … stat /var/log/wyd/*.log: no such file or directory`; o diretório montado tem só `.gitignore` |
| canal → Loki | **não fecha**: `docker logs wyd-server-canal-1-1` tem `event=start modo=eprod-passo0 …`, mas nenhum serviço do `stack` escreve em `/var/log/wyd`; um `prova-alloy.log` criado no diretório montado não apareceu em `{job="wyd-server"}`, nem depois de recriar o `alloy` com o arquivo já presente |

**Observabilidade (`V`, 2026-12-09):** o `grafana` serve o painel para o usuário anônimo como
`Viewer`, e o `loki` fica `ready` com o anel do ingester `ACTIVE`.

**Decisão: o log do canal chega ao `alloy` pelo socket do Docker.** O `server-canal-1` escreve só em
`stdout` (`event=start modo=eprod-passo0 …`), e o serviço não tem opção de log em arquivo — criar uma
seria código novo, fora desta fatia. O `alloy` lê o `stdout` dos containers `wyd-server-canal-*` com
`loki.source.docker`, pelo socket montado somente leitura em `docker-compose.monitoring.yml`. O custo
existe e fica registrado: o socket dá poder de root ao container, e por isso ele só aparece no perfil
`monitoring`, que é local e não sobe por padrão. As alternativas descartadas foram o arquivo escrito
pelo serviço (mudança de código) e o driver de log `loki` do Docker (plugin instalado no host, não
portátil).

**Correção do `loki.source.file`:** o componente recebia `__path__` literal e falhava com `stat
/var/log/wyd/*.log: no such file or directory`, mesmo com arquivo casando o glob — ele não expande
glob. Agora `local.file_match` faz a expansão e o `loki.source.file` consome
`local.file_match.wyd_arquivos.targets`, então o caminho de arquivo continua válido para quando um log
for escrito ali.

**Prova das duas pernas:**

| Passo | Resultado medido |
|---|---|
| `docker restart wyd-server-canal-1-1`; `GET 127.0.0.2:7101/health` | **200** `{"ok":true}` |
| `{container="wyd-server-canal-1-1"} |= "event=start"` no Loki | linha nova `2026-12-09T22:10:11.395Z`, `event=start modo=eprod-passo0 group=1 channel=1 …`, com `job="wyd-server"` e `service="wyd-server"` |
| `prova-glob.log` criado em `wyd-ops/scripts/monitoring/logs` e consultado em `{job="wyd-server"} |= "prova-glob"` | **1 stream**, `filename="/var/log/wyd/prova-glob.log"`, linha `prova-glob 2026-12-09T22:11:00Z`; o arquivo foi apagado depois |

O reinício do canal fecha o tailer antigo e o `alloy` registra uma vez `could not transfer logs … use
of closed network connection`; o tailer novo entrega a linha seguinte, e é ela que aparece no Loki.

**Correção do `portal` (`V`, 2026-12-09):** o serviço no `docker-compose.yml` passou a declarar
`DATABASE_URL` e `SESSION_SECRET`, com `depends_on` no `db` saudável, e o `HEALTHCHECK` da imagem
`wyd-portal.Dockerfile` passou a bater em `/api/health` — a home devolve `500` quando o DSN falta, e
um healthcheck nela confundiria ambiente faltando com aplicação quebrada.

A senha do papel `wyd_portal` tem uma fonte só: `POSTGRES_PASSWORD`. O `db-init.sh` trocou o literal
`test` por essa variável, e é a mesma que o `WYD_MIGRATE_DSN` já usava para logar como `wyd_migrator`;
no `.env` de desenvolvimento o valor continua `test`, então nada muda para quem segue a receita. O
`ALTER ROLE` recebe o nome do papel e a senha por `-v` do `psql`, com o SQL lido do `stdin` — `-c`
não interpola `:'senha'`, e a primeira tentativa reprovou em `syntax error at or near ":"`. Depois da
correção, `db-init` saiu **0** (`apply: 0 passo(s)`, `migrate: 0 aplicada(s), 37 pulada(s)`).

## 6. Risco

| Risco | Efeito | Mitigação |
|---|---|---|
| imagem grande por copiar o repositório no estágio de build | pull lento | estágio de runtime recebe só `site/`; `.dockerignore` corta cliente e legado |
| `latest` mudando sozinho | site servido diverge do commit | `WYD_DOCS_TAG=<sha>` no ambiente que precisa de reprodutibilidade; em desenvolvimento, o override de dev usa `:dev` com `pull_policy: build` |
| build local gravar `:latest` | a imagem baixada é substituída pela da árvore | o build de dev (override) usa `:dev`; quem roda `docker compose up --build docs` aceita a tag da árvore local |
| pacote GHCR privado | `pull` sem `docker login` falha | imagem de documentação pública; se virar privada, o host precisa de credencial |
| workflow duplicar o gate | dois builds do mesmo commit | o gate continua no job `gate-docs` do `ci.yml`; a imagem não reexecuta `gate/checks/links.py` |
| build de gate voltar a montar o site antes do comando | custo extra, duplicando o build | eliminado: `target: gate` termina após copiar fontes; montagem, build e verificação só rodam no comando |

### 6.1 Medição da otimização do gate (`V`, 2026-11-23)

Comparação controlada no mesmo host, com a mesma árvore sem alterações e caches aquecidos. O cenário
anterior usou temporariamente o Dockerfile de `HEAD` com alvo `build`; o novo usou o Dockerfile atual
com alvo `gate`. Ambos executaram `docker compose run` e os mesmos três passos. O tempo inclui
resolução/build da imagem, criação do contêiner, montagem, Zensical e verificação.

| Execução | Antes (alvo `build`, monta durante o build da imagem e de novo no comando) | Depois (alvo `gate`, monta só no comando) |
|---|---:|---:|
| 1 | 60 s | 40 s |
| 2 | 59 s | 51 s |
| Média das duas execuções | 59,4 s | 45,5 s |

Redução média observada: **13,9 s (23%)**. As duas execuções de cada cenário terminaram em exit 0,
com `verificação: 267 páginas, links, âncoras, navegação e sintaxe ok (265 fontes verificadas)` — a
contagem da árvore de então; a de hoje está em §5.1, porque páginas nasceram depois.
A variação entre execuções mostra que este número não é promessa de velocidade nem orçamento de CI.

Prova de que a saída não mudou: hash agregado dos arquivos `/site` da imagem construída com o
Dockerfile anterior e da nova `:dev` — `e37cb201…` em ambas, `diff -qr` sem diferenças. A primeira
execução integrada após a edição do Dockerfile, com cache parcialmente quente, levou 82 s; registrei-a
como observação de validação, mas não a incluí na comparação controlada acima.
