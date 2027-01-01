# Plano do `wyd-portal`: camadas e acesso pelo Compose

> Pergunta: "como o `wyd-portal` fica organizado em domínio, aplicação, adaptadores e infraestrutura, com que nomes, e em que ordem isso é refeito sem quebrar as 19 páginas, 23 rotas de API e o contrato de fronteira, e como ele fica acessível pelo Compose no navegador?"
> Público: desenvolvimento, arquitetura e QA do `wyd-portal`
> Dono: equipe do `wyd-portal`
> Base: [plano diretor](../../wyd-portal-0.1.0.md); [plano de testes](plano-de-testes.md); [componentes](../../../../wyd-docs/docs/sistemas/wyd-portal/arquitetura/componentes.md); [fronteira](../../../../wyd-docs/docs/sistemas/wyd-portal/arquitetura/fronteira.md); [proposta de gateway central](../proposta-gateway-central.md); [reorganização do wyd-admin](../../../wyd-admin/docs/planos/reorganizacao-em-camadas.md); [reorganização do wyd-db](../../../wyd-db/docs/planos/proposta-reorganizacao-em-camadas.md)
> Revisado em: 2026-12-18

**Estado:** aceito (2026-12-14). O aceite anterior, de 2026-12-12, liberou `P0`–`P6`; o aceite de
2026-12-14 liberou a `P7`, que foi executada no mesmo dia. §8.1 registra a prova. Em 2026-12-17 (`V`)
não há fase pendente neste plano; `G-18` (cash shop/provedor externo) e `P-POR-08` (captura A1 de
dano/alcance) não são fases deste plano e seguem bloqueados externamente (`lacunas.md` `LAC-POR-10`;
`g-18-ranking-e-cash-shop.md`). Em 2026-12-18 (`V`) a revisão de endurecimento fechou os acessos HTTP
de saída em `src/adaptadores/saida/http/cliente.ts` (gateway, sessões, admin e métricas): prazos de
conexão 500 ms, recebimento 500 ms e total 2 s, corpo 1 MiB e cabeçalho 16 KiB configuráveis
(`ConfiguracaoHttp`/`WYD_HTTP_*`), leitura em streaming e `ErroHttp` tipificado; `GatewayLeitura`
aceita `Partial<ConfiguracaoHttp>` explícito; a revisão de olhos frescos passou o handshake TLS para o
prazo de conexão, iniciou o prazo de recebimento após o `finish` do envio sem reiniciá-lo depois da
resposta, descartou valores fracionários abaixo de 1, removeu o tipo sem uso `escrita`, destruiu o
socket no fim normal (inclusive com `keep-alive`) e em prazo, validou que `error.code` de sessões
ausente, não-string ou vazio vira `gateway_indisponivel` (com teste) e codificou o id da armaria;
`tests/unidade/gateway-http.test.ts` tem 13 testes com servidores locais e `gateway-sessoes.test.ts`
passou a 7, totalizando 25 testes unitários em 3 arquivos; `typecheck`, `lint:ci`, `format:check` e
`test:unit` verdes. Em 2026-12-18 o cliente TCP de controle de
`wyd-client/tools/src/main.rs` (`responder`) também foi endurecido (`src/controle.rs`, com prazos de
conexão, escrita, leitura e total, teto de resposta e `ErroControle` tipificado; 51 testes verdes no
CLI); não há próximo candidato registrado da revisão completa.

O histórico de 2026-12-12 avançou: os três módulos mortos (`src/cache`, `src/monitoramento`,
`src/observabilidade`, apenas `.gitkeep`) foram removidos; caminho plano aplicado em `leitura.ts`
(prefixo `/leitura` removido) e em `bff/dominio/conteudo.ts` + `bff/dominio/armaria.ts`
(caminhos em inglês alinhados ao admin: `/home`→`/stats`, `/noticias`→`/news`, `/guias`→`/guides`,
`/itens`→`/items`, `/atlas`→`/maps`, `/busca`→`/search`, `/personagens`→`/characters`).
`npm run typecheck` verde. Demais linhas de `wyd-portal/` inalteradas por esta página. O aceite
anterior liberou `P0`–`P6`; o aceite de 2026-12-14 liberou a `P7`, descrita e provada em §8.1.

**Níveis de afirmação nesta página**

| Nível | Cobre, nesta página | Fonte |
|---|---|---|
| `P` | árvore-alvo, nomes, fases, critérios de saída | esta página |
| `H` | risco e efeito colateral ainda não medido | §9, com o ID da lacuna quando existir |
| `V` | o que existe hoje em `wyd-portal/` | comando, caminho e data, colados na afirmação |
| sem marca | contrato de fronteira, `AGENTS.md` e regra do PostgreSQL | documentos citados em `Base:` |

---

## 1. As decisões que esta página aplica

| ID | Pergunta | Resposta do dono (2026-12-11) | Efeito aqui |
|---|---|---|---|
| `G1` | concentrar toda a comunicação em um gateway? | **B**: `wyd-admin` vira o gateway, em fases G1–G5, com sessão no gateway | §6; o portal deixa de ter `DATABASE_URL` e SQL direto |
| `G2` | nomenclatura: português ou inglês? | **português**: identificadores em português; camadas `dominio`, `aplicacao`, `adaptadores`, `infra`, `bootstrap`; nenhum alias em inglês | §3 e §4; os nomes de fio (rotas HTTP, envelope) não mudam |
| `G3` | qual forma de rota? | **RESTful**: recurso no plural, caminho plano, sem prefixo de finalidade | §2.6; quem muda é o portal, não o admin |
| `G4` | quais alvos de teste? | **manter** `unidade`, `integracao`, `contrato`, `e2e` e `acessibilidade` | §7; os nomes de comando do `package.json` não mudam |

