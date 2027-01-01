# Reorganização do `wyd-admin` em camadas

> Pergunta: "como o `wyd-admin` fica organizado em domínio, aplicação, adaptadores e infraestrutura, com que nomes, e em que ordem isso é refeito sem quebrar o contrato C4?"
> Público: desenvolvimento, arquitetura e QA do `wyd-admin`
> Dono: equipe do `wyd-admin`
> Base: [plano de testes](plano-de-testes.md); [componentes](../../../../wyd-docs/docs/sistemas/wyd-admin/arquitetura/componentes.md); [`contrato C4`](../../../../wyd-docs/docs/sistemas/wyd-admin/arquitetura/contrato-c4.md); [`reorganização do wyd-db`](../../../wyd-db/docs/planos/proposta-reorganizacao-em-camadas.md)
> Revisado em: 2026-12-11

**Estado:** aceito (2026-12-12). P0–P6 concluídos em 2026-12-12: sqlx removido das deps de produção, ADR-ADM-0003 atualizado, docs (`componentes.md`, `plano-de-testes.md`) atualizados — `banco.md` saiu na poda de 2026-12-14, tests/qualidade/guardas.rs criado (3 testes; 4 desde 2026-12-19 com a guarda de prazos SQL do caminho `pg`). Portal path corrigido (`/leitura` prefixo removido). As quatro decisões de arquitetura foram
respondidas pelo dono em 2026-12-11 (§1) e os nove critérios de §10 foram fechados até 2026-12-12; a
`ADR-ADM-0003` e a migration `0033` estão documentadas. Não há fase ou lacuna pendente no `wyd-admin`.

**Níveis de afirmação nesta página**

| Nível | Cobre, nesta página | Fonte |
|---|---|---|
| `P` | árvore-alvo, nomes, fases, critérios de saída | esta página |
| `H` | risco e efeito colateral ainda não medido | §9, com o ID da lacuna quando existir |
| `V` | o que existe hoje em `crates/wyd-admin/` | comando, caminho e data, colados na afirmação |
| sem marca | contrato C4, `AGENTS.md` e regra do PostgreSQL | documentos citados em `Base:` |

---

## 1. As quatro decisões que esta página aplica

| ID | Pergunta | Resposta do dono (2026-12-11) | Efeito aqui |
|---|---|---|---|
| `D1` | quem é dono do SQL que o `wyd-admin` escreve hoje? | **`wyd-db`**: portas, modelos e unidade de trabalho moram no `wyd-db`; o `wyd-admin` só consome | §6; o crate perde `sqlx` da dependência de produção |
| `D2` | nomenclatura: português ou inglês? | **A**: identificadores em português; camadas `dominio`, `aplicacao`, `adaptadores`, `infra`, `bootstrap`; nenhum alias em inglês | §3 e §4; os nomes de fio do C4 não mudam |
| `D3` | qual forma de rota? | **padrão RESTful**: recurso no plural, caminho plano, sem prefixo de finalidade | §2.6 e P0; quem muda é o portal, não o admin |
| `D4` | quais alvos de teste? | **A**: manter `contrato` e `sistema` | §7; os nomes de comando do CI não mudam |

`D1` muda a fronteira entre dois sistemas. Pela regra `AGENTS.md` §5.3 e §5.10, isso exige ADR aceito
antes da execução, e o ADR aponta para a issue que o coloca em vigor. Nenhum dos dois existe ainda —
é o item 1 de §10.

O que **não** está em discussão nesta página: o envelope `ok`/`data`/`error`, os códigos `ADM_*`, os
prazos (2 s de transação, 1,5 s de ack por destino e 3,5 s no total de kick/broadcast), as variáveis de ambiente, o papel `wyd_admin` e
a semântica de cada ação. Reorganizar não muda contrato: muda onde o código mora e como se chama.

## 2. O que existe hoje (`V`, 2026-12-11)

Comandos na raiz do repositório. A árvore de `src/` cresceu por fatia, não por camada: cada assunto
chegou com DTO, validação, SQL e handler no mesmo arquivo, e o resultado é o que a tabela abaixo mede.

