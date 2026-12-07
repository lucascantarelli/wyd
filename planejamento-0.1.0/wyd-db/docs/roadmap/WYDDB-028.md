# WYDDB-028 — testar contrato da série

> Pergunta: "o que esta issue entrega e como sei que terminou?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-db`
> Base: `fases.md`; `wyd-db-0.1.0.md` §6.10; `D-7` aprovada em 2026-11-22
> Revisado em: 2026-11-22

**Estado:** aceito (2026-12-02)

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fase:** 6 — testes de lacuna e harness


## Contexto

O contrato da série precisa reprovar buraco, `down` incompleto, FK para o futuro, seed fora de ordem, constraint anônima e tipo proibido, sem abrir conexão.

## Entregável

Criar o alvo `contrato_migrations` com fixture boa e ruim, lendo a série como texto e apontando arquivo/linha do defeito.

## DoD

- [x] Fixture boa passa; cada uma das sete invariantes tem uma fixture ruim que falha.
- [x] O teste não abre conexão nem usa `sqlx`.
- [x] A mensagem de falha nomeia o arquivo e a regra.
- [x] O alvo é declarado no `Cargo.toml` e roda com `cargo test -p wyd-db --test contrato_migrations`.

## Fora de escopo

Não implementar o parser de catálogo, não rodar contra PG e não substituir o teste de sistema.

## Risco

O leitor atual não entende schema qualificado; a fixture deve cobrir o caso que o parser novo precisa suportar.

## Depende de

WYDDB-027.

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `planejar-sistema` |
| `skills_complementares` | `writing-plans` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Evidência ao fechar

`V` **`cargo test -p wyd-db --test contrato_migrations`: 9 passed; 0 failed** (2026-12-02), sem abrir
conexão e sem `sqlx`. A fixture boa passa em `serie_valida_passa_nos_sete_invariantes`; cada invariante
tem caso ruim nomeado: `cap01_furo_reprova`, `cap02_down_incompleto_reprova`,
`cap03_fk_futura_reprova`, `cap04_seed_antes_da_tabela_reprova`,
`cap05_seed_em_arquivo_de_ddl_reprova`, `cap06_constraint_anonima_reprova` e
`cap07_tipo_proibido_reprova`. `Defeito` em `tests/contrato/contrato_migrations.rs` carrega arquivo e
linha, e o alvo está em `Cargo.toml` (`[[test]] name = "contrato_migrations"`).
