> Pergunta: "o que é cada pasta do crate e quem pode importar quem?"
> Público: Desenvolvedor novo e revisor de PR
> Dono: equipe do `wyd-db`
> Base: `wyd-db-0.1.0.md` §6.16; `src/migrate/spec.md` §10; `src/provision/spec.md` §5
> Revisado em: 2026-11-25

**Estado:** aceito (2026-12-02)

`repo/` (leitura C4, fila, grants) e `transfer/save.rs` (save, flush de shutdown) estão
**implementados**; `model/` e `pool/` continuam planejados e `error.rs` de topo não existe — cada
módulo tem o seu erro. A árvore abaixo é a **planejada** para `crates/wyd-db/src/`. Ela separa
domínio, portas, orquestração e infraestrutura em `migrate` e `provision`, e mantém o restante do
crate como superfície de repositório e transferência. O objetivo é que `sqlx` e `std::fs` não vazem
para o domínio.

## 1. Árvore comentada

```text
crates/wyd-db/src/
├── lib.rs                 versão de schema e reexports públicos
├── error.rs               erro de topo do crate
├── dsn.rs                 Dsn: parse, invariante e Debug redigido
├── model/                 tipos de pessoa, conta, sessão, personagem, clã e auditoria
├── pool/                  configuração e criação de conexões
├── repo/                  operações de repositório; SQL concentrado em repo/pg.rs
├── transfer/              save do personagem e transferência de estado
├── migrate/               runner de migrations
│   ├── migration/         modelo puro: versão, checksum, SQL, arquivo, conjunto e plano
│   ├── port/              Source, Ledger, MigrationTxn/Executor e AdvisoryLock
│   ├── app/               runner: preflight, lock, prepare, apply/down
│   └── adapter/           PgAdapter e FsSource
└── provision/             papéis e estado de public
    ├── domain/            ROLES, observado e plano
    ├── port/              Catalog e Script
    ├── app/               runner: render, plan, check, apply
    └── adapter/           PgProvisionAdapter
```

`model/mod.rs`, `pool/mod.rs`, `repo/mod.rs` e `transfer/mod.rs` são reexport, não páginas próprias;
a árvore de páginas está em `wyd-db-0.1.0.md` §6.16. O diretório `src/migrate/` tem 21 arquivos e
`src/provision/`, 13; não são espelhos do restante do crate.

## 2. Regra de dependência

| Camada | Pode importar | Não pode |
|---|---|---|
| `migration/` | `core` e tipos de `std` | `std::fs`, `std::env`, `port`, `app`, `adapter`, `sqlx`, `tokio` |
| `port/` | `migration` e tipos de `std` | `std::fs`, `std::env`, `app`, `adapter`, `sqlx` |
| `app/` | `migration`, `port`, `error`, `crate::dsn` | `adapter`, `sqlx`, `std::fs`, `std::env` |
| `adapter/` | `migration`, `port`, `sqlx`, `tokio`, `std::fs` | `app` |
| `mod.rs` / `error.rs` | `core`/`std`; reexports da fachada | lógica própria, `sqlx`, `std::env` |
| `repo/*.rs` (fora `pg.rs`) | `repo::pg`, os tipos do próprio módulo e `crate::dsn` | montar SQL, `sqlx::query` |
| `repo/pg.rs` | `sqlx`, `tokio`, os tipos de `repo/` | regra de negócio, mensagem de erro de domínio |
| `transfer/save.rs` | `repo` (leitura e escrita C4) e `tokio` | SQL, `sqlx::query`; o crate não abre transação fora de `repo/pg.rs` |

A mesma regra vale para `provision`: `domain/` não conhece banco nem ambiente; `app/` não importa
`adapter/`; as duas portas são `Catalog` e `Script`. Entre módulos irmãos, só constante ou tipo
compartilhado (`crate::provision::MIGRATOR` e `crate::dsn::Dsn`).

## 3. Onde cada coisa mora
**Sem arquivo no repositório:** `provision/domain/spec.rs`, `provision/adapter/pg.rs` — caminho planejado (ou nome do legado citado como referência); nenhum desses arquivos está versionado hoje.

| Se você procura | Vá para |
|---|---|
| regra de versão, checksum ou parser da série | `migrate/migration/` |
| contrato de leitura de arquivo, ledger ou lock | `migrate/port/` |
| ordem de preflight, lock, prepare e execução | `migrate/app/runner.rs` |
| SQL e conexão do runner | `migrate/adapter/pg.rs` |
| leitura de sessão e personagem (`C4`) | `repo/sessions.rs`, `repo/characters.rs`; SQL em `repo/pg.rs` |
| fila de entrega e dreno | `repo/delivery.rs` |
| grant idempotente (item, ouro, nível) | `repo/grants.rs` |
| save em lote e flush de shutdown | `transfer/save.rs` |
| estado desejado dos papéis | `provision/domain/spec.rs` |
| leitura de `pg_roles` e aplicação de script | `provision/port/` e `provision/adapter/pg.rs` |
| tipo que atravessa o crate | `dsn.rs`, `error.rs` ou `model/` |

## 4. O que esta página não cobre

- **Conteúdo de cada arquivo:** as páginas de `src/` são as donas da API; aqui só há o mapa.
- **Contrato de `model` e `pool`:** ainda não existe; esses dois continuam planejados. O contrato de
  `repo` e `transfer` está nas páginas `src/repo/*.md` e `src/transfer/save.md`.
- **Build, features e dependências de Cargo:** esta página não decide pacote. O `Cargo.toml` do crate
  fixa `name = "wyd-db"`, `version = "0.0.0"`, `edition = "2021"`, `publish = false` e as dependências
  `sha2`, `sqlx` (`0.9.1`, `default-features = false`, features `runtime-tokio`, `tls-rustls` e `postgres`),
  `thiserror` e `tokio`, com `tempfile` apenas em `dev-dependencies` (`V`, 2026-12-01); `sqlx` fica
  confinado a `migrate/adapter/`, `provision/adapter/` e `repo/pg.rs` pela regra do §2. Features de `sqlx` além dessas três continuam **não
  decididas** e entram quando o módulo que as usar for implementado; `edition` e versão mínima de Rust
  são de `docs/guia-desenvolvedor/index.md` §2. Quem usa `psql` e quem usa `sqlx` em teste é de
  [`../guia-teste/index.md`](../guia-teste/index.md) §5.
- **Testes por arquivo:** o mapa de alvos é de [`../guia-teste/index.md`](../guia-teste/index.md).