| Fato medido | Comando |
|---|---|
| `src/` tem 55 módulos `.rs` e 12.276 linhas | `find crates/wyd-admin/src -name '*.rs' \| xargs wc -l` |
| 87 chamadas `sqlx::query*` em 16 módulos de `src/` | `grep -rn 'sqlx::query' crates/wyd-admin/src` |
| 17 módulos passam de 300 linhas; o maior é `src/http/mod.rs` (824) | `find crates/wyd-admin/src -name '*.rs' -exec wc -l +` |
| `tests/` tem 5.075 linhas, e `tests/sistema/integracao_pg.rs` sozinho responde por 1.206 | `find crates/wyd-admin/tests -name '*.rs' \| xargs wc -l` |
| o crate **não** depende de `wyd-db` | `grep -n 'wyd-db' crates/wyd-admin/Cargo.toml` — sem resultado |

### 2.1 Cada assunto em quatro lugares diferentes

`src/acoes/{conta,moderacao,carteira,canal,economia,controle,mercado}.rs` guardam, no mesmo módulo,
o DTO do corpo, a validação, o erro da ação e — em `moderacao.rs` — um `RepositorioModeracao` em
memória (`V`, 2026-12-11). O SQL do mesmo assunto está em `src/banco/<assunto>.rs`; o handler, em
`src/http/<assunto>.rs`. Quem lê uma ação precisa abrir três módulos e adivinhar qual é a regra e qual
é o transporte.

### 2.2 O banco tem `mod.rs` de 714 linhas

`src/banco/mod.rs` (`V`, 2026-12-11) acumula: criação do pool, preflight de papel,
`SET LOCAL statement_timeout`/`lock_timeout`, abertura e fechamento da chave de idempotência,
tipos de pedido e resposta, o deadline de processo e o teste de concorrência. Não é uma camada: é o
ponto onde toda escrita passa.

### 2.3 O HTTP tem `mod.rs` de 824 linhas

`src/http/mod.rs` (`V`, 2026-12-11) acumula listener TCP, leitura de requisição, autenticação de
serviço, envelope de resposta, log, despacho e o caminho do `Banco`. O catálogo de rotas já saiu para
`src/http/rotas.rs` (407 linhas), mas os handlers reparseiam o identificador do caminho que o catálogo
acabou de validar.

### 2.4 Nomes em dois idiomas, com alias dos dois lados

`src/idempotencia/mod.rs` expõe `validar_chave` e `key_valida`, além do tipo
`IdempotencyError = ErroIdempotencia`; `src/auth/mod.rs` expõe `extrair_trace_id` e `trace_id`
(`V`, 2026-12-11). O alias não é compatibilidade: é dívida — duas bocas para o mesmo fato.

### 2.5 Dois módulos mortos

`src/banco/leitura.rs` (485 linhas) e `src/http/leitura.rs` (98 linhas) não são declarados por
`lib.rs` nem por `http/mod.rs` e citam `crate::leitura`, que não existe (`V`, 2026-12-11: `grep -rn
'mod leitura' crates/wyd-admin/src` sem resultado). São rascunho de um desenho que a rota plana
substituiu.

### 2.6 A rota de leitura está quebrada entre portal e admin

O `wyd-admin` serve `/stats`, `/news`, `/guides`, `/ranking`, `/launcher`, `/items/{item_index}`,
`/maps`, `/search` e `/characters/{id}/armory` (`V`: `src/http/conteudo.rs`). O portal chama
`${base}/leitura${path}` (`V`: `wyd-portal/src/admin/leitura.ts`, linha 33), ou seja,
`GET /leitura/news`, que o admin não reconhece (`V`, 2026-12-13: o arquivo citado não existe mais).
O portal passou a chamar o caminho plano e o E2E fala com o `wyd-admin` real; `tests/comum/setup.mjs`
só grava as chamadas na frente do gateway, sem SQL copiado.

## 3. Regras de organização (`P`)

Uma regra por linha, com a trava que a torna verificável.

