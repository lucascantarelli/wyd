> Pergunta: "o que o alvo `sistema_sessoes` prova sobre papel, fronteira e leitura por view?"
> Público: QA / testador
> Dono: equipe do `wyd-db`
> Base: `../specs/regras/capacidades.md` §5; `../specs/regras/sistema.md`; `../../docs/arquitetura/seguranca.md`; `../../plano-migrations.md` §7 (verificação `fronteira`)
> Revisado em: 2026-12-02

**Estado:** aceito (2026-11-24) — alvo implementado; **5/cenários verdes** no PG 17 em 2026-12-02,
com o alvo rodando em paralelo desde as factories de `WYDDB-033`.

**Quatro níveis de afirmação convivem aqui:**

- **`P`** — tudo o que a página diz sobre o alvo: `sistema_sessoes` está em `Cargo.toml` e em
  `tests/sistema/sistema_sessoes.rs`; os cinco cenários rodaram, em paralelo.
- **`H`** — dúvida aberta, dita e localizada em §6, com o dono que a fecha.
- **`V`** — o que foi medido nesta árvore em 2026-12-02, com o arquivo ao lado.
- **sem marca** — regra de projeto (`../../docs/convencoes.md`) e comportamento do PostgreSQL
  (`../../padrao-banco.md` §13).

**Alvo escrito:** `sistema_sessoes` — arquivo `crates/wyd-db/tests/sistema/sistema_sessoes.rs`, com
entrada `[[test]]` no `Cargo.toml` desde 2026-12-02; o nome do alvo é o de [../index.md](../index.md) §2.

Prova o que depende de **privilégio de papel**: portal não escreve em `game`, jogo não lê `portal.person`
direto, leitura cruzada só por view e auditoria sem `UPDATE`/`DELETE`. É o alvo que transforma o desenho
de `seguranca.md` em recusa observada.

## 1. Capacidades cobertas

| `CAP` | Capacidade | Cenário |
|---|---|---|
| `CAP-20` | portal recebe `permission denied` ao escrever em `game` (e o jogo ao ler `portal.person` direto) | `fronteira_por_papel` |
| `CAP-21` | leitura cruzada só por view; auditoria recusa `UPDATE`/`DELETE` | `leitura_por_view` |

## 2. Cenários

| Cenário | Entrada | Resultado esperado | Falha esperada |
|---|---|---|---|
| `fronteira_por_papel` | `SET LOCAL ROLE wyd_portal` → `INSERT` em `game.account`; `SET LOCAL ROLE wyd_game` → `SELECT` em `portal.person` | as duas operações recusadas com `42501` | `permission denied` ausente |
| `leitura_por_view` | `SET LOCAL ROLE wyd_portal` → `SELECT` em `game.v_live_session`; `SET LOCAL ROLE wyd_game` → `SELECT` em `portal.v_person_identity` | as duas recusadas com `42501` — a fronteira de 2026-11-21 (`0023_views.md` §8) não concede leitura cruzada | `permission denied` ausente |

| Cenário (cont.) | Entrada | Resultado esperado | Falha esperada |
|---|---|---|---|
| `auditoria_append_only` | `WYD_DB_URL_MIGRATOR` e `WYD_DB_URL_ADMIN` → `UPDATE`/`DELETE` em `ops.audit_log` | `UPDATE`/`DELETE` recusados | `permission denied` ou ausência de privilégio |
| `sessao_viva_unica_por_indice` | duas sessões vivas da mesma conta; depois a primeira é liberada | a segunda é recusada com `23505` (`ux_session_viva`) e, após a liberação, a vaga volta | segunda sessão aceita, ou view com duas linhas |
| `chaves_isoladas_em_paralelo` | quatro threads, cada uma com a própria `Chave`: pessoa, conta, personagem, sessão e concessão | cada chave enxerga só a própria conta e uma sessão viva; a `Limpeza` de cada uma apaga o que criou | linha de uma chave aparecendo na outra, ou limpeza que falha |

O dado dos cenários vem das factories de `../../tests/comum/factory.rs` — o cenário não escreve id
mágico e não serializa o alvo: `chaves_isoladas_em_paralelo` é a prova de que o paralelismo não contamina
(`WYDDB-033`).

A recusa é o **resultado esperado**, não um acidente do teste: quem espera sucesso é o cenário do papel
que tem o privilégio, e ele existe em `sistema_pg` (`CAP-09`). **Medido em 2026-12-02:** as duas views
existem (a de identidade expõe exatamente `person_id`, `role` e `status`) e `UPDATE`/`DELETE` em
`ops.audit_log` recebem `42501` para `wyd_game`, `wyd_portal` e `wyd_admin`.

## 3. Pré-requisito de ambiente

| Item | Regra |
|---|---|
| banco | PostgreSQL 17 descartável, provisionado e com a série aplicada |
| papéis | os **seis** de `../../docs/arquitetura/seguranca.md` §"Papéis do banco" — `wyd_owner`, `wyd_migrator`, `wyd_game`, `wyd_portal`, `wyd_admin`, `wyd_read` — existem; `provision apply` os cria ou ajusta (`../../docs/arquitetura/implantacao.md` §1, passo 2). Sem eles o cenário falha dizendo qual falta |
| DSN | a do superusuário de teste (`WYD_DB_TEST_DSN`/`WYD_DB_TEST_URL`); o papel testado entra por `SET LOCAL ROLE`, que só exige que o papel exista — os seis papéis do container são `NOLOGIN` |
| view | a de leitura cruzada existe em `0023_views.md`, aplicada sem `GRANT` novo |
| auditoria | `ops.audit_log` de `0002_ops_audit.md` com os privilégios do provisionamento e de `0026_admin_grants.md` |

## 4. Como interpretar a falha

- **`permission denied` onde se esperava sucesso:** `GRANT` faltando — defeito do provisionamento ou de
  `0026_admin_grants.md`.
- **Sucesso onde se esperava recusa:** privilégio a mais; é falha de segurança, não de teste.
- **View inexistente:** `0023_views.md` não aplicada, ou o nome mudou sem atualizar a página da view.
- **`UPDATE` na auditoria aceito:** privilégio de escrita sobrando — o cenário falha mesmo que o banco
  "esteja funcionando".

## 5. Tempo esperado

**Medido em 2026-12-02:** testes em **3,43 s** no container `wyd-repo-pg` (PostgreSQL 17), já em
paralelo e com a limpeza por chave no fim de cada um.

## 6. Dúvidas abertas

| Dúvida | O que a resolve | Dono |
|---|---|---|
| quem concede o privilégio de auditoria: o provisionamento ou `0026_admin_grants.md`? | **Respondida em 2026-12-02:** `0026_admin_grants.md` dá ao admin só `INSERT` e `SELECT (id)`; `UPDATE`/`DELETE` são recusados a todos os papéis de aplicação, e o cenário prova a recusa sem revogar nada | autor do alvo |
| qual coluna a view de leitura cruzada expõe? | **Respondida em 2026-12-02:** `portal.v_person_identity` expõe `person_id`, `role` e `status`; o cenário confere a lista em `information_schema.columns` | `0023_views.md` |

## 7. O que este alvo não prova

- **Que a escrita legítima funciona:** `sistema_pg` (`CAP-09`–`CAP-19` e `CAP-24`–`CAP-39`).
- **Forma da série e catálogo:** `contrato_migrations` e `contrato_catalogo`.
- **Anti-skip:** `sistema_stack_caps`.
- **Segredo em log:** é regra de código e de `../../docs/guia-administrador/configuracao.md` §4, não de
  teste de banco.
