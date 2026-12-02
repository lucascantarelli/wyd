# WYDDB-010 — provar cadeia de erro sem segredo

> Pergunta: "o que esta issue entrega e como sei que terminou?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-db`
> Base: `fases.md`; `wyd-db-1.0.0.md` §6.10; `D-7` aprovada em 2026-11-22
> Revisado em: 2026-11-22

**Estado:** aceito (2026-12-02)

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fase:** 2 — contratos e erros tipados


## Contexto

Erros encadeados são úteis, mas uma mensagem de conexão pode carregar a DSN inteira. O crate precisa de um teste que varra a saída de todas as variantes.

## Entregável

Adicionar teste de redação que percorre `MigrateError` e `ProvisionError`, incluindo `source`, e falha se a saída contiver senha, token, `postgres://` ou texto de SQL.

## DoD

- [x] Teste usa uma DSN fictícia com senha e confirma ausência do valor em `Display` e `Debug`.
- [x] Erro de SQL não inclui o `up`/`down` inteiro.
- [x] Nenhuma mensagem imprime PIN, hash ou token.
- [x] O teste roda sem banco e sem variável de ambiente.

## Fora de escopo

Não implementar logger, collector ou destino de log; isso é da fase 5.

## Risco

Um `#[derive(Debug)]` novo pode furar a redação; o teste precisa cobrir os tipos públicos.

## Depende de

WYDDB-005, WYDDB-008, WYDDB-009.

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `planejar-sistema` |
| `skills_complementares` | `writing-plans`, `auditar-planejamento` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-1.0.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Evidência ao fechar

Testes `nenhuma_saida_imprime_dsn_ou_sql` em `migrate/error.rs` e `provision/error.rs`, mais
`driver_message_redige_a_dsn` e `invalid_dsn_nao_repete_o_valor`; todos rodam em
`cargo test --manifest-path crates/wyd-db/Cargo.toml --lib` sem banco e sem variável de
ambiente (2026-12-02). `ConnectError::driver_message` redige a DSN na fronteira do adapter.