| Regra | Forma |
|---|---|
| uma responsabilidade por arquivo | módulo com mais de um motivo para mudar é dividido antes do merge |
| uma responsabilidade por tipo | DTO não valida, validador não escreve, handler não decide regra |
| uma responsabilidade por função | função faz uma coisa e cabe na tela; extração preferida a comentário |
| teto de 300 linhas | módulo acima de 300 linhas reprova na revisão; o alvo é 150 |
| dependência aponta para dentro | `dominio` não importa `aplicacao`, `adaptadores`, `infra` nem `sqlx`; `aplicacao` não importa `adaptadores` |
| uma camada, um vocabulário | `dominio`: regra e tipo; `aplicacao`: caso de uso e porta; `adaptadores`: HTTP e cliente; `infra`: log e relógio; `bootstrap`: ambiente e composição |
| nome em português | `RepositorioConta`, `UnidadeDeTrabalho`, `CriarConta`, `RespostaErro`; sem sufixo `Manager`, `Helper`, `Service`, `Impl` |
| sem alias | nome antigo sai no mesmo commit do novo; nada de `pub use` para “não quebrar” quem não existe |
| fio congelado | campo JSON, código `ADM_*`, caminho HTTP e variável de ambiente são contrato do C4 e do portal: não acompanham a renomeação interna |
| erro na borda | cada camada traduz o erro da camada de baixo; `ErroDominio` não carrega `sqlx::Error`, e o handler não monta mensagem de banco |

## 4. Árvore-alvo (`P`)

```text
crates/wyd-admin/src/
├── lib.rs                      módulos públicos e reexports
├── main.rs                     chama bootstrap::processo::subir()
├── bootstrap/                  ambiente e composição; único lugar que lê variável
│   ├── configuracao.rs         DSN, token de serviço, URL do controle, prazos
│   ├── composicao.rs           liga porta → adaptador; monta o grafo
│   └── processo.rs             listener, /health, /ready, desligamento
├── dominio/                    regra pura; sem IO, sem async, sem sqlx
│   ├── erro.rs                 ErroDominio + código ADM_*
│   ├── papel.rs                Papel e hierarquia Admin > Moderator > Member
│   ├── conta/
│   │   ├── cadastro.rs         login, e-mail, teto de conta
│   │   └── identificador.rs    id de conta e de personagem
│   ├── moderacao/
│   │   ├── acao.rs             bloquear/desbloquear e motivo
│   │   └── estado.rs           estado da conta moderada
│   ├── carteira/
│   │   ├── ajuste.rs           crédito/débito e `expected_*`
│   │   └── moeda.rs            faixa e unidade
│   ├── canal/
│   │   └── configuracao.rs     grupo, canal, capacidade, manutenção
│   ├── economia/
│   │   ├── imposto.rs          alíquota e faixa
│   │   └── preco.rs            preço global de item
│   ├── controle/
│   │   ├── expulsao.rs         kick: sessão e motivo
│   │   └── transmissao.rs      broadcast: canal e texto
│   ├── mercado/
│   │   ├── custodia.rs         item, espaço e taxa
│   │   └── entrega.rs          entregar, devolver e cancelar
│   ├── idempotencia/
│   │   ├── chave.rs            formato da chave
│   │   └── resumo.rs           hash canônico do corpo
│   └── conteudo/
│       ├── recurso.rs          recurso reconhecido e rota-modelo
│       ├── consulta.rs         `limit`, `q` e `category`
│       └── busca.rs            termo e padrão `LIKE`
├── aplicacao/                  caso de uso; orquestra porta, sem saber de HTTP
│   ├── porta/
│   │   ├── controle_remoto.rs  única porta do admin: fala com o wyd-server
│   │   └── relogio.rs          instante de referência para `_at` e prazo
│   ├── caso_de_uso/
│   │   ├── criar_conta.rs
│   │   ├── moderar_conta.rs
│   │   ├── ajustar_carteira.rs
│   │   ├── configurar_canal.rs
│   │   ├── definir_imposto.rs
│   │   ├── definir_preco.rs
│   │   ├── expulsar_sessao.rs
│   │   ├── transmitir.rs
│   │   ├── custodiar_item.rs
│   │   ├── entregar_custodia.rs
│   │   ├── devolver_custodia.rs
│   │   ├── cancelar_custodia.rs
│   │   ├── consultar_acao.rs
│   │   └── ler_conteudo.rs
│   └── servico/
│       └── idempotencia.rs     replay, conflito e conclusão da chave
├── adaptadores/
│   ├── entrada/
│   │   └── http/
│   │       ├── servidor.rs     aceita conexão e delega
│   │       ├── requisicao.rs   método, caminho, cabeçalho e corpo
│   │       ├── resposta.rs     status, cabeçalho e envelope
│   │       ├── autenticacao.rs token de serviço e papel
│   │       ├── rotas.rs        catálogo e variante tipada
│   │       ├── despacho.rs     variante → caso de uso
│   │       ├── erro.rs         ErroDominio → status e código
│   │       ├── saude.rs        /health e /ready
│   │       ├── conta.rs
│   │       ├── moderacao.rs
│   │       ├── carteira.rs
│   │       ├── canal.rs
│   │       ├── economia.rs
│   │       ├── controle.rs
│   │       ├── mercado.rs
│   │       ├── consulta.rs
│   │       └── conteudo.rs
│   └── saida/
│       └── wyd_server/
│           └── cliente_controle.rs
└── infra/
    ├── log.rs                  evento estruturado sem PII
    └── relogio.rs              relógio do sistema para a porta de tempo
```

