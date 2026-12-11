# ADM-09 — auditoria, log e cobertura

> Pergunta: "o que a issue ADM-09 entrega, do que depende e como sei que terminou?"
> Público: desenvolvimento, QA e revisor
> Dono: equipe do `wyd-admin`
> Base: `docs/roadmap/roadmap.md`; `docs/arquitetura/contrato-c4.md`; `docs/specs/requisitos.md`; `docs/planos/plano-de-testes.md`
> Revisado em: 2026-12-01

**Estado:** aceito (2026-12-01)

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fase:** P2
**Prioridade:** alta

## Contexto

A fatia `ADM-09` do `wyd-admin` entrega auditoria, log e cobertura e serve ao contrato C4 e aos requisitos de
`docs/specs/requisitos.md`. O `wyd-admin` é o único escritor em `game` em nome do portal; esta issue não
abre uma segunda escrita nem uma rota fora do contrato.

## Entregável

Auditoria, log estruturado e gate de 85%.

## DoD

- [x] Toda ação tem `audit_id`; log sem PII; `cargo llvm-cov … --fail-under-lines 85` exit 0.
- [x] `make gate-fast` verde no ciclo curto e `make gate` verde no PR.

## Execução (2026-12-01)

- **Log estruturado:** `src/observabilidade.rs` define `Evento` com `event`, `service`, `trace_id`,
  `action`, `route`, `outcome` (`success`/`replay`/`error`), `status` e `audit_id`. O tipo não aceita
  corpo, nota, mensagem, token nem cabeçalho; `audit_id` é extraído do JSON já produzido pela ação.
  Cada ação reconhecida emite **uma linha JSON** no `stdout`; `/health` e `/ready` não geram evento.
- **Rota única:** `http/mod.rs` reconhece a rota antes da autenticação, guarda ação fechada e
  rota-modelo na mesma tabela que decide o papel mínimo (moderator para moderação, kick e broadcast;
  admin para as demais) e só então delega ao handler. Caminho fora da tabela preserva `404`/`405` e
  autenticação de admin como antes. A consulta `GET /actions/{key}` entra como `admin.action.read`.
- **Sem PII:** a nota do kick deixou de ser impressa em `http/controle.rs`; ela continua opcional no
  corpo e é validada, mas não vai para o banco nem para o log. Texto livre é canal de PII; a trilha da
  ação fica em `ops.audit_log`, cujo detalhe já é fechado por ação. Não houve migration nem `GRANT`
  novo: `ops.audit_log` e os privilégios existentes bastam.
- **Auditoria ponta a ponta:** os alvos existentes já comparavam `audit_id`/`action` por ação;
  `tests/sistema/auditoria.rs` acrescenta a prova transversal de resposta ↔ linha de `ops.audit_log` ↔ replay
  sem segunda linha, para moderação, carteira, canal, imposto e preço, e repete a barreira de
  concorrência da mesma chave. Kick/broadcast e custódia continuam provados em seus alvos.
- **Cobertura:** o job `coverage-admin` do `ci.yml` sobe PostgreSQL 17, aplica a série, roda
  `cargo llvm-cov --features pg --all-targets --fail-under-lines 85` e publica resumo/LCOV. Medido em
  2026-12-01: **87,78% de linha** (5.507 linhas, 673 sem cobertura); `observabilidade.rs` tem 100%.
- **Testes:** `cargo test --lib` → **verde**; `--test sistema integracao_pg` → **verde**;
  `--test sistema custodia` → **verde**; `--test sistema canais` → **verde**; `--test sistema economia` → **16
  passed**; `--test sistema kick_broadcast` → **verde**; `--test sistema auditoria` → **verde**.
- **Documentação:** `lib.rs`, `Cargo.toml`, `acoes.md` §4, C4 §4.4, plano de testes, guia, rotas e o
  roadmap descrevem o estado atual. A #262 recebeu o que ficou para a revisão documental da fase.

## Fora de escopo

O fora de escopo da `0.1.0` está em `docs/roadmap/roadmap.md` §Fora de escopo; esta issue não
acrescenta item. Tela, fila durável, escrita em `portal` e regra de jogo continuam fora.

## Depende de

`ADM-04`–`ADM-07`.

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