`G1` muda a fronteira entre dois sistemas. Pela regra `AGENTS.md` §5.3 e §5.10, isso exige ADR
aceito antes da execução. A página `proposta-gateway-central.md` registra a decisão e lista as
fatias G1–G5; esta página descreve como o portal fica organizado para recebê-las.

O que **não** está em discussão nesta página: o envelope `ok`/`data`/`error`, os códigos de erro do
portal, as variáveis de ambiente, o papel `wyd_portal` e a semântica de cada rota. Reorganizar não
muda contrato: muda onde o código mora e como se chama.

---

## 2. O que existe hoje (`V`, 2026-12-11)

Comandos na raiz do repositório. A árvore de `src/` cresceu por fatia, não por camada: cada
assunto chegou com validação, SQL e handler no mesmo arquivo, e o resultado é o que a tabela abaixo
mede.

| Fato medido | Comando |
|---|---|
| `src/` tem 111 arquivos | `find wyd-portal/src -type f \| wc -l` |
| 113 chamadas `.query` em 16 arquivos | `grep -rn '\.query' wyd-portal/src --include='*.ts' \| wc -l` |
| 12 arquivos importam `@/banco/db` | `grep -rl 'from "@/banco/db"' wyd-portal/src` |
| 50 comandos de escrita em `portal`/`ops` | `grep -rn 'INSERT INTO portal\.\|UPDATE portal\.\|INSERT INTO ops\.' wyd-portal/src` |
| 19 páginas Next.js e 23 rotas de API | `find wyd-portal/src/app -name 'page.tsx'` e `-name 'route.ts'` |
| `src/banco/db.ts` é o único adapter de banco | `ls wyd-portal/src/banco` |
| `src/cache/`, `src/monitoramento/` e `src/observabilidade/` têm só `.gitkeep` | `find wyd-portal/src/{cache,monitoramento,observabilidade} -type f` |
| `bff/dominio/` tem 9 entradas (8 arquivos + `mercado/`) | `ls wyd-portal/bff/dominio` |
| `bff/dominio/mercado/` tem 7 arquivos | `ls wyd-portal/bff/dominio/mercado` |
| `src/admin/` tem 2 arquivos (`client.ts`, `leitura.ts`) | `ls wyd-portal/src/admin` |

### 2.1 Cada assunto em quatro lugares diferentes

`bff/dominio/{conta,conteudo,armaria,cms,admin}.ts` guardam, no mesmo módulo, o DTO de
resposta, a validação e o SQL do assunto. `bff/dominio/mercado/*.ts` repete o padrão para
anúncio, lance, carteira, disputa e leilão. Quem lê uma rota precisa abrir três módulos e
adivinhar qual é a regra e qual é o transporte.

### 2.2 O banco tem adapter único sem porta

`src/banco/db.ts` acumula pool, consultas nomeadas e acesso direto a `portal`, `content` e `ops`.
Não existe porta: quem chama é o domínio, que conhece `pg` e SQL. Quando o gateway central entrar
(G5), esse adapter deixa de existir; até lá, é o único ponto de SQL.

### 2.3 O HTTP tem handlers que reparseiam o que o roteador validou

`src/app/api/*/route.ts` (22 arquivos) chamam `bff/dominio/*` direto, sem camada de despacho
tipada. O catálogo de rotas vive em `src/app/api/`, mas o identificador do caminho é reparseado
em cada handler.

### 2.4 Nomes em dois idiomas

**Resolvido em `P5` (2026-12-13).** O antigo `bff/dominio/erros.ts` exportava `assert` em inglês e
`src/auth/validation.ts` misturava nomes em inglês. Hoje `src/dominio/erro.ts` exporta `afirmar` e
`src/auth/validation.ts` usa `esquemaCadastro`, `esquemaLogin`, `esquemaVerificacao`, `esquemaRecuperacao`,
`esquemaRedefinicao` e `errosDeCampo`. O alias não é compatibilidade: é dívida — duas bocas para o
mesmo fato.

### 2.5 Dois módulos mortos

`src/cache/.gitkeep`, `src/monitoramento/.gitkeep` e `src/observabilidade/.gitkeep` não têm
implementação (`V`, 2026-12-11: os três diretórios estão vazios). São rascunho de um desenho que a
implementação por fatia substituiu. `externalMetrics` vive em `bff/dominio/admin.ts`, não em
`src/monitoramento/`.

### 2.6 A leitura está quebrada entre portal e admin (G3)

O `wyd-admin` serve `/stats`, `/news`, `/guides`, `/ranking`, `/launcher`, `/items/{item_index}`,
`/maps`, `/search` e `/characters/{id}/armory` (`V`: `crates/wyd-admin/src/http/conteudo.rs`). O
portal chama `${base}/leitura${path}` (`V`: `wyd-portal/src/admin/leitura.ts`, linha 33), ou seja,
`GET /leitura/news`, que o admin não reconhece (`V`, 2026-12-13: o arquivo citado não existe mais).
O portal chama o caminho plano em `src/adaptadores/saida/gateway/leitura.ts`, e o E2E fala com o
`wyd-admin` real: `tests/comum/setup.mjs` só grava as chamadas na frente do gateway, sem SQL copiado.

---

## 3. Regras de organização (`P`)

Uma regra por linha, com a trava que a torna verificável.

