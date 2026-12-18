> Pergunta: "quais requisitos o `wyd-core` precisa cumprir na `0.1.0` e como saber que cada um está atendido?"
> Público: Desenvolvedor novo, produto e QA
> Dono: produto
> Base: `wyd-core-0.1.0.md` §1, §3, §6; `wyd-portal/docs/specs/requisitos.md` (molde, não conteúdo)
> Revisado em: 2026-12-16

**Estado:** proposto (2026-11-25). Requisitos derivados da abertura; catálogo completo na `0.1.0`, primeiro domínio: entrar na cena.

Requisito sem critério de aceitação é intenção. Numeração `RF-CORE-nnn` (funcional) e `RNF-CORE-nnn` (não funcional).

## Requisitos funcionais

### RF-CORE-001 — Avançar o tick determinístico
- **Entrada:** semente e passo de tempo.
- **Saída:** estado atualizado.
- **Aceitação:** mesma semente → mesma sequência; sem `sleep`.
- **Contrato:** `LCORE-01`.

### RF-CORE-002 — Manter entidades e componentes em memória
- **Entrada:** spawn/despawn/query.
- **Saída:** estado da entidade.
- **Aceitação:** CRUD e query por filtro; estado reconstruível.
- **Contrato:** `LCORE-02`.

### RF-CORE-003 — Resolver cena, mapa e colisão
- **Entrada:** posição e mapa.
- **Saída:** posição resultante.
- **Aceitação:** colisão respeitada; deslocamento vem do `wyd-sim`.
- **Contrato:** `LCORE-03`, `LSIM-01`.

### RF-CORE-004 — Aplicar combate sem duplicar fórmula
- **Entrada:** ataque com alvo.
- **Saída:** efeito aplicado + evento.
- **Aceitação:** fórmula do `sim`; sorteio no core; duplicação é defeito.
- **Prova:** `crates/wyd-core/src/combat/mod.rs` reexporta `wyd_sim::damage` e `wyd_sim::arithmetic`; `combat::tests::formula_reexportada_e_a_do_sim` cai quando a fixture do `sim` muda (`V`, 2026-12-05, `LCORE-05`).
- **Contrato:** `LCORE-03`.

### RF-CORE-005 — Decidir comportamento de IA
- **Entrada:** estado da entidade.
- **Saída:** decisão de alvo/momento.
- **Aceitação:** mudança de estado muda decisão.
- **Contrato:** `LCORE-03`.

### RF-CORE-006 — Persistir via porta sem SQL
- **Entrada:** `load_session`, `load_character`, `commit(UoW)`.
- **Saída:** snapshot ou receipt.
- **Aceitação:** sem `sqlx`/SQL no core; ausência é `None`; UoW atômica.
- **Contrato:** `LCORE-04`, C4.

### RF-CORE-007 — Classificar estado durável/memória
- **Entrada:** estado novo.
- **Saída:** classe (crítico/eventual/memória).
- **Aceitação:** dado novo entra na tabela antes do código; dúvida → durável crítico.
- **Contrato:** `LCORE-02`, C6.

### RF-CORE-008 — Publicar eventos internos
- **Entrada:** evento.
- **Saída:** entrega ordenada.
- **Aceitação:** ordem por conexão preservada.
- **Contrato:** `LPRT-12`.

## Requisitos não funcionais

| ID | Requisito | Critério verificável |
|---|---|---|
| RNF-CORE-001 | Determinismo do tick | mesma semente → mesma sequência |
| RNF-CORE-002 | Sem SQL no core | grep limpo |
| RNF-CORE-003 | Sem I/O no `wyd-sim` | grep limpo |
| RNF-CORE-004 | UoW atômica | teste de sistema |
| RNF-CORE-005 | Cobertura mínima de 85% por capacidade | verificação de cobertura |
| RNF-CORE-006 | Sem payload/PII em log | varredura de log |

*Página de planejamento. **`RF-CORE-001` e `RF-CORE-002` têm código desde 2026-12-02**
(`crates/wyd-core/src/tick`, `src/entities`, `src/scene`; testes verdes em
`crates/wyd-core/tests/unidade/tick.rs`). `RF-CORE-004` já tem a fórmula reexportada e provada; a `C4`
(2026-12-16) ligou eventos e relógio ao tick com adaptador em memória e deixou a persistência em
`Simulacao::checkpoint` explícito no release (`LCORE-02`), sem gravação por tick, com testes com
dublês e sem relógio real (`RF-CORE-008`). O contrato de sessão/personagem `CoreRepository`/`UnitOfWork` de `RF-CORE-006` foi implementado em
2026-12-16 em `modelo/sessao.rs`, `porta/core_repository.rs` e `aplicacao/sessao.rs`, com 15 testes de
dublê em `tests/unidade/sessao.rs` (ausência `None`, UoW atômica, pré-condição sem `commit`, gravação e
recusa de posição, idempotência e `CommitUncertain` com nova leitura sem reenvio, e a UoW única do
handoff `OpenSessionWithHandoff` com rollback e replay sem retry); o adaptador PostgreSQL
foi entregue no `wyd-db` em 2026-12-16 em `adaptador/postgres/core_repository/` (13 cenários PostgreSQL
no alvo `sistema` em 2026-12-17, incluindo o consumo atômico de `game.channel_handoff`). `RF-CORE-003` depende do catálogo de mapas e `RF-CORE-005` de regra de IA desta fatia.*