A árvore **não** tem `src/banco/`. O SQL, o pool, a transação e a leitura saem para o `wyd-db` por
`D1`; o que resta no admin é regra, orquestração, transporte e log. O desenho do lado do `wyd-db`
está em [`proposta-reorganizacao-em-camadas.md`](../../../wyd-db/docs/planos/proposta-reorganizacao-em-camadas.md).

## 5. Mapa de migração (`P`)

Uma linha por módulo de hoje. “Origem” é o que existe (`V`); “destino” é arquivo da árvore de §4.

| Origem (hoje) | Destino | O que muda |
|---|---|---|
| `src/acoes/conta.rs` | `dominio/conta/*` + `aplicacao/caso_de_uso/criar_conta.rs` | regra pura separada do DTO |
| `src/acoes/moderacao.rs` | `dominio/moderacao/*` + `caso_de_uso/moderar_conta.rs` | o `RepositorioModeracao` em memória sai para `tests/contrato/` |
| `src/acoes/carteira.rs` | `dominio/carteira/*` + `caso_de_uso/ajustar_carteira.rs` | validação e erro em arquivos próprios |
| `src/acoes/canal.rs` | `dominio/canal/configuracao.rs` + caso de uso | idem |
| `src/acoes/economia.rs` | `dominio/economia/{imposto,preco}.rs` + dois casos de uso | um arquivo por ação |
| `src/acoes/controle.rs` | `dominio/controle/*` + `expulsar_sessao.rs`, `transmitir.rs` | ack do controle vira porta |
| `src/acoes/mercado.rs` | `dominio/mercado/*` + quatro casos de uso | quatro operações, quatro arquivos |
| `src/acoes/conteudo/{dto,erro,consulta}.rs` | `dominio/conteudo/*` + `caso_de_uso/ler_conteudo.rs` | DTO de resposta fica no adaptador HTTP |
| `src/banco/mod.rs` | `wyd-db` (pool, transação, UoW) + `aplicacao/servico/idempotencia.rs` | o admin deixa de abrir `BEGIN` |
| `src/banco/{conta,moderacao,carteira,canal,economia,controle,mercado}.rs` | `wyd-db`: `porta/<agregado>.rs` + `adaptador/postgres/<agregado>.rs` | SQL por agregado, fora do admin |
| `src/banco/conteudo/*` | `wyd-db`: `porta/conteudo.rs` + `adaptador/postgres/conteudo.rs` | consultas de leitura, uma por recurso |
| `src/http/mod.rs` | `adaptadores/entrada/http/{servidor,requisicao,resposta,autenticacao,despacho,erro}.rs` | 824 linhas em seis arquivos |
| `src/http/{canal,conta,conteudo,controle,economia,mercado}.rs` | mesmo caminho, um arquivo por assunto | handler só traduz HTTP ↔ caso de uso |
| `src/http/rotas.rs` | `adaptadores/entrada/http/rotas.rs` | `Rota` passa a carregar identificador tipado |
| `src/auth/mod.rs` | `adaptadores/entrada/http/autenticacao.rs` + `dominio/papel.rs` | token é transporte; papel é domínio |
| `src/idempotencia/mod.rs` | `dominio/idempotencia/*` + `aplicacao/servico/idempotencia.rs` | alias em inglês removido |
| `src/observabilidade.rs` | `infra/log.rs` | nome em português |
| `src/parametros.rs` | `adaptadores/entrada/http/requisicao.rs` | divisor de caminho é do transporte |
| `src/server/mod.rs` | `adaptadores/saida/wyd_server/cliente_controle.rs` | 472 linhas viram cliente e porta |
| `src/contrato/*` | `tests/contrato/*` | dublê é teste, não produção |
| `src/banco/leitura.rs` e `src/http/leitura.rs` | nenhum | apagar: módulo morto (§2.5) |

