# wyd-portal 0.1.0 — plano diretor do portal e da área administrativa

> **Estado: APROVADO em 2026-11-20.** Este documento abre o planejamento do `wyd-portal` e mede o
> que existe; ele não é a especificação de tela nem substituto de `docs/`. O escopo foi decidido pelo
> dono em 2026-11-20 (`M21`, `wyd-db/lacunas.md` §2.3): portal público **e** área administrativa
> inteira, com o administrador configurando o servidor pelo portal. O desenho por rota, permissão e
> tabela vive nas páginas de `docs/`, também aprovadas nessa data.
>
> Base medida em 2026-11-20: `planejamento-0.1.0/wyd-portal/` tinha **2 arquivos** (`.gitkeep` e
> `wyd-portal-prompt.md`, 148 linhas) e nenhuma página de planejamento. Nada de código existia em
> `wyd-portal/` naquela data. Em **2026-12-04** o portal é um site Next.js com as 12 fatias F0–F11
> entregues (PR #336; F0 `#160` e F1–F11 `#161`–`#171`): 19 páginas, 23 rotas de API, domínio em `src/dominio/` e casos de uso em `src/aplicacao/`,
> E2E em `tests/e2e/planejamento.mjs` e job `portal` no CI.
>
> Referência, nunca fonte: o prompt do portal (`wyd-portal-prompt.md`) é **orientação de produto**
> (`H`); o que vale é o que está decidido no planejamento novo e no `wyd-db`. A última lacuna,
> `LAC-POR-09`, fechou em 2026-11-23; o portal está em **0 abertas, 0 propostas e 10 fechadas** (`LAC-POR-10` fechou em 2026-12-06).
>
> Estado do conjunto (`V`, 2026-11-29): [`checklist-aceite-donos.md`](../checklist-aceite-donos.md) ·
> decisões do dono: [`checklist-aceite-donos.md`](../checklist-aceite-donos.md) ·
> inventário de issues: [`github-mapping.md`](../wyd-ops/docs/github-mapping.md) · lacunas:
> [`lacunas.md`](lacunas.md). As 12 fatias `WYDPOR` foram entregues (`V`, 2026-12-04): F0 `#160` e
> F1–F11 `#161`–`#171` fechadas antes ou pelo PR #336.
>
> Revisão de 2026-12-18 (`V`): 129 arquivos em `src/`, 22 em `tests/`, 25 testes unitários verdes em 3
> arquivos; os clientes HTTP de saída do portal usam `src/adaptadores/saida/http/cliente.ts` com
> prazos de conexão/recebimento/total e teto de corpo configuráveis (`WYD_HTTP_*`), erro tipificado e
> leitura em streaming (`lacunas.md` §Revisão de 2026-12-18 — clientes HTTP de saída).

---

## 1. O que este sistema é

O `wyd-portal` é a aplicação **Next.js** que serve duas superfícies com o mesmo login:

1. **Portal público** — home, notícias, rankings, WYDpedia (itens, skills, mobs, guias), atlas de
   mapas, armaria do personagem (perfil público, somente leitura) e mercado global com leilão em
   crédito do portal, com dados de conteúdo do schema `content` e estado agregado do jogo;
2. **Área administrativa** — NOC, jogadores e contas, economia, conteúdo/CMS, launcher, logs e
   segurança; é onde o staff **opera e configura** o servidor, com trilha de auditoria.

Ele não é o servidor de jogo e não implementa regra de combate, drop ou progressão: lê e escreve
estado pelos contratos do `wyd-db` e, quando a operação exigir ação no processo do jogo, pelo
`wyd-admin`.

## 2. Fronteira (resumo; dono é `docs/arquitetura/fronteira.md`)

| Pergunta | Resposta curta |
|---|---|
| O que faz | portal público + área administrativa, autenticação de pessoa, BFF e leitura/escrita de estado |
| O que não faz | tick, combate, drop, progressão, protocolo de fio, patch do cliente, operação de banco |
| Quem consome | jogador (navegador), staff (navegador), launcher (notícias e manifesto, quando houver contrato) |
| O que consome | `wyd-db` (SQL pelo adapter), `wyd-admin` (HTTP/JSON interno: contrato C4 e custódia de item propostos em 2026-11-22), `content` (catálogo) |
| Estado dele | sessão de portal (`portal.person_session`), token de cerimônia (`portal.person_token`), cache de página |
| O que quebra se cair | login e área administrativa param; o jogo **não** para, porque sessão de jogo mora em `game.session` |

## 3. Escopo da `0.1.0`

| Dentro | Fora |
|---|---|
| login, cadastro, recuperação de senha e sessão de portal (`0003`/`0004`) | autenticação do cliente 7662 (é `wyd-net`/`wyd-server`) |
| home, notícias, rankings, WYDpedia e atlas | renderização de mapa 3D e cliente do jogo |
| NOC, jogadores, contas, economia, CMS, launcher, logs e configuração | regra de jogo (tick, dano, drop) — `wyd-core`/`wyd-sim` |
| leitura de estado do jogo e escrita administrativa com auditoria | migrations e DDL — `wyd-db` |
| BFF do portal (rotas de servidor) | API interna de staff — `wyd-admin` |
| armaria pública read-only e mercado global com leilão (F7–F11, decididos em 2026-11-22) | edição de personagem e inventário pelo jogador: armaria é só leitura |

**Decidido em 2026-11-20 (`M21`):** o administrador configura o servidor pelo portal, incluindo
taxas, eventos, canais e manutenção, com trilha de auditoria. Isso não é monitoramento só: é escrita.

## 4. Números deste planejamento

Medido em 2026-12-04, neste diretório:

| Medida | Valor | Fonte |
|---|---:|---|
| Páginas de planejamento escritas | 26 | `find planejamento-0.1.0/wyd-portal -name '*.md'` (2026-12-11) |
| Páginas em `docs/` (planejamento + publicadas) | 31 | 22 em `planejamento-0.1.0/wyd-portal/docs` + 9 em `wyd-docs/docs/sistemas/wyd-portal` (2026-12-11) |
| Páginas publicadas do sistema | 9 | `find wyd-docs/docs/sistemas/wyd-portal -name '*.md'` (2026-12-11) |
| Requisitos funcionais | 33 | `docs/specs/requisitos.md` (18 de 2026-11-20 + 15 de armaria e mercado) |
| Requisitos não funcionais | 10 | `docs/specs/requisitos.md` §5 (7 de 2026-11-20 + 3 de armaria e mercado) |
| Lacunas abertas | 0 | `lacunas.md` §1 (10 fechadas, `LAC-POR-01` a `LAC-POR-10`; `LAC-POR-10` fechada em 2026-12-06) |
| Rotas mapeadas | 50 | `docs/arquitetura/rotas-e-permissoes.md` §2–§3 (43 até 2026-11-22 + 7 de armaria/mercado) |
| Rotas implementadas | 19 páginas + 23 rotas de API | `find wyd-portal/src/app -name 'page.tsx'` e `-name 'route.ts'` (2026-12-31: inclui `/api/health`) |
| Tabelas do `wyd-db` citadas | 52 (51 com DDL) + views; as 11 do mercado têm DDL no lote `0034`; as quatro views de armaria têm DDL no `0029` desde o PR #336, as duas da home/ranking no `0037` (2026-12-08) e as dez leituras de `game` do portal no `0038` (2026-12-10) | `docs/arquitetura/consumo-do-banco.md` §7 e §7.1 |
| Issues | **0 abertas, 12 entregues** | `gh issue list --label area/wyd-portal --state all` (2026-12-04); F0 #160 e F1–F11 #161–#171 fechadas |

Número sem fonte e data não entra: os valores acima saem dos arquivos citados, não de memória.

## 5. Estrutura do planejamento

```text
planejamento-0.1.0/wyd-portal/
├── wyd-portal-0.1.0.md          # este dashboard
├── lacunas.md                   # registro único de lacuna e dono
├── armaria-e-mercado.md         # armaria e mercado: D1–D10 decididas, fatias F7–F11 (2026-11-22)
├── wyd-portal-prompt.md         # orientação de produto recebida (H)
└── docs/
    ├── index.md                 # porta de entrada
    ├── arquitetura/
    │   ├── fronteira.md         # contrato com wyd-db e wyd-admin
    │   ├── rotas-e-permissoes.md# telas por rota e nível de acesso
    │   ├── consumo-do-banco.md  # o que cada tela lê e escreve
    │   ├── monitoramento.md     # fontes, paridade com a referência e degradação
    │   └── componentes.md      # unidades de código do BFF (proposto, 2026-11-25)
    ├── proposta-gateway-central.md # gateway único: opções e fatias (proposto, 2026-12-11)
    ├── specs/
    │   ├── requisitos.md        # RF-POR e RNF-POR com critério de aceitação
    │   └── analise-do-prompt.md # o prompt lido contra o que está decidido
    ├── planos/
    │   ├── plano-de-testes.md   # pirâmide, alvos, dado, isolamento (proposto, 2026-11-25)
    │   └── reorganizacao-em-camadas.md  # domínio, aplicação, adaptadores e infra (proposto, 2026-12-11)
├── src/                      # árvore planejada e vazia (2026-11-25); código real mora em wyd-portal/
└── tests/                    # árvore planejada e vazia (2026-11-25)
```

`src/` e `tests/` foram criados em 2026-11-25 para fechar o checklist D-04 = A (item 3). O conteúdo
das unidades vive em `docs/arquitetura/componentes.md` e o plano de teste em `docs/planos/plano-de-testes.md`.
O código real do portal mora em `wyd-portal/` na raiz do repositório (`AGENTS.md` §8.2); as pastas
aqui são planejamento, não implementação.

## 6. O que falta para o planejamento sair de rascunho

| Pendência | Dono | Efeito |
|---|---|---|
| ~~Aprovar o plano diretor e as páginas~~ — **aprovado em 2026-11-20** | dono do produto | páginas em `aceito` |
| ~~`LAC-POR-01`~~ — **decidida:** escrita e ação no jogo só pelo `wyd-admin` | arquitetura | BFF não tem `USAGE` em `game`; contrato HTTP ainda sem forma |
| ~~`LAC-POR-02`/`03`~~ — **decididas:** `news`, `banner`, `guide` e `launcher_release` em `portal` | arquitetura + produto | lotes `0030`/`0031` aprovados no `wyd-db` em 2026-11-20, mais o `0032` (só `GRANT`, 2026-11-21); série 38 arquivos / 109 tabelas (o `0035` de 2026-12-02, o `0036` de 2026-12-06 e os `0037`/`0038` de views não criam tabela) |
| ~~`LAC-POR-04`~~ — **decidida:** ranking direto de `game` com `LIMIT` e cache BFF de 60 s | arquitetura | sem tabela/view materializada nova |
| ~~`LAC-POR-05`~~ — **decidida:** TOTP em `portal.person_authenticator`, só staff | produto + segurança | `RF-POR-013`; DDL no lote `0031` do `wyd-db` |
| ~~`LAC-POR-06`~~ — **decidida:** telemetria vem do `/metrics` Prometheus do `wyd-server`, coletado pelo `wyd-ops`; o portal consulta a API | `wyd-ops` + arquitetura | NOC mostra CPU/RAM/latência com instante da amostra; sem tabela nova no `wyd-db` |
| ~~Planejar o `wyd-admin`~~ — **planejado** (`wyd-admin/docs/arquitetura/contrato-c4.md`) | arquitetura | forma do contrato C4 (rotas, payload, códigos) |
| ~~Árvore de `src/` e `tests/` e plano de teste~~ — **fechados em 2026-11-25** | equipe do portal | `docs/arquitetura/componentes.md` e `docs/planos/plano-de-testes.md` |
| Contrato de observabilidade do `wyd-ops` | `wyd-ops` | valor de URL/credencial, intervalo de coleta, retenção definitiva e dashboards; fontes e nomes estão em `docs/arquitetura/monitoramento.md` |
| ~~Decidir armaria e mercado~~ — **decididas:** D1–D10 em 2026-11-22 | produto + arquitetura | `armaria-e-mercado.md`, `requisitos.md` §4, `docs/planos/reorganizacao-em-camadas.md`; schema no lote `0034` (`LAC-ADM-07` fechada) |
| ~~Executor da transferência de item~~ — **fechada em 2026-11-22** | arquitetura + `wyd-admin` | contrato nas quatro rotas do C4 (`contrato-c4.md` §4.9–§4.13) e fatia `ADM-10`; lote `0034` aprovado (`LAC-ADM-07` fechada); F8 espera aplicar a série |
| ~~Origem de dano, alcance e durabilidade~~ — **fechada em 2026-11-22** | `wyd-server` + `wyd-db` | `LAC-POR-08`: ficha publica só o provado; durabilidade não existe; captura de dano/alcance em `P-POR-08` |
| ~~Dono do fechamento de leilão~~ — **fechada em 2026-11-23** | arquitetura + `wyd-ops` | `LAC-POR-09`: BFF fecha com `SKIP LOCKED` e `Idempotency-Key`; `wyd-ops` agenda e alerta; falha deixa o anúncio reentrante |
| Gateway único e retirada do SQL do portal — **proposto em 2026-12-11** | dono + arquitetura | `docs/proposta-gateway-central.md`: opções A/B/C, recomendação B em fatias G1–G5; nada implementado |

## 7. Verificação

```bash
# cabeçalho em toda página de docs/
grep -rL '^> Pergunta:' wyd-docs/docs/sistemas/wyd-portal --include='*.md'
# nenhum código dentro do planejamento
find planejamento-0.1.0/wyd-portal -type f \( -name '*.ts' -o -name '*.tsx' -o -name '*.sql' \)
# site
make doc-build        # Zensical --strict: monta o site e valida links e âncoras
```

O `wyd-portal` **já está** na montagem do site (`make doc-build`): a verificação publicou
  `sistemas/wyd-portal/` e passou em 2026-12-04 com o total e o censo medidos, declarados pelo dono em
  `planejamento-0.1.0/GAP_INVENTORY.md`. As páginas de `docs/` são publicadas; o
  dashboard e `lacunas.md` ficam na raiz do sistema e são citados por nome, não por link.

## 8. Estado da implementação (2026-12-04, `V`)

As 12 fatias F0–F11 estão entregues no PR #336. O CI roda `portal` com `npm ci`, typecheck,
build, criação de papéis, série de migrations e E2E contra PostgreSQL 17. O E2E cobre o domínio de
conta/conteúdo/armaria/mercado com servidor HTTP falso do `wyd-admin` e TOTP real; a custódia real do
binário administrativo, a carga de 10 mil anúncios e a paridade das seis telas de monitoramento não
foram exercitadas. As rotas realizadas e as divergências estão em
`wyd-docs/docs/sistemas/wyd-portal/arquitetura/rotas-e-permissoes.md` §7.