| Regra | Forma |
|---|---|
| uma responsabilidade por arquivo | módulo com mais de um motivo para mudar é dividido antes do merge |
| uma responsabilidade por tipo | DTO não valida, validador não escreve, handler não decide regra |
| uma responsabilidade por função | função faz uma coisa e cabe na tela; extração preferida a comentário |
| teto de 300 linhas | módulo acima de 300 linhas reprova na revisão; o alvo é 150 |
| dependência aponta para dentro | `dominio` não importa `aplicacao`, `adaptadores`, `infra` nem `banco`; `aplicacao` não importa `adaptadores` |
| uma camada, um vocabulário | `dominio`: regra e tipo; `aplicacao`: caso de uso e porta; `adaptadores`: HTTP e cliente; `infra`: log, cache e relógio; `bootstrap`: ambiente e composição |
| nome em português | `RepositorioConta`, `UnidadeDeTrabalho`, `CriarConta`, `RespostaErro`; sem sufixo `Manager`, `Helper`, `Service`, `Impl` |
| sem alias | nome antigo sai no mesmo commit do novo; nada de `export... as` para "não quebrar" quem não existe |
| fio congelado | campo JSON, código de erro do portal, caminho HTTP e variável de ambiente são contrato do front-end e do cliente: não acompanham a renomeação interna |
| erro na borda | cada camada traduz o erro da camada de baixo; `ErroDominio` não carrega `pg.Error`, e o handler não monta mensagem de banco |
| sem SQL no domínio | `dominio` não importa `@/banco/db` nem conhece `pg`; SQL vive em `adaptadores/saida/` (ou no gateway, após G5) |
| sem segredo em log | varredura de log sem `password_hash`, `pin_hash`, `token_hash`, URL interna de métrica ou segredo |

---

## 4. Árvore-alvo (`P`)

```text
wyd-portal/src/
├── app/                        rotas Next.js (páginas e API) — não mudam de caminho
│   ├── api/                    endpoints REST; cada route.ts só despacha
│   └──...                     páginas e layouts
├── bootstrap/                  ambiente e composição; único lugar que lê variável
│   ├── configuracao.ts         DSN, URL do admin, URL do wyd-ops, prazos
│   ├── composicao.ts           liga porta → adaptador; monta o grafo
│   └── processo.ts             inicialização, /health, desligamento
├── dominio/                    regra pura; sem IO, sem async, sem pg
│   ├── erro.ts                 ErroDominio + código do portal
│   ├── papel.ts                Papel e hierarquia Admin > Moderator > Member
│   ├── conta/
│   │   ├── cadastro.ts         login, e-mail, teto de conta
│   │   └── identificador.ts    id de conta e de personagem
│   ├── moderacao/
│   │   ├── acao.ts             bloquear/desbloquear e motivo
│   │   └── estado.ts           estado da conta moderada
│   ├── carteira/
│   │   ├── ajuste.ts           crédito/débito e expected_*
│   │   └── moeda.ts            faixa e unidade
│   ├── canal/
│   │   └── configuracao.ts     grupo, canal, capacidade, manutenção
│   ├── economia/
│   │   ├── imposto.ts          alíquota e faixa
│   │   └── preco.ts            preço de item por NPC
│   ├── controle/
│   │   ├── expulsao.ts         kick: sessão e motivo
│   │   └── transmissao.ts      broadcast: canal e texto
│   ├── mercado/
│   │   ├── custodia.ts         item, espaço e taxa
│   │   ├── entrega.ts          entregar, devolver e cancelar
│   │   ├── anuncio.ts          anúncio, lance e fechamento
│   │   └── disputa.ts          disputa e resolução
│   ├── idempotencia/
│   │   ├── chave.ts            formato da chave
│   │   └── resumo.ts           hash canônico do corpo
│   ├── conteudo/
│   │   ├── recurso.ts          recurso reconhecido e rota-modelo
│   │   ├── consulta.ts         limit, q e category
│   │   └── busca.ts            termo e padrão LIKE
│   ├── armaria/
│   │   ├── ficha.ts            dano, alcance, stat_source
│   │   └── filtro.ts           filtro de categoria
│   └── pessoa/
│       ├── sessao.ts           sessão revogável e token de cerimônia
│       └── totp.ts             segundo fator para staff
├── aplicacao/                  caso de uso; orquestra porta, sem saber de HTTP
│   ├── porta/
│   │   ├── banco.ts            única porta do portal: fala com o adapter (ou gateway, após G5)
│   │   ├── admin.ts            porta do wyd-admin (kick, broadcast, custódia)
│   │   ├── metricas.ts         porta do wyd-ops (Prometheus, Loki)
│   │   └── relogio.ts          instante de referência para _at e prazo
│   ├── caso_de_uso/
│   │   ├── autenticar.ts
│   │   ├── cadastrar_conta.ts
│   │   ├── recuperar_senha.ts
│   │   ├── moderar_conta.ts
│   │   ├── ajustar_carteira.ts
│   │   ├── configurar_canal.ts
│   │   ├── definir_imposto.ts
│   │   ├── definir_preco.ts
│   │   ├── expulsar_sessao.ts
│   │   ├── transmitir.ts
│   │   ├── custodiar_item.ts
│   │   ├── entregar_custodia.ts
│   │   ├── devolver_custodia.ts
│   │   ├── cancelar_custodia.ts
│   │   ├── consultar_acao.ts
│   │   ├── ler_conteudo.ts
│   │   ├── publicar_noticia.ts
│   │   ├── anunciar_item.ts
│   │   ├── dar_lance.ts
│   │   ├── fechar_leilao.ts
│   │   └── decidir_disputa.ts
│   └── servico/
│       └── idempotencia.ts     replay, conflito e conclusão da chave
├── adaptadores/
│   ├── entrada/
│   │   └── http/
│   │       ├── servidor.ts     aceita requisição e delega (Next.js route handler)
│   │       ├── requisicao.ts   método, caminho, cabeçalho e corpo
│   │       ├── resposta.ts     status, cabeçalho e envelope
│   │       ├── autenticacao.ts token de sessão e papel
│   │       ├── rotas.ts        catálogo e variante tipada
│   │       ├── despacho.ts     variante → caso de uso
│   │       ├── erro.ts         ErroDominio → status e código
│   │       ├── saude.ts        /health e /ready
│   │       ├── conta.ts
│   │       ├── auth.ts
│   │       ├── mercado.ts
│   │       ├── conteudo.ts
│   │       ├── admin.ts
│   │       └── monitoramento.ts
│   └── saida/
│       ├── banco/
│       │   └── adapter.ts      pool pg e consultas nomeadas (sai após G5)
│       ├── admin/
│       │   └── cliente.ts      cliente HTTP do wyd-admin (contrato C4)
│       ├── metricas/
│       │   └── cliente.ts      cliente HTTP do Prometheus/Loki
│       └── gateway/
│           └── cliente.ts       cliente HTTP do gateway (após G5)
├── infra/
│   ├── log.ts                  evento estruturado sem PII
│   ├── cache.ts                cache de página e de consulta (ISR, TTL 60 s)
│   ├── relogio.ts              relógio do sistema para a porta de tempo
│   └── monitoramento.ts        agregação de fontes externas para o NOC
└── auth/                       mantido como está (auth.ts, password.ts, session.ts, staff.ts, totp.ts, validation.ts)
```

