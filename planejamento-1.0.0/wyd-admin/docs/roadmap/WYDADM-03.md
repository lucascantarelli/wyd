# ADM-03 — idempotência, replay e consulta de ação

> Pergunta: "o que a issue ADM-03 entrega, do que depende e como sei que terminou?"
> Público: desenvolvimento, QA e revisor
> Dono: equipe do `wyd-admin`
> Base: `docs/roadmap/roadmap.md`; `docs/arquitetura/contrato-c4.md`; `docs/specs/requisitos.md`; `docs/planos/plano-de-testes.md`
> Revisado em: 2026-11-26

**Estado:** aceito (2026-12-01)

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fase:** P0
**Prioridade:** alta

## Contexto

A fatia `ADM-03` do `wyd-admin` entrega idempotência, replay e consulta de ação e serve ao contrato C4 e aos requisitos de
`docs/specs/requisitos.md`. O `wyd-admin` é o único escritor em `game` em nome do portal; esta issue não
abre uma segunda escrita nem uma rota fora do contrato.

## Entregável

Registro de idempotência, replay e `GET /actions/{key}`.

## DoD

- [ ] Duas chamadas com a mesma chave = **1** linha em `account_ledger`; corpo diferente = `409`; consulta devolve o corpo gravado.
- [ ] `make gate-fast` verde no ciclo curto e `make gate` verde no PR.

## Decisão de dependências (2026-12-01)

**Decidido nesta execução:** o hash e o parser JSON da `ADM-03` usam crates auditados, não código escrito à mão.

| Escolha | Versão | Por quê |
|---|---|---|
| `sha2` | `0.11` (resolve `0.11.3` no lock) | SHA-256 auditado; a mesma linha `0.11` já é usada em `crates/wyd-db` (`V`, 2026-12-01) |
| `serde_json` com `float_roundtrip` | `1.0.154` | leitura de JSON e de número com round-trip; a mesma versão e feature já são usadas em `crates/wyd-launcher` (`V`, 2026-12-01) |

- **Por que não manter à mão:** SHA-256 e parser JSON são superfície de segurança; a implementação manual da `ADM-03` não cobria todos os casos do `serde_json` (chave repetida, escape `\u`, número com ponto flutuante) e não tinha auditoria externa. `cargo audit`/`cargo deny` já cobrem a árvore de dependências no CI (`V`, 2026-11-26).
- **O que continua próprio:** só a canonicalização do contrato (ordenação das chaves de objeto e ausência de espaço), que roda sobre `serde_json::Value`; não há SHA-256 nem parser JSON escritos no crate.
- **Vetores de teste mantidos:** o SHA-256 de `""` e de `"abc"` e a igualdade de `hash_canonico` para `{"b":1,"a":2}` e `{"a":2,"b":1}` continuam no módulo `idempotencia`.
- **Custo:** `wyd-admin` deixa de ser um crate sem dependências e passa a compartilhar `sha2`/`serde_json` com `wyd-db`/`wyd-launcher`; não entra família nova de crate e `unsafe_code = "forbid"` continua.
- **Reversão:** voltar ao crate sem dependências exige decisão nova; o contrato e os vetores de teste não mudam.

## Fora de escopo

O fora de escopo da `1.0.0` está em `docs/roadmap/roadmap.md` §Fora de escopo; esta issue não
acrescenta item. Tela, fila durável, escrita em `portal` e regra de jogo continuam fora.

## Depende de

schema pronto (`0033`); nada bloqueia.

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `writing-plans` |
| `skills_complementares` | `planejar-sistema`, `auditar-planejamento` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-1.0.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Evidência ao fechar

Saída dos comandos do DoD, diff dos arquivos alterados e `make gate` verde no PR.