## 6. Fronteira com o `wyd-db` (`D1`, `P`)

O `wyd-admin` deixa de escrever SQL. O que ele passa a receber do `wyd-db`:

| Peça | Dono | O que o admin faz com ela |
|---|---|---|
| `Dsn`, `Pool` e política de conexão | `wyd-db` | recebe o pool pronto no `bootstrap`; não lê `WYD_DB_URL_ADMIN` duas vezes |
| `UnidadeDeTrabalho` (`BEGIN`/`COMMIT`/`ROLLBACK`, `SET LOCAL` de `statement_timeout` 2 s e `lock_timeout` 1,5 s) | `wyd-db` | abre **uma** unidade por mutação, dentro de `aplicacao` |
| porta e adaptador por agregado (conta, moderação, carteira, canal, economia, controle, mercado, idempotência, conteúdo) | `wyd-db` | o caso de uso chama a porta; não vê `sqlx` |
| regra de dado (faixa, `expected_*`, custódia) | `wyd-db` | valida antes de abrir a unidade; erro do banco vira `ADM_CONFLICT` |

Duas consequências que o plano assume:

1. **`sqlx` sai da dependência de produção do admin.** O crate passa a depender de `wyd-db` por
   `path`. `sqlx` fica como dependência de desenvolvimento, para as fixtures de `tests/`.
2. **A feature `pg` deixa de gatear código de produção.** Ela continua marcando “alvo que exige
   PostgreSQL”, agora em `tests/sistema.rs`; `D4` mantém o nome do alvo e do comando.

A ordem de execução é obrigatória: a porta e o adaptador nascem no `wyd-db` **antes** de o admin
apagar a consulta correspondente. O contrário deixa o crate sem escrita e o contrato sem prova.

## 7. Testes (`D4`, `P`)

A política é a de [`plano-de-testes.md`](plano-de-testes.md) e de
`planejamento-0.1.0/wyd-ops/docs/planos/estrategia-de-testes.md` §3.1; aqui só o recorte de alvo.

```text
crates/wyd-admin/tests/
├── contrato.rs                 agregador do alvo `contrato`
├── contrato/
│   ├── envelope.rs             status e envelope de cada rota, sem banco
│   ├── autenticacao.rs         401, 403 e token de serviço
│   ├── idempotencia.rs         chave inválida, replay e conflito
│   ├── acoes.rs                um cenário por rota de ação
│   └── leitura.rs              um cenário por recurso público
├── sistema.rs                  agregador do alvo `sistema`
├── sistema/
│   ├── conta.rs
│   ├── moderacao.rs
│   ├── carteira.rs
│   ├── canal.rs
│   ├── economia.rs
│   ├── kick_broadcast.rs
│   ├── custodia.rs
│   ├── auditoria.rs
│   ├── papel.rs
│   ├── conteudo.rs
│   └── processo.rs             boot, papel, /ready e desligamento
└── comum/
    ├── mod.rs                  reexports das factories
    ├── banco.rs                pool, série aplicada, limpeza por `TRUNCATE`
    ├── conta.rs
    ├── canal.rs
    ├── cidade.rs
    ├── personagem.rs
    └── controle.rs             dublê de `ControleRemoto`
```