A árvore **não** tem `bff/dominio/` misturando SQL com regra. O SQL, o pool e a transação
saem para `adaptadores/saida/banco/` (e, após G5, para o gateway). O que resta no portal é regra,
orquestração, transporte e log.

---

## 5. Mapa de migração (`P`)

Uma linha por módulo de hoje. "Origem" é o que existe (`V`); "destino" é arquivo da árvore de §4.

| Origem (hoje) | Destino | O que muda |
|---|---|---|
| `bff/dominio/conta.ts` | `dominio/conta/*` + `aplicacao/caso_de_uso/cadastrar_conta.ts` | regra pura separada do SQL |
| `bff/dominio/conteudo.ts` | `dominio/conteudo/*` + `aplicacao/caso_de_uso/ler_conteudo.ts` | DTO de resposta fica no adaptador HTTP |
| `bff/dominio/armaria.ts` | `dominio/armaria/*` + casos de uso | regra pura de ficha e filtro |
| `bff/dominio/armaria-filtro.ts` | `dominio/armaria/filtro.ts` | idem |
| `bff/dominio/cms.ts` | `dominio/conteudo/*` + `aplicacao/caso_de_uso/publicar_noticia.ts` | idem |
| `bff/dominio/mercado.ts` | `dominio/mercado/*` + casos de uso de mercado | um arquivo por operação |
| `bff/dominio/mercado/*.ts` | `dominio/mercado/*` + `aplicacao/caso_de_uso/*` | SQL sai para o adapter |
| `bff/dominio/admin.ts` | `dominio/moderacao/*` + `aplicacao/caso_de_uso/*` + `adaptadores/saida/metricas/*` | `externalMetrics` vira cliente de métricas |
| `bff/dominio/erros.ts` | `dominio/erro.ts` + `adaptadores/entrada/http/erro.ts` | alias em inglês removido |
| `bff/api.ts`, `http.ts`, `env.ts` | `adaptadores/entrada/http/*` + `bootstrap/configuracao.ts` | transporte e ambiente separados |
| `src/banco/db.ts` | `adaptadores/saida/banco/adapter.ts` (até G5) | pool e consultas nomeadas |
| cliente HTTP de admin | `adaptadores/saida/admin/cliente.ts` | cliente HTTP do wyd-admin |
| `src/admin/leitura.ts` | `adaptadores/saida/admin/cliente.ts` | leitura alinhada ao caminho plano (G3) |
| `src/auth/*` | `auth/` + `dominio/pessoa/*` | regra pura de sessão e TOTP |
| `src/app/api/*/route.ts` | `adaptadores/entrada/http/*.ts` | handler só traduz HTTP ↔ caso de uso |
| `src/cache/.gitkeep` | `infra/cache.ts` | implementação real do cache |
| `src/monitoramento/.gitkeep` | `infra/monitoramento.ts` | agregação de fontes externas |
| `src/observabilidade/.gitkeep` | `infra/log.ts` | log estruturado sem PII |

---

## 6. Fronteira com o `wyd-admin` e com o `wyd-db` (`G1`, `P`)

O portal deixa de escrever SQL em `game` e, após G5, deixa de escrever SQL em `portal` e `ops`
também. O que ele passa a receber:

