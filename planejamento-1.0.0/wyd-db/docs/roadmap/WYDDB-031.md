# WYDDB-031 — testar fronteira de papéis e views

> Pergunta: "o que esta issue entrega e como sei que terminou?"
> Público: Desenvolvedor, QA e revisor
> Dono: equipe do `wyd-db`
> Base: `fases.md`; `wyd-db-1.0.0.md` §6.10; `D-7` aprovada em 2026-11-22
> Revisado em: 2026-11-22

**Estado:** aceito (2026-12-02) — alvo implementado, 4/4 verdes no PG 17

**Gate de verificação:** comandos do `## DoD` desta página + `make gate` na raiz; o PR só fecha com os dois verdes.

**Fase:** 6 — testes de lacuna e harness


## Contexto

A fronteira de escrita é uma garantia do banco; se o teste só olhar o código, um `GRANT` errado passa e o portal escreve em `game`.

## Entregável

Criar `sistema_sessoes` para provar `permission denied` por papel, leitura cruzada só por view e isolamento de sessão.

## DoD

- [x] Portal não escreve em `game`; jogo não lê `portal.person` cru.
- [x] As duas views recusam leitura cruzada (`42501`), conforme a decisão de fronteira de 2026-11-21 (`0029_views.md` §8) — a issue previa “recorte esperado”, mas a decisão mais recente não concede `GRANT` às views; o cenário prova a recusa.
- [x] Sessão única é arbitrada pelo índice, não por `SELECT` prévio.
- [x] O teste falha se um `GRANT` for ampliado.

## Fora de escopo

Não definir RLS, política de senha ou `pg_hba.conf`; são do provisionamento/ambiente.

## Risco

Um banco de teste com superusuário mascara a fronteira; o alvo precisa conectar com cada papel.
**Resolvido em 2026-12-02:** a conexão é de superusuário de teste, mas cada passo roda com
`SET LOCAL ROLE` dentro de transação — o PostgreSQL aplica o privilégio do papel real, e os seis papéis do
container são `NOLOGIN`.

## Depende de

WYDDB-015, WYDDB-030.

## Skills

| Campo | Valor |
|---|---|
| `skill_principal` | `planejar-sistema` |
| `skills_complementares` | `writing-plans`, `auditar-planejamento` |

A lista fechada e a distinção entre skill em disco e cloud estão em
`planejamento-1.0.0/wyd-ops/docs/planos/template-de-issue.md` §3.

**Dono do valor:** esta página. O roadmap cita o link para este bloco e não repete o nome da skill.

## Evidência ao fechar

Saída do alvo com as DSNs de papel e banco descartável.

**Registrado em 2026-12-02:** `cargo test --test sistema_sessoes`, 4/4 verdes em 2,34 s contra o container
`wyd-repo-pg` (PG 17): `fronteira_por_papel`, `leitura_por_view`, `auditoria_append_only` e
`sessao_viva_unica_por_indice`.
