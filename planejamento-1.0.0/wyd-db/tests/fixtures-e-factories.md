> Pergunta: "que recurso compartilhado a suíte tem, o que é factory e o que é fixture, e como o dado é limpo?"
> Público: QA / testador
> Dono: equipe do `wyd-db`
> Base: `../docs/guia-teste/fixtures-e-factories.md` (regra); `../docs/guia-teste/testes-de-sistema.md` §"Isolamento"; `../wyd-db-1.0.0.md` §6.17
> Revisado em: 2026-12-02

**Estado:** aceito (2026-11-24), atualizado em 2026-12-02 — `tests/comum/factory.rs` existe com cinco
factories, fixture de conteúdo e limpeza por chave; `resgate` segue planejada.

**Quatro níveis de afirmação convivem aqui:**

- **`P`** — tudo o que a página diz sobre `comum/`: `mod.rs` (harness), `pg.rs` (pool) e `factory.rs`
  existem; `db.rs` e `serie.rs` seguem planejados.
- **`H`** — dúvida aberta, dita e localizada em §5, com o dono que a fecha.
- **`V`** — o que foi medido nesta árvore em 2026-11-24, com o arquivo ao lado.
- **sem marca** — regra de projeto (`../docs/convencoes.md`) e comportamento do PostgreSQL
  (`../padrao-banco.md` §13).

Esta página é o **inventário planejado** de `tests/common/`; a regra de quando usar factory ou fixture é de
`../docs/guia-teste/fixtures-e-factories.md` e não se repete aqui. A diferença de dono é a mesma das
outras duplas: o guia diz **como**, esta página diz **o que existe**.

**Alvo escrito onde roda:** `sistema_pg`, `reversibilidade_pg`, `runner_pg`, `sistema_sessoes` e
`sistema_stack_caps` — os cinco que abrem conexão ([index.md](index.md) §2). Nenhum alvo de contrato usa
`common/`: os dois leem texto e não podem depender de banco (`specs/contrato.md` regra 1).

## 1. Inventário de `tests/comum/`
**Sem arquivo no repositório:** `db.rs` e `serie.rs` — caminho planejado; nenhum dos dois está versionado.

O nome da pasta no repositório é `comum/`, não `common/`; o inventário abaixo é o real, medido em
2026-12-02.

| Arquivo | Papel | O que expõe | Precisa de banco |
|---|---|---|---|
| `mod.rs` | harness `psql` | `psql(sql)` e a DSN do container/CI; falha nomeando a variável | sim |
| `pg.rs` | harness `sqlx` | `dsn_sqlx()` e `pool_sqlx()` | sim |
| `factory.rs` | criação de dado | `Chave`, `Limpeza`, `versao_de_conteudo`, `canal_jogavel`, `pessoa`, `conta`, `personagem`, `sessao`, `grant` | sim |
| `db.rs` | ciclo do banco | `provisionar()`, `aplicar_serie()`, `conectar(papel)`, `descartar()` — **planejado** | sim |
| `serie.rs` | leitura da série | `ler(dir)` e `fixture(nome)` — **planejado**; hoje quem lê a série é o próprio alvo | não |

**Contrato de `db.rs`:** `provisionar()` roda o provisionamento real (`WYD_PROVISION_DSN`), não um
`CREATE SCHEMA` caseiro; `aplicar_serie()` roda o runner real (`WYD_DB_URL_MIGRATOR`); `descartar()`
derruba o banco inteiro. Teste que monta schema à mão prova um schema que não existe.

**Contrato de `serie.rs`:** lê o diretório **como texto**, com o mesmo parser que o runner usa
(`../src/migrate/spec.md` §2). Não é um segundo parser: se o contrato e o runner discordarem, um dos
dois está errado.

## 2. Factory × fixture, em uma linha cada