| Peça | Dono | O que o portal faz com ela |
|---|---|---|
| `Pool`, `Dsn` e política de conexão | `wyd-db` (até G5) / gateway (após G5) | recebe o pool pronto no `bootstrap`; não lê `DATABASE_URL` duas vezes |
| `UnidadeDeTrabalho` (`BEGIN`/`COMMIT`/`ROLLBACK`, timeout de 2 s) | `wyd-db` (até G5) / gateway (após G5) | abre **uma** unidade por requisição, dentro de `aplicacao` |
| porta e adapter por agregado | `wyd-db` | o caso de uso chama a porta; não vê `pg` |
| contrato C4 (kick, broadcast, custódia, ajuste de carteira) | `wyd-admin` | o caso de uso chama a porta `admin`; não vê HTTP |
| métricas e logs externos | `wyd-ops` | o caso de uso chama a porta `metricas`; fonte fora vira "não medido" |
| leitura e escrita de `portal`/`ops`/`content` | gateway (após G5) | o portal chama o gateway; não tem `USAGE` em `game` |

Duas consequências que o plano assume:

1. **`pg` sai da dependência de produção do portal após G5.** O portal passa a depender do gateway
   por HTTP. `pg` fica como dependência de desenvolvimento, para as fixtures de `tests/`.
2. **A feature de banco deixa de gatear código de produção.** Ela continua marcando "alvo que
   exige PostgreSQL", agora em `tests/integracao/` e `tests/e2e/`.

A ordem de execução é obrigatória: a porta e o adapter nascem no `wyd-db` **antes** de o portal
apagar a consulta correspondente. O contrário deixa o crate sem leitura e o contrato sem prova.

### 6.1 O que o gateway central muda

A decisão B (proposta-gateway-central.md §7) concentra toda a comunicação no `wyd-admin`. As
fatias G1–G5 descrevem a ordem:

| Fatia | Entrega | Prova |
|---|---|---|
| G1 | contrato de leitura para `content` e views de `portal` | teste de contrato do gateway; portal público sem `db()` |
| G2 | contrato de leitura e escrita de `portal` (conta, CMS, configuração) | E2E de conta e CMS pela URL do gateway |
| G3 | sessão e autenticação | `getSession()` sem query local; teste de sessão revogada |
| G4 | mercado: anúncio, lance, carteira, disputa e fechamento | fechamento com `SKIP LOCKED` no gateway, idempotente |
| G5 | retirada da credencial | `grep -rn 'from "@/banco/db"' wyd-portal/src` = 0 e `DATABASE_URL` fora de `wyd-portal/` |

Cada fatia termina com o portal funcionando; nenhuma exige big bang. O `GRANT` de `wyd_portal` em
`portal`, `content` e `ops` só pode ser retirado depois da G5.

---

## 7. Testes (`G4`, `P`)

A política é a de [`plano-de-testes.md`](plano-de-testes.md) e de
`planejamento-0.1.0/wyd-ops/docs/planos/estrategia-de-testes.md` §3.1; aqui só o recorte de alvo.

```text
wyd-portal/tests/
├── unidade/                    alvo `test:unit` (Vitest)
│   ├── auth/                   validação, papel, hash, TTL
│   ├── cache/                  TTL, allowlist de LogQL
│   └── monitoramento/          fonte fora → "não medido"
├── integracao/                 alvo `test:integration` (Vitest, serial)
│   ├── conta.ts
│   ├── conteudo.ts
│   ├── armaria.ts
│   ├── mercado.ts
│   ├── admin.ts
│   └── fronteira.ts            papel sem USAGE em game falha com 42501
├── contrato/                   alvo `test:contrato:abuso`
│   ├── abuso-auth-portal.mjs   contrato de abuso (auth/portal)
│   └── rotas.mjs              envelope e status de cada rota
├── e2e/                        alvos `test:e2e` (Node) e `test:ui` (Playwright, `ui.spec.ts`)
│   ├── planejamento.mjs       F1–F11, PostgreSQL real
│   ├── fronteira-papel.mjs    fronteira de papel, portal e wyd-admin reais
│   └── run.mjs                agregador
└── acessibilidade/             contraste ≥ 4,5:1 e foco visível
```

Regras do desenho:

| Regra | Resultado |
|---|---|
| teste de regra mora no módulo que a contém (`#[cfg(test)]` → `*.test.ts`) | `npm run test:unit` prova validação, hash e papel sem banco |
| dublê de porta mora em `tests/integracao/` | `src/` não tem mais código só de teste |
| factory em `tests/comum/` (ou `tests/suporte/`, pendência de dono) | nenhum id mágico, nenhum `sleep`, nenhum estado global |
| `planejamento.mjs` dividido por assunto | cada arquivo abaixo de 300 linhas e com um motivo para mudar |
| prova de fronteira | teste de `tests/integracao/fronteira.ts` fixa que `wyd_portal` sem `USAGE` em `game` falha com `42501` |

O que a renomeação obriga a mexer, e nada além disso:

| Alvo | Mudança |
|---|---|
| `bff/dominio/*` | extrai `dominio/*` puro; SQL sai para `adaptadores/saida/banco/` |
| `src/banco/db.ts` | vira `adaptadores/saida/banco/adapter.ts` |
| cliente HTTP de admin e leitura | viram `adaptadores/saida/admin/cliente.ts` |
| `src/auth/*` | regra pura em `dominio/pessoa/*`; IO em `adaptadores/` |
| `src/app/api/*/route.ts` | despacho tipado em `adaptadores/entrada/http/*` |
| `src/cache/.gitkeep`, `src/monitoramento/.gitkeep`, `src/observabilidade/.gitkeep` | implementação real em `infra/*` |
| `tests/contrato/abuso-auth-portal.mjs` | mantido em `tests/contrato/`; contrato de rotas em `tests/contrato/rotas.mjs` |

