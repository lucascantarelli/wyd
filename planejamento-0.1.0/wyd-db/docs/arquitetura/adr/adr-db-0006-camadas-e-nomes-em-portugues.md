# ADR-DB-0006 — Camadas e nomes em português no `wyd-db`

> Pergunta: "por que o crate passa a ter `migracao/` e `provisionamento/` em português, e como se prova que nada mudou de comportamento?"
> Público: Arquitetura e desenvolvimento do `wyd-db`
> Dono: equipe do `wyd-db`
> Base: [`convenções`](../../../../../wyd-docs/docs/sistemas/wyd-db/convencoes.md); [`mapa-do-crate`](../../../../../wyd-docs/docs/sistemas/wyd-db/guia-desenvolvedor/mapa-do-crate.md); [`proposta-reorganizacao-em-camadas.md`](../../planos/proposta-reorganizacao-em-camadas.md) §4; [`ADR-ADM-0003`](../../../../wyd-admin/docs/arquitetura/adr/adr-adm-0003-sql-administrativo-no-wyd-db.md)
> Revisado em: 2026-12-11

**Estado:** aceito (2026-12-11) — aprovado pelo dono em 2026-12-11.

**Implementação:** — (issue a abrir com o início de `W2`; decisão aceita, sem implementação iniciada)

**Cópia de leitura:** esta página reproduz a ADR publicada em [adr-db-0006-camadas-e-nomes-em-portugues.md](../../../../../wyd-docs/docs/sistemas/wyd-db/arquitetura/adr/adr-db-0006-camadas-e-nomes-em-portugues.md); o dono é a publicada, e mudança de decisão altera as duas na mesma entrega.

## Contexto

O crate já separa camadas: `migrate/` e `provision/` têm modelo puro, porta, aplicação e adaptador, e
[`mapa-do-crate`](../../../../../wyd-docs/docs/sistemas/wyd-db/guia-desenvolvedor/mapa-do-crate.md) §2 fixa a regra de dependência (`V`,
2026-12-11). O vocabulário, porém, está dividido: o crate tem `identidade.rs` e `dsn.rs` em português,
e `migrate/`, `provision/`, `repo/` e quase todos os tipos públicos em inglês.

Na mesma data, o dono escolheu `D2` = **A** para o `wyd-admin` — identificadores em português — e
`D6` = **B** para cá: renomear `migrate/` e `provision/` e a API pública correspondente. Sem esta
ADR, a decisão fica só na proposta e o crate continua com dois idiomas.

Custo medido (`V`, 2026-12-11): a renomeação toca 35 módulos, 36 páginas de planejamento, 129
citações na documentação publicada, 7 alvos de teste e os dois binários. Nenhuma dessas peças muda de
comportamento.

## Decisão

O `wyd-db` usa português nos nomes de módulo, camada, tipo, função e constante que ele mesmo define.
`migrate/` vira `migracao/`, com `serie/`, `porta/`, `aplicacao/` e `adaptador/`; `provision/` vira
`provisionamento/`, com `dominio/`, `porta/`, `aplicacao/` e `adaptador/`. O mapa completo de módulos e
símbolos está na
[`proposta-reorganizacao-em-camadas.md`](../../planos/proposta-reorganizacao-em-camadas.md)
§4.

Ficam **fora** da renomeação, por serem contrato de operação ou de banco: o texto SQL da série, os
nomes de papel (`wyd_owner`, `wyd_migrator`, …), os subcomandos do binário `wyd-db` e suas opções, as
variáveis de ambiente, o cabeçalho `-- migrate:up` e o nome da tabela `schema_migrations`. Sigla
consagrada não se traduz: `Sql` e `Dsn` continuam como estão.

## Consequências

- **Positivas:** um idioma só no crate; o nome do módulo diz o que ele faz; a árvore do `wyd-db` fica
  igual à do `wyd-admin`, o que reduz a troca de contexto entre os dois crates.
- **Negativas/custos:** a API pública quebra; 36 páginas viram `substituído`; 129 citações e dois
  binários precisam de atualização na mesma entrega; o diff é grande e exige revisão por pasta.
- **O que muda nos outros sistemas:** nenhum contrato de fio, schema ou operação muda. Só o `wyd-db`
  importa o caminho público hoje (`V`: `grep` em `crates/` encontra apenas os testes e os binários do
  próprio crate). O `wyd-admin` só passa a depender do crate por `ADR-ADM-0003`, depois desta decisão.

## Alternativas consideradas

| Alternativa | Por que não |
|---|---|
| A: manter tudo em inglês | deixa o crate com dois idiomas e contradiz `D2` = A, escolhido para o admin |
| B: renomear só as pastas e manter os tipos em inglês | cria o pior caso: `migracao/port/Version`, meio caminho que ninguém consegue citar de memória |
| C: renomear junto com a mudança de camadas do `repo/` | mistura rename mecânico com mudança de desenho; defeito novo se esconde no diff |

## Como verificar

| Prova | Comando |
|---|---|
| nenhum caminho antigo no crate | `grep -rn 'mod migrate\|mod provision' crates/wyd-db/src` sem resultado |
| nenhum símbolo antigo no crate | `grep -rn 'MigrateError\|ProvisionError\|AdvisoryLock\|Checksum' crates/wyd-db/src` sem resultado |
| comportamento igual | `cargo test --manifest-path crates/wyd-db/Cargo.toml --all-targets` verde, com o mesmo conjunto de testes de antes |
| série intacta | `git diff --stat -- 'crates/wyd-db/migrations'` vazio na entrega do rename |
| documentação sem caminho morto | `uv run --project wyd-ops wyd-ops gate check caminhos --root .` verde |
| páginas antigas apontam para a nova | cada página de `src/migrate/` e `src/provision/` com `**Estado:** substituído` e link |

## Referências

- Decisão: `D6` = B, respondida pelo dono em 2026-12-11.
- Proposta que detalha nomes e alternativas: `planejamento-0.1.0/wyd-db/docs/planos/proposta-reorganizacao-em-camadas.md` §4.
- ADR irmã: `ADR-ADM-0003` (SQL administrativo no `wyd-db`).
- Regra de dependência vigente: `wyd-docs/docs/sistemas/wyd-db/guia-desenvolvedor/mapa-do-crate.md` §2.
