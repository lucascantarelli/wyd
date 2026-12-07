# ADM-04 — moderação de conta

> Pergunta: "o que a issue ADM-04 entrega, do que depende e como sei que terminou?"
> Público: desenvolvimento, QA e revisor
> Dono: equipe do `wyd-admin`
> Base: `docs/roadmap/roadmap.md`; `docs/arquitetura/contrato-c4.md`; `docs/specs/requisitos.md`; `docs/planos/plano-de-testes.md`
> Revisado em: 2026-11-26

**Estado:** aceito (2026-12-01)

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fase:** P1
**Prioridade:** alta

## Contexto

A fatia `ADM-04` do `wyd-admin` entrega moderação de conta e serve ao contrato C4 e aos requisitos de
`docs/specs/requisitos.md`. O `wyd-admin` é o único escritor em `game` em nome do portal; esta issue não
abre uma segunda escrita nem uma rota fora do contrato.

## Entregável

`POST /accounts/{id}/moderation`.

## DoD

- [ ] Teste de integração bloqueia/desbloqueia e confere `blocked_at`, `blocked_by` e `audit_log`.
- [ ] `make gate-fast` verde no ciclo curto e `make gate` verde no PR.

## Execução e pendência de banco (2026-12-01)

**Entregue sem banco:** a rota `POST /accounts/{id}/moderation` tem validação de corpo, conferência otimista (`expected_blocked`), regra de motivo (1–500 caracteres, não vazio ao bloquear), estado `blocked_at`/`blocked_by` com histórico preservado no desbloqueio, auditoria e idempotência. O papel mínimo `moderator` foi acrescentado ao `auth` (hierarquia `Admin > Moderator > Member`, `RN-ADM-001`) e `X-Staff-Person-Id` passou a ser exigido na rota (`RN-ADM-002`).

**Diverge do DoD no nível de dado:** o teste de integração com banco efêmero de `game.account_moderation` + `ops.audit_log` **não roda** porque o módulo `banco` não existe. A cobertura equivalente desta entrega é em memória (`RepositorioModeracao`), cobrindo bloquear/desbloquear, `blocked_at`, `blocked_by`, histórico, auditoria, `409`/`422`/`404`, `428` e replay. A escrita transacional real continua **pendente de banco** e está marcada como tal no código; nenhum teste afirma rollback ou durabilidade que não existe.

**Camada de banco entregue (2026-12-01):** a conexão, a transação de 2 s (com `lock_timeout` de 1,5 s), o papel `wyd_admin` e a persistência em `ops.idempotency_record` foram implementados na issue #260, conforme o plano aceito em [`docs/planos/banco.md`](../planos/banco.md). A rota é servida pelo binário de produção (`http::avaliar_com_banco`/`servir_com_banco`) e a integração com PG 17 cobre os 13 cenários, incluindo reinício do processo, rollback forçado de auditoria e `42501`.

## Fora de escopo

O fora de escopo da `0.1.0` está em `docs/roadmap/roadmap.md` §Fora de escopo; esta issue não
acrescenta item. Tela, fila durável, escrita em `portal` e regra de jogo continuam fora.

## Depende de

`ADM-03`, `LAC-ADM-01`.

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `writing-plans` |
| `skills_complementares` | `planejar-sistema`, `auditar-planejamento` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-0.1.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Evidência ao fechar

Saída dos comandos do DoD, diff dos arquivos alterados e `make gate` verde no PR.