Regras para o assunto novo: factory em `tests/comum/`, limpeza por `TRUNCATE … RESTART
IDENTITY CASCADE`, concorrência por duas chamadas concorrentes, sem `sleep`; `pg` só no alvo de
teste.

---

## 8. Fases (`P`)

| Fase | Entrega | Critério de saída |
|---|---|---|
| `P0` verdade e limpeza | apaga os três módulos mortos (cache, monitoramento, observabilidade vazios); alinha portal, dublê E2E e docs ao caminho plano; documenta a `0039` | `npm run typecheck` verde; portal com `typecheck` verde; `make doc-build` verde |
| `P1` testes primeiro | `src/contrato/*` → `tests/contrato/`; `planejamento.mjs` dividido por assunto; `tests/comum/` criado; CI atualizado | `npm run test:unit`, `npm run test:integration` e `npm run test:contrato:abuso` verdes; cobertura não cai |
| `P2` domínio | extrai `dominio/*` puro, arquivo por assunto; `bff/dominio/*` fica só como fachada temporária | teste de unidade cobre cada regra extraída; nenhum `pg` em `dominio` |
| `P3` aplicação e HTTP | portas, casos de uso, `adaptadores/entrada/http/*`, `bootstrap/*`; `bff/` deixa de existir | cada handler com um motivo para mudar; `Rota` com identificador tipado |
| `P4` fronteira gateway | move SQL por agregado para o gateway (G1–G5); portal apaga `banco/*` e perde `pg` | **feito (2026-12-13):** `pg` e `.query(` fora de `src/`; E2E contra o `wyd-admin` real |
| `P5` limpeza e documentos | remove alias, atualiza `fronteira.md`, `componentes.md`, `plano-de-testes.md`, ADR e portal | **feito (2026-12-13):** `afirmar` no lugar de `assert`; docs sem o caminho antigo `bff/dominio/`; `npm run typecheck` e `test:unit` verdes |
| `P6` guarda | teste de importação: `pg` fora de `src/`, `dominio` sem IO, módulo acima de 300 linhas listado | **feito (2026-12-13):** 5 testes em `tests/qualidade/guarda.test.ts`; reprovam citando o módulo |
| `P7` Compose e browser | reusa as imagens de `wyd-ops/`, sobe `db → db-init → admin → portal` e prova `http://127.0.0.1:${WYD_PORTAL_PORT:-3000}` | **feito (2026-12-14):** §8.1; duas subidas a partir de volume vazio, HTTP e browser verdes |

`P0` roda antes de tudo porque conserta a fronteira quebrada do portal e remove código morto; sem
ela, qualquer refatoração transporta um defeito. `P1` roda antes do desenho porque o desenho só é
seguro com a rede de testes no lugar.

### 8.1 Acesso pelo Compose e prova no navegador (`P7`, `P`)

O portal precisa abrir no navegador a partir do Compose, e não por um processo solto do host. Esta
seção é a única dona desse caminho; a árvore de camadas acima continua sendo a regra de organização.

**Decisão aplicada.** O dono aceitou em 2026-12-14 o portal acessível pelo Compose, via browser, no
ambiente local. A `P7` foi executada no mesmo dia e a prova está abaixo.

**O que existe (`V`, 2026-12-14):**

| Fato | Evidência |
|---|---|
| O Compose base declara `admin` e `portal` | `docker-compose.yml`, serviços `admin` e `portal` |
| O admin escuta `7600`; o portal escuta `3000` | `WYD_GATEWAY_BIND=0.0.0.0:7600`; `EXPOSE 3000` no Dockerfile |
| O portal depende do admin saudável; o admin depende do `db-init` concluído | `depends_on` com `service_healthy` e `service_completed_successfully` |
| O portal recebe `WYD_ADMIN_URL=http://admin:7600` e não recebe `DATABASE_URL` | `docker-compose.yml`, serviço `portal` |
| O override publica `127.0.0.1:${WYD_PORTAL_PORT:-3000}:3000` | `docker-compose.override.yml` |
| As imagens moram em `wyd-ops/` | `wyd-ops/wyd-admin.Dockerfile` e `wyd-ops/wyd-portal.Dockerfile` |
| O Dockerfile do portal usa Next.js `standalone`, roda como `wyd` e tem `HEALTHCHECK` em `/api/health` | `wyd-ops/wyd-portal.Dockerfile` |
| `/api/health` chama `/ready` do admin; o portal não abre SQL | `wyd-portal/src/app/api/health/route.ts` |

**O que foi provado (`V`, 2026-12-14):**

| Prova | Saída real |
|---|---|
| build | `docker compose build db-init admin portal` terminou com exit 0; as três imagens construíram |
| subida do zero | `docker compose down -v` removeu o volume; `up -d --build` subiu `db`, `db-init`, `admin` e `portal` |
| saúde | `db`, `admin` e `portal` `healthy`; `db-init` com exit 0 |
| HTTP | `GET /` 200 (13.393 bytes), `GET /login` 200 (11.294 bytes), `GET /api/health` 200 com `{"ok":true,"service":"wyd-portal"}` |
| browser | home e login renderizaram em `http://127.0.0.1:3000`; login de staff abriu `/admin` com o título “Painel administrativo” |
| E2E Playwright | `playwright.smoke.config.ts` contra o Compose: **1 passed** (5,9 s na primeira subida; 7,3 s na repetição) |
| segredo no HTML | 0 ocorrências de `DATABASE_URL`, `WYD_ADMIN_SERVICE_TOKEN`, `SESSION_SECRET`, `PROMETHEUS_URL`, `LOKI_URL`, `GRAFANA_URL` ou `postgres://` |
| repetição | segundo `down -v` + `up -d --build`: os mesmos estados saudáveis, HTTP 200 e smoke **1 passed**, sem volume antigo |

