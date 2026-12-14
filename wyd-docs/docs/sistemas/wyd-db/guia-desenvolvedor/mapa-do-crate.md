> Pergunta: "o que é cada pasta do crate e quem pode importar quem?"
> Público: Desenvolvedor novo e revisor de PR
> Dono: equipe do `wyd-db`
> Base: árvore medida em `crates/wyd-db/src/` (2026-12-14); `wyd-db-0.1.0.md` §6.16; `docs/planos/proposta-reorganizacao-em-camadas.md`
> Revisado em: 2026-12-14

**Estado:** aceito (2026-12-14). A árvore abaixo é a **real**: foi medida com `find crates/wyd-db/src -name '*.rs'`.
A página descrevia a árvore anterior à reorganização em camadas (`migrate/`, `provision/`, `porta/`,
`transfer/`), que não existe mais. Contagem por pasta: `adaptador` 60 arquivos, `migracao` 32,
`provisionamento` 13, `dominio` 10, `aplicacao` 5, `bin` 4, `modelo` 3, `pool` 3, `porta` 3, e as
raízes `lib.rs`, `erro.rs`, `dsn.rs` e `identidade.rs`.

## 1. Árvore comentada

```text
crates/wyd-db/src/
├── lib.rs                 SCHEMA_VERSION e reexports públicos
├── erro.rs                erro do crate
├── dsn.rs                 Dsn: parse, invariante e Debug redigido
├── identidade.rs          identidade de sessão e de conta
├── dominio/               regra pura, sem IO e sem driver
│   ├── canal.rs · carteira.rs · concessao.rs · conta.rs · economia.rs
│   └── entrega.rs · moderacao.rs · personagem.rs · sessao.rs
├── modelo/                tipos de pessoa, conta e personagem
├── pool/                  configuração e criação de conexão
├── porta/                 contratos de IO: mod.rs, portal.rs, unidade_de_trabalho.rs
├── aplicacao/             casos de uso
│   ├── entregar_fila.rs
│   └── salvar_personagem/ (mod, fila, tipos)
├── adaptador/
│   ├── mod.rs
│   └── postgres/          SQL e driver
│       ├── personagem/ · concessao/ · portal/ · conta.rs · economia.rs
│       ├── entrega.rs · idempotencia.rs · resumo.rs
│       └── gateway/       SQL dos agregados servidos ao `wyd-admin` e ao portal
│           ├── canal.rs · carteira.rs · entrega.rs · idempotencia.rs · personagem.rs · sessao.rs
│           ├── conta/ · conteudo/ · controle/ · economia/ · mercado/ · moderacao/
│           └── sessao_portal.rs · salvar_personagem/
├── migracao/              runner de migrations
│   ├── migration/         modelo puro: versão, checksum, SQL, arquivo, conjunto e plano
│   ├── port/              Source, Ledger, executor e lock
│   ├── app/               runner: preflight, lock, prepare, apply/down
│   └── adapter/           adaptador Postgres e fonte de arquivos
├── provisionamento/       papéis e estado de `public`
│   ├── domain/            papéis, observado e plano
│   ├── port/              catálogo e script
│   ├── app/               runner: render, plan, check, apply
│   └── adapter/           adaptador Postgres do provisionamento
└── bin/                   binário `wyd-db` e utilitários
```

## 2. Regra de dependência

| Camada | Pode importar | Não pode |
|---|---|---|
| `dominio/`, `modelo/` | `core`/`std`, tipos irmãos | `sqlx`, `PgPool`, `.begin(`, `.commit(`, `std::fs`, `std::env` |
| `porta/` | `dominio`, `modelo`, `std` | `sqlx`, driver, `adaptador` |
| `aplicacao/` | `dominio`, `porta`, `modelo`, `erro` | `adaptador`, `sqlx`, transação crua, `std::env` |
| `adaptador/` | `porta`, `dominio`, `modelo`, `sqlx`, `tokio` | `aplicacao` |
| `migracao/migration/` | `core`/`std` | `std::fs`, `std::env`, `port`, `app`, `adapter`, `sqlx` |
| `migracao/port/` | `migration`, `std` | `std::fs`, `std::env`, `app`, `adapter`, `sqlx` |
| `migracao/app/` | `migration`, `port`, `erro`, `dsn` | `adapter`, `sqlx`, `std::env` |
| `migracao/adapter/` | `migration`, `port`, `sqlx`, `tokio`, `std::fs` | `app` |
| `provisionamento/domain/` | `std` | banco, ambiente, `sqlx` |
| `provisionamento/app/` | `domain`, `port`, `erro` | `adapter`, `sqlx` |

A regra vale por guarda de teste: `dominio`, `porta` e `aplicacao` não podem conter `sqlx`, `PgPool`,
`PgConnection`, `.begin(` nem `.commit(` — `grep` medido em **0** em 2026-12-14, e a guarda
`dominio_porta_aplicacao_sem_sqlx` reprova a entrega que violar.

## 3. Onde cada coisa mora

| Se você procura | Vá para |
|---|---|
| regra de versão, checksum ou parser da série | `migracao/migration/` |
| contrato de leitura de arquivo, ledger ou lock | `migracao/port/` |
| ordem de preflight, lock, prepare e execução | `migracao/app/` |
| SQL e conexão do runner | `migracao/adapter/` |
| estado desejado dos papéis | `provisionamento/domain/` |
| leitura de `pg_roles` e aplicação de script | `provisionamento/port/` e `provisionamento/adapter/` |
| regra de conta, sessão, entrega, economia | `dominio/` |
| contrato de IO do portal e da unidade de trabalho | `porta/portal.rs` e `porta/unidade_de_trabalho.rs` |
| fila de entrega | `aplicacao/entregar_fila.rs` + `adaptador/postgres/entrega.rs` |
| save em lote, CAS e transação | `aplicacao/salvar_personagem/` + `adaptador/postgres/gateway/salvar_personagem/` |
| SQL lido pelo `wyd-admin` e pelo portal | `adaptador/postgres/gateway/` |
| tipo que atravessa o crate | `dsn.rs`, `erro.rs`, `identidade.rs` ou `modelo/` |

## 4. O que esta página não cobre

- **Conteúdo de cada arquivo:** a página do agregado em `planejamento-0.1.0/wyd-db/src/` e o plano
  `docs/planos/proposta-reorganizacao-em-camadas.md` são os donos do contrato; aqui só há o mapa.
- **Build, features e dependências de Cargo:** o `Cargo.toml` do crate é o dono. `sqlx` fica confinado a
  `adaptador/`, `migracao/adapter/` e `provisionamento/adapter/` pela regra do §2.
- **Testes por arquivo:** o mapa de alvos é de [`../guia-teste/index.md`](../guia-teste/index.md).