Regras do desenho:

| Regra | Resultado |
|---|---|
| teste de regra mora no módulo que a contém (`#[cfg(test)] mod testes`) | `cargo test --lib` prova validação, hash e papel sem banco |
| dublê de porta mora em `tests/contrato/` | `src/` não tem mais código só de teste |
| factory em `tests/comum/` | nenhum id mágico, nenhum `sleep`, nenhum estado global |
| `integracao_pg.rs` dividido por assunto | cada arquivo abaixo de 300 linhas e com um motivo para mudar |
| prova de fronteira | teste de `tests/contrato/leitura.rs` fixa o caminho plano de `D3`: `GET /news`, nunca `/leitura/news` |

## 8. Fases (`P`)

| Fase | Entrega | Critério de saída |
|---|---|---|
| `P0` verdade e limpeza | apaga os dois módulos mortos; alinha portal, dublê E2E e docs ao caminho plano; documenta a `0039` | `cargo check --all-targets --features pg` verde; portal com `typecheck` verde; `make doc-build` verde |
| `P1` testes primeiro | `src/contrato/*` → `tests/contrato/`; `integracao_pg.rs` dividido em `moderacao`, `carteira` e `processo`; `tests/comum/` criado; CI atualizado | `cargo test --features pg --test sistema -- --test-threads=1` e `--test contrato` verdes; cobertura não cai |
| `P2` domínio | extrai `dominio/*` puro, arquivo por assunto; `acoes/*` fica só como fachada temporária | teste de lib cobre cada regra extraída; nenhum `sqlx` em `dominio` |
| `P3` aplicação e HTTP | portas, casos de uso, `adaptadores/entrada/http/*`, `bootstrap/*`; `http/mod.rs` deixa de existir | cada handler com um motivo para mudar; `Rota` com identificador tipado |
| `P4` fronteira `wyd-db` | move pool, transação, UoW e SQL por agregado para o `wyd-db`; admin apaga `banco/*` e perde `sqlx` | cenários PostgreSQL verdes **sem** mudança de SQL; `cargo tree -p wyd-admin` sem `sqlx` em produção |
| `P5` limpeza e documentos | remove alias, atualiza `componentes.md`, `plano-de-testes.md`, ADR e portal | `make doc-build` verde; nenhuma página citando `src/contrato/` |
| `P6` guarda | teste de importação: `sqlx` fora de `src/`, `dominio` sem IO, módulo acima de 300 linhas listado | guarda reprova a violação por nome de módulo, não por inspeção manual |

`P0` roda antes de tudo porque conserta a fronteira quebrada do portal e remove código morto; sem
ela, qualquer refatoração transporta um defeito. `P1` roda antes do desenho porque o desenho só é
seguro com a rede de testes no lugar.

## 9. Riscos (`H`/`P`)

| Risco | Efeito | Mitigação |
|---|---|---|
| mover 87 consultas de uma vez | cenário PostgreSQL quebra sem dizer qual consulta | `P4` move um agregado por vez, com o cenário do agregado verde antes do próximo |
| transação com o ack do `wyd-server` | `kick`/`broadcast` publicam escrita antes do ack ou duplicam envio | a UoW do `wyd-db` expõe o mesmo contrato de 3,5 s no total (2 s de transação + 1,5 s de ack); o cenário de concorrência é critério de saída de `P4` |
| `#![deny(missing_docs)]` em módulo novo | build quebra por item público sem comentário | documentar no mesmo commit; `cargo doc --no-deps` no critério de saída |
| a página `banco.md` (aceita em 2026-12-01) afirmava o contrário de `D1` | duas páginas donas do mesmo fato | resolvido em 2026-12-14: a página saiu (`o corte documental` §8.11) e o histórico fica no git |
| portal e admin mudam em PRs diferentes | site em produção chama rota que sumiu | `P0` muda portal, dublê E2E e docs no mesmo PR |
| série de migrations sem página | `0039` aplicada sem `ddl-confirmado.md` | item 3 de §10 |