| Recurso | O que é | Quando usar |
|---|---|---|
| **factory** | função que cria a entidade com chave própria e devolve o id | todo teste de sistema que precisa de conta, personagem, sessão, grant ou resgate |
| **fixture** | dado estático lido de `resources/`, nunca escrito no banco pela suíte | teste de contrato, que lê a série de `resources/serie/` sem conexão |

Factory que devolve id é a regra que mata o id mágico: o teste usa o que a função devolveu, nunca
`1`, `42` ou `7662`.

## 3. As factories, com o consumidor real

| Função | Cria | Chave própria | Consumidor hoje |
|---|---|---|---|
| `factory::pessoa` | `portal.person` com e-mail único derivado da chave e papel pedido | `chave` | `sistema_sessoes` (`leitura_por_view`, `sessao_viva_unica_por_indice`, `chaves_isoladas_em_paralelo`) |
| `factory::conta` | `game.account` na vaga pedida (1..5) **e** `game.account_wallet` | `chave` + vaga | os mesmos três cenários |
| `factory::personagem` | `game.character` ligado a uma conta, na versão de conteúdo da fixture | `chave` | os mesmos três cenários |
| `factory::sessao` | `game.session` viva ou liberada, opcionalmente com personagem | `chave` | os mesmos três cenários |
| `factory::grant` | linha em `ops.delivery_queue` no estado pedido (`pending`, `applied`) | `chave` | `chaves_isoladas_em_paralelo` |
| `factory::resgate` | `portal.daily_reward_claim` para conta e dia | `chave` + dia | **nenhum** — a factory nasce com o primeiro teste que a exigir |

A chave é [`Chave::nova`], derivada de relógio e contador de processo: dois cenários em paralelo nunca
recebem a mesma, e o sufixo aparece no e-mail, no login e no nome do personagem. A fixture de conteúdo é
`factory::versao_de_conteudo`, que devolve o id da linha única de `content.content_version`
(`ck_content_version_linha_unica` fixa `id = 1`, então a "versão própria" é a linha da suíte, criada por
`ON CONFLICT DO NOTHING` e nunca apagada); `factory::canal_jogavel` garante o canal 0/1 que
`ck_server_channel_jogavel` exige.

**O que as factories não fazem:** não criam catálogo — o catálogo é da série (`CAP-07`, `CAP-08`); teste
que precisa de item usa o que o seed aplicado trouxe, ou cria a sua própria linha com chave.

## 4. Limpeza

| Regra | Consequência de violar |
|---|---|
| cada teste limpa **só a chave que criou** | `TRUNCATE` na base inteira esconde dependência e quebra o paralelismo |
| a limpeza roda mesmo quando o teste falha | linha órfã faz o teste seguinte passar por acidente |
| o banco inteiro morre no fim do binário | recriar é mais barato que limpar, e o próximo alvo começa limpo |
| ordem de limpeza respeita a FK (filho antes do pai) | `DELETE` que falha por FK vira verde falso se for ignorado |

## 5. Dúvidas abertas

| Dúvida | O que a resolve | Dono |
|---|---|---|
| como dois binários de sistema rodam em paralelo sem colidir no banco descartável? | resolvida para **linhas**: `Chave::nova` isola o dado e `sistema_sessoes` roda em paralelo (medido em 2026-12-02). O **banco descartável por binário** continua dependendo de `db.rs`, que não existe | autor de `db.rs` |
| a limpeza por chave sobrevive a falha no meio do teste? | resolvida: `Limpeza` é guard de `Drop` e apaga na ordem inversa da criação, em thread própria; durante o unwind ela não entra em pânico, só imprime o erro | dono do alvo |

## 6. O que esta página não decide

- **Não define a política de fixture:** é de `../docs/guia-teste/fixtures-e-factories.md`.
- **Não define o dado de conta:** é de [dados-de-teste.md](dados-de-teste.md).
- **Não define o formato dos recursos:** é de [resources/README.md](resources/README.md).
- **Não decide o isolamento entre alvos:** é de `../docs/guia-teste/testes-de-sistema.md` §"Paralelismo",
  que hoje declara a intenção sem medição.
