# WYDDB-033 — criar fixtures e factories isoladas

> Pergunta: "o que esta issue entrega e como sei que terminou?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-db`
> Base: `fases.md`; `wyd-db-1.0.0.md` §6.10; `D-7` aprovada em 2026-11-22
> Revisado em: 2026-12-02

**Estado:** aceito (2026-12-02) — factories em `tests/comum/factory.rs`, limpeza por chave e paralelismo
provados no PG 17; o inventário real está em `../../tests/fixtures-e-factories.md`.

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fase:** 6 — testes de lacuna e harness


## Contexto

Sem factory, cada teste inventa id e dado; sem limpeza por chave, o paralelismo contamina o resultado.

## Entregável

Criar `tests/common/` com factory por agregado, fixture de conteúdo, limpeza por chave e proibição de estado global; documentar o inventário.

**Onde ficou:** o harness já morava em `tests/comum/` (não existe `common/`), e é lá que as factories
entraram — `crates/wyd-db/tests/comum/factory.rs`. O nome da pasta é o do repositório, não o do
planejamento original: `tests/index.md` §1 é a página que declara a árvore.

## DoD

- [x] Nenhum teste usa id mágico; a factory devolve o identificador.
- [x] Cada teste limpa o que criou e pode rodar em paralelo.
- [x] Fixture de conteúdo tem versão própria e dado fictício.
- [x] `tests/fixtures-e-factories.md` lista o inventário real.

## Fora de escopo

Não criar conta de produção, não usar PII real e não definir catálogo de contas (depende de `M19`).

## Risco

Uma factory que compartilha estado global economiza linha e cria flaky; o teste de paralelismo deve pegar.

## Depende de

WYDDB-030.

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `escrever-infra` |
| `skills_complementares` | `writing-plans` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-1.0.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Evidência ao fechar

**Medido em 2026-12-02** no PostgreSQL 17.12 do container `wyd-repo-pg`
(`WYD_DB_TEST_DSN=postgres://postgres:test@127.0.0.1:55437/wyd`):

```text
$ cargo test --manifest-path crates/wyd-db/Cargo.toml --test sistema_sessoes
running 5 tests
test fronteira_por_papel ... ok
test auditoria_append_only ... ok
test sessao_viva_unica_por_indice ... ok
test leitura_por_view ... ok
test chaves_isoladas_em_paralelo ... ok
test result: ok. 5 passed; 0 failed; finished in 3.43s
```

Os cinco cenários rodam **em paralelo** — o `Mutex` que serializava o alvo foi removido — e
`chaves_isoladas_em_paralelo` cria quatro chaves em threads concorrentes, confere que cada uma enxerga
só a própria conta/sessão e apaga a própria chave. A página de inventário real é
`../../tests/fixtures-e-factories.md` §1.