**Alvo de execução (`P`):**

```text
docker compose down -v
docker compose up -d --build
  db          Postgres 17 saudável
  db-init     provisiona papéis, aplica migrations e seeds; termina com 0
  admin       gateway em 7600, saudável
  portal      Next.js em 3000, saudável

navegador
  http://127.0.0.1:3000/            home
  http://127.0.0.1:3000/login       login
  http://127.0.0.1:3000/api/health  200 com {"ok":true,...}
```

A ordem `db → db-init → admin → portal` é obrigatória. O Compose já a expressa; a execução não pode
trocar `service_completed_successfully` por `service_started`.

**Regras do serviço:**

| Regra | Forma |
|---|---|
| uma porta pública, só loopback | `127.0.0.1:${WYD_PORTAL_PORT:-3000}:3000`; nada de `0.0.0.0` no host |
| portal sem banco | sem `DATABASE_URL`; o único destino é `WYD_ADMIN_URL` |
| admin com token explícito | `WYD_ADMIN_SERVICE_TOKEN` não vazio; sem valor padrão |
| sessão com segredo explícito | `SESSION_SECRET` não vazio; a primeira sessão falha se faltar |
| imagem não-root | o Dockerfile já usa `USER wyd` |
| imagem reproduzível | Node pinado por digest e lockfile copiado no build |
| saúde com dependência | `portal` espera `admin` saudável; `admin` espera `db-init` concluído |
| sem segredo no browser | nenhuma variável de admin, banco, métrica ou sessão no HTML/JSON |
| sem estado escondido | `docker compose down -v` e `up` de novo têm o mesmo resultado |

**Fases da `P7`:**

| Fase | Entrega | Critério de saída |
|---|---|---|
| `P7.0` conferir configuração | `docker compose config` sem segredo impresso; serviços, portas, dependências e env conferidos | nenhum serviço sem imagem ou com porta fora de loopback |
| `P7.1` construir | `docker compose build db-init admin portal` | três imagens constroem com o lockfile atual |
| `P7.2` subir do zero | `docker compose down -v` e `docker compose up -d --build` | `db-init` termina com 0; `admin` e `portal` ficam `healthy` |
| `P7.3` provar HTTP | `curl` em `/`, `/login` e `/api/health` | `200` e JSON do portal; sem segredo no corpo |
| `P7.4` provar browser | abrir `http://127.0.0.1:3000`, fazer login de staff e abrir `/admin` | home, login e painel renderizam; nenhum erro de console que impeça a tela |
| `P7.5` repetir | `docker compose down -v` e repetir `P7.2`–`P7.4` | segunda execução idêntica, sem volume antigo |
| `P7.6` registrar | atualizar este estado e o GAP com a saída real | data, comandos e contagens no registro |

`P7.4` não substitui os testes existentes: `test:ui` continua sendo a prova Playwright do portal
contra o admin real. O aceite do Compose prova o caminho de containers; os dois podem falhar por
motivos diferentes.

**Prova de aceite:**

| Prova | Saída esperada |
|---|---|
| build das imagens | `db-init`, `admin` e `portal` construídos sem erro |
| banco | `db-init` aplica a série e os seeds e termina com código 0 |
| saúde | `docker compose ps` mostra `db`, `admin` e `portal` `healthy`; `db-init` `exited (0)` |
| HTTP | `GET /` `200`, `GET /login` `200`, `GET /api/health` `200` com `ok:true` |
| browser | home, login e `/admin` abrem em `http://127.0.0.1:3000` |
| isolamento | o HTML não contém `DATABASE_URL`, `WYD_ADMIN_SERVICE_TOKEN`, `SESSION_SECRET` nem URL de métrica |
| repetição | o ciclo `down -v` + `up` repete os resultados |

**Critério de aceite da página:**

1. `docker compose down -v` remove o volume e não deixa container;
2. `docker compose up -d --build` sobe `db`, roda `db-init`, sobe `admin` e sobe `portal`;
3. `docker compose ps` mostra `db`, `admin` e `portal` saudáveis e `db-init` com código 0;
4. `curl` em `/api/health` devolve `200` e `ok:true`;
5. o navegador abre `http://127.0.0.1:3000`, a home e `/login` renderizam, e o login de staff abre
   `/admin`;
6. o HTML não expõe segredo nem URL interna de métrica;
7. a mesma sequência passa uma segunda vez, a partir de volume vazio.

O portal **não** recebe `DATABASE_URL`, `WYD_DB_URL` nem credencial de banco. Se um dia precisar, a
decisão é do dono e muda a fronteira; não é um ajuste de Compose.

---

## 9. Riscos (`H`/`P`)

