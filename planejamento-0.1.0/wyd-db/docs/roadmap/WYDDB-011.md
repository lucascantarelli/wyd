# WYDDB-011 — implementar Source e FsSource

> Pergunta: "o que esta issue entrega e como sei que terminou?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-db`
> Base: `fases.md`; `wyd-db-0.1.0.md` §6.10; `D-7` aprovada em 2026-11-22
> Revisado em: 2026-11-22

**Estado:** aceito (2026-12-02)

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fase:** 3 — decomposição de portas e separação de SQL


## Contexto

O runner não deve importar `std::fs`; a leitura da série precisa entrar por uma porta que entregue arquivos carregados e possa ser falsificada.

## Entregável

Implementar `port/source.rs` (`Source`, `LoadedFile`) e `adapter/fs.rs` (`FsSource`), com leitura de diretório sem parser de SQL no adapter.

## DoD

- [x] `FsSource` entrega os arquivos em ordem de versão e não monta SQL.
- [x] `FakeSource` no teste devolve a mesma forma e permite testar erro de leitura.
- [x] `app/` não menciona `std::fs`; `rg` confirma.
- [x] Teste cobre diretório ausente/ilegível como `SourceError`, não `MigrateError` genérico.

## Fora de escopo

Não escrever parser, checksum ou transação; a issue é a porta e o adapter de leitura.

## Risco

Um adapter que ordena por nome pode divergir do `MigrationSet`; a ordenação final é do modelo puro.

## Depende de

WYDDB-002, WYDDB-006.

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `planejar-sistema` |
| `skills_complementares` | `writing-plans`, `auditar-planejamento` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Evidência ao fechar

`FsSource` (`crates/wyd-db/src/migrate/adapter/fs.rs`) ordena por nome de arquivo e não monta SQL;
testes `loads_only_sql_and_does_not_recurse`, `missing_dir_and_file_are_environment_errors` e
`non_utf8_is_read_error` (2026-12-02). O dublê `StaticSource` fica em `migrate/app/runner.rs` e
`grep -rn 'std::fs' crates/wyd-db/src/migrate/app crates/wyd-db/src/provision/app` não devolve nada.