## 10. Critérios atendidos para o aceite de `D1`–`D4`

As decisões foram respondidas e o aceite veio em 2026-12-12. A lista abaixo guarda o que o fechou:

1. **ADR da fronteira (`D1`).** A proposta está escrita em
   [`ADR-ADM-0003`](../../../../wyd-docs/docs/sistemas/wyd-admin/arquitetura/adr/adr-adm-0003-sql-administrativo-no-wyd-db.md);
   ela foi aceita em 2026-12-11 e falta a issue que a põe em vigor (`AGENTS.md` §5.3). Sem a issue,
   `P4` fica proibida.
2. **`D1` registrada em ADR.** A página `banco.md`, aceita em 2026-12-01, dizia que o admin é dono do pool, da transação
   e dos repositórios SQL. `D1` a contradiz: ou ela é revisada, ou vira `substituído` com link para
   esta página. A decisão de qual das duas formas é do dono de `banco.md`.
3. **`0033_gateway_read_grants.sql` documentada.** O arquivo existe no working tree
   (`V`, 2026-12-11) e não aparece em `migrations-checklist.md`, `plano-migrations.md` nem
   `ddl-confirmado.md`. Enquanto a série não o aceitar, o `GRANT` de leitura não tem dono e `P0`
   não fecha.
4. **G1 provada de ponta a ponta — CONCLUÍDO (2026-12-13, `V`).** As rotas de leitura do `wyd-admin`
   são as que o portal chama, e o E2E do portal sobe o `wyd-admin` real com um gravador de chamadas.
5. **Página do `wyd-db` aceita — CONCLUÍDO (2026-12-12).** As decisões de lá (`D5` = B, `D6` = B,
   `D7` = A) e o aceite da
   [`proposta-reorganizacao-em-camadas.md`](../../../wyd-db/docs/planos/proposta-reorganizacao-em-camadas.md)
   liberaram `P4`.
6. **`componentes.md` e `plano-de-testes.md` atualizados.** O primeiro descreve `src/contrato/` como
   módulo de produção; o segundo manda os testes de contrato para `src/contrato/*` e a matriz do CI
   para os assuntos de hoje. `D2` e `D4` mudam os dois.
7. **Dono de `tests/comum/` definido.** `planejamento-0.1.0/wyd-ops/docs/planos/estrategia-de-testes.md`
   §3.1 diz `tests/comum/`, e `crates/wyd-db/tests/comum/` já usa essa pasta (`V`, 2026-12-11);
   o documento `ajustes-devops.md` (que saiu na poda de 2026-12-14) dizia `tests/suporte/`. Duas pastas para a
   mesma factory é defeito de dono, e `P1` depende da correção de `ajustes-devops.md`.
8. **Documentação e build verdes depois de `P0`.** A árvore atual tem módulo morto e migration sem
   página; o aceite do plano pressupõe a árvore que o plano descreve, não a que está no working
   tree. A verificação de documento é `make doc-build` (Zensical `--strict`).
9. **Decisão sobre o `pg` sem `sqlx` na produção.** `D4` mantém o nome do alvo; falta o dono confirmar
   que a feature `pg` passa a significar “alvo que exige PostgreSQL” e que `sqlx` vira dependência de
   desenvolvimento (consequência direta de `D1`, mas é mudança de manifesto e de CI).

Os nove foram fechados até 2026-12-12; a página está `aceito` e `P0`–`P6` foram executados. Nenhum
deles se resolveu por suposição do agente: cada um teve dono nomeado acima.

## 11. O que esta página não cobre

- **Regra de negócio de cada ação:** é de `docs/specs/acoes.md` e do contrato C4.
- **Semântica de transação, prazo e idempotência:** está no código atual (`crates/wyd-admin/src/banco/`) e na
  série do `wyd-db`; a página `banco.md` que a descrevia saiu em 2026-12-14.
- **Desenho interno do `wyd-db`:** é da página irmã no `wyd-db`.
- **Cronograma e issue:** a fila é do board, não desta página.