| Risco | Efeito | Mitigação |
|---|---|---|
| mover 128 consultas de uma vez | cenário PostgreSQL quebra sem dizer qual consulta | `P4` move um agregado por vez, com o cenário do agregado verde antes do próximo |
| transação com o ack do `wyd-admin` | `kick`/`broadcast` publicam escrita antes do ack ou duplicam envio | a UoW do gateway expõe o mesmo contrato de 3,5 s; o cenário de concorrência é critério de saída de `P4` |
| `tsc --noEmit` em módulo novo | build quebra por item público sem tipo | tipar no mesmo commit; `npm run typecheck` no critério de saída |
| `componentes.md` aceito descreve o contrário de `G1` | duas páginas donas do mesmo fato | `P5` substitui a página e mantém o histórico no git; até lá, `componentes.md` é a regra vigente |
| portal e admin mudam em PRs diferentes | site em produção chama rota que sumiu | `P0` muda portal, dublê E2E e docs no mesmo PR |
| série de migrations sem página | `0039` aplicada sem `ddl-confirmado.md` | item 3 de §10 |
| gateway fora do ar | site fora, inclusive home e login | G5 só retira a credencial depois de medir latência e capacidade (`wyd-ops`) |
| token de serviço vazio | o admin recusa subir e o portal não tem gateway | exigir `WYD_ADMIN_SERVICE_TOKEN` no ambiente; não criar valor padrão |
| `SESSION_SECRET` vazio | login falha na primeira sessão | exigir valor no ambiente; a falha é explícita |
| `db-init` não termina | `admin` e `portal` não sobem | tratar `service_completed_successfully` como pré-condição; ler o log do job |
| porta 3000 ocupada | browser abre outro processo | usar `WYD_PORTAL_PORT`; a porta publicada é só loopback |
| volume antigo | seed duplicado ou schema velho | aceite sempre parte de `docker compose down -v` |

---

## 10. Critérios atendidos para o aceite de `G1`–`G4`

As decisões estão respondidas, mas aceite de página exige o registro que as torna executáveis. Falta:

1. **ADR da fronteira (`G1`).** A proposta está escrita em
   [`proposta-gateway-central.md`](../proposta-gateway-central.md); ela foi aprovada pelo dono em
   2026-12-11 e falta a issue que a põe em vigor (`AGENTS.md` §5.3). Sem a issue, `P4` fica
   proibida.
2. **`fronteira.md` revisado.** A página aceita diz que o BFF lê por SQL. `G1` a contradiz: ou ela
   é revisada, ou vira `substituído` com link para esta página. A decisão de qual das duas formas é
   do dono de `fronteira.md`.
3. **`0033_gateway_read_grants.sql` documentada.** O arquivo existe no working tree (`V`,
   2026-12-11) e não aparece em `migrations-checklist.md`, `plano-migrations.md` nem
   `ddl-confirmado.md`. **Fechado:** depois da renumeração de `B3` o arquivo é
   `0033_gateway_read_grants.sql`, com página própria; o `migrations-checklist.md` registra
   `concluída` na linha 33.
4. **G3 provada de ponta a ponta — CONCLUÍDO (2026-12-13, `V`).** O portal chama o caminho plano
   (§2.6) e o E2E do portal sobe o `wyd-admin` real com um gravador de chamadas; não há mais servidor
   falso reproduzindo o contrato por fora.
5. **Página do `wyd-db` aceita — CONCLUÍDO (2026-12-12).** As decisões de lá (`D5` = B,
   `D6` = B, `D7` = A) e o aceite da
   [`proposta-reorganizacao-em-camadas.md`](../../../wyd-db/docs/planos/proposta-reorganizacao-em-camadas.md)
   liberaram `W0`.
6. **`componentes.md` e `plano-de-testes.md` atualizados — CONCLUÍDO (2026-12-13, `V`).**
   `componentes.md` descreve as camadas `dominio`, `aplicacao`, `adaptadores` e `bootstrap`; o E2E
   sobe o `wyd-admin` real. `fronteira.md`, `monitoramento.md`, `consumo-do-banco.md`
   e os roadmaps apontam para os mesmos caminhos.
7. **Dono de `tests/comum/` definido.** `planejamento-0.1.0/wyd-ops/docs/planos/estrategia-de-testes.md`
   §3.1 diz `tests/comum/`, e `crates/wyd-db/tests/comum/` já usa essa pasta (`V`, 2026-12-11);
   `ajustes-devops.md` §5.3 diz `tests/suporte/`. Duas pastas para a mesma factory é defeito de
   dono, e `P1` depende da correção de `ajustes-devops.md`.
8. **Documentação e build verdes depois de `P0`.** A árvore atual tem módulo morto e migration sem
   página; o aceite do plano pressupõe a árvore que o plano descreve, não a que está no working
   tree. A verificação de documento é `make doc-build` (Zensical `--strict`).
9. **Decisão sobre o `pg` sem SQL na produção.** `G4` mantém o nome do alvo; falta o dono confirmar
   que a feature de banco passa a significar "alvo que exige PostgreSQL" e que `pg` vira dependência
   de desenvolvimento (consequência direta de `G1`, mas é mudança de manifesto e de CI).

Os nove foram fechados até 2026-12-13; o aceite anterior liberou `P0`–`P6`. Nenhum deles se resolveu
por suposição do agente: cada um teve dono nomeado acima. A revisão consolidada de 2026-12-14, que
inclui a `P7`, foi **aceita** pelo dono e executada no mesmo dia; a prova está em §8.1.

## 11. O que esta página não cobre

- **Regra de negócio de cada rota:** é de `docs/specs/requisitos.md` e do contrato de fronteira.
- **Semântica de transação, prazo e idempotência:** é de [`fronteira.md`](../../../../wyd-docs/docs/sistemas/wyd-portal/arquitetura/fronteira.md)
  até `P5`.
- **Desenho interno do `wyd-admin`:** é da página irmã no `wyd-admin`.
- **Cronograma e issue:** a fila é do board, não desta página.
- **Implementação do gateway:** é da `proposta-gateway-central.md` e das fatias G1–G5.
- **Produção, TLS, domínio e proxy reverso:** ficam fora da `0.1.0`; o acesso local pelo Compose é
  §8.1.
