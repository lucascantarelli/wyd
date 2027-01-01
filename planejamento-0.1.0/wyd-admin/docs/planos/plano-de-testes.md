> Pergunta: "como o `wyd-admin` prova que escreve certo, não duplica e falha sem gravar?"
> Público: QA e desenvolvedor do `wyd-admin`
> Dono: equipe do wyd-admin
> Base: `AGENTS.md` §8; [contrato C4](../../../../wyd-docs/docs/sistemas/wyd-admin/arquitetura/contrato-c4.md); [ações](../specs/acoes.md); [componentes](../../../../wyd-docs/docs/sistemas/wyd-admin/arquitetura/componentes.md)
> Revisado em: 2026-12-19

**Estado:** proposto (2026-11-21); alvo de custódia acrescentado em 2026-11-22; `tests/sistema/custodia.rs` implementado em 2026-12-01; alvo de canal (`tests/sistema/canais.rs`) implementado em 2026-12-01; alvo de imposto e preço (`tests/sistema/economia.rs`) implementado em 2026-12-01; alvo de kick e broadcast (`tests/sistema/kick_broadcast.rs`) implementado em 2026-12-01; alvo de auditoria (`tests/sistema/auditoria.rs`) e job de cobertura (`coverage-admin`) implementados em 2026-12-01; testes do transporte HTTP (`servidor/testes.rs`, 7) acrescentados em 2026-12-18, o da escrita dentro do prazo total e os seis de bordas de leitura em 2026-12-19 (14 em `servidor/testes.rs`) e os dois de teto de conexões e constantes em `servidor/testes/conexoes.rs` (16 no total); a guarda de prazos SQL do caminho `pg` entrou em `tests/qualidade/guardas.rs` em 2026-12-19 (4 testes de guarda) e o alvo `sistema` passou 97/97 em PostgreSQL 17 descartável no mesmo dia.

## Pirâmide e alvos
**Medido em 2026-12-13:** os assuntos PostgreSQL moram num alvo só — `tests/sistema.rs`, com
`#[path] mod` e sem `[[test]]` no `Cargo.toml`: `auditoria`, `canais`, `carteira`, `conta`, `conteudo`,
`custodia`, `economia`, `kick_broadcast`, `moderacao`, `papel`, `portal`, `processo` e `sessao_portal`.
A feature `pg` continua no manifesto; a exigência dela mora em cada assunto
(`#![cfg(feature = "pg")]`). A lib tem testes próprios. `tests/contrato/*` cobre envelope,
autenticação, idempotência, ações e leitura; `tests/sistema/papel.rs` cobre `401`, `403` e o `GRANT`
real do `wyd_admin`.

**Guarda de arquitetura (P6):** `tests/qualidade/guardas.rs` prova por nome de módulo que `src/` não referencia
`sqlx::` diretamente, que `src/dominio/` não importa IO, reprova módulos acima de 300 linhas e confere
os literais `SET LOCAL statement_timeout = '2s'` e `SET LOCAL lock_timeout = '1500ms'` de
`wyd-db` contra `PRAZO_TRANSACAO`, `PRAZO_CONTROLE` e `wyd_db::porta::conteudo::PRAZO`, inclusive
no caminho `pg`. O alvo é independente da feature `pg` e roda sem banco.

O CI
executa `integracao_pg`, `custodia`, `canais`, `economia`, `kick_broadcast` e `auditoria` na matriz
`pg` do workflow `ci.yml`.

| Nível | Alvo | O que prova | Dado |
|---|---|---|---|
| Unitário | `http`, `auth`, `idempotencia` | validação, papel, hash canônico, mapeamento de erro; em `http/servidor/testes.rs` e `http/servidor/testes/conexoes.rs`, limites de 16 KiB/2 MiB, `Content-Length` inválido/conflitante/overflow, cabeçalho e corpo truncados, prazo total de 5 s incluindo a escrita, respostas 400/408/413/504, escrita bloqueada que fecha em timeout, teto de 32 conexões simultâneas com a excedente aguardando vaga e conferência por constante dos prazos/limites documentados | funções puras, dublês e streams em memória, sem banco |
| Guarda | `tests/qualidade/guardas.rs` | arquitetura em camadas (`sqlx::` fora de `src/`, IO fora de `dominio/`, teto de 300 linhas) e literais SQL de prazo do caminho `pg` (`statement_timeout` 2 s, `lock_timeout` 1500 ms) contra as constantes documentadas | leitura dos fontes, sem banco |
| Contrato | `tests/contrato.rs` | cada rota devolve o envelope e o status de §3/§4 | banco efêmero por teste |
| Integração | `tests/acoes.rs` | escrita, ledger, auditoria e rollback | banco efêmero + fixture de conta/canal |
| Integração | `tests/idempotencia.rs` | replay, conflito, duas requisições simultâneas | banco efêmero |
| Integração | `tests/sistema/custodia.rs` (implementado) | item sai de `character_item` e entra em `market_escrow` na mesma transação; mochila cheia devolve `409` sem perda; as quatro rotas recusam estado inválido | banco efêmero + fixture de personagem com item; item devolvido ao espaço liberado |
| Integração | `tests/sistema/canais.rs` (implementado) | `PUT /channels/{g}/{c}` grava capacidade, manutenção, papel e `enabled` com auditoria; canal 0/faixa inválida é `422` sem transação; canal ausente é `404`; replay não duplica auditoria; rollback desfaz o `UPDATE` | banco efêmero + fixture de canal 0 e canal jogável; nenhuma linha nova em `server_channel` |
| Integração | `tests/sistema/economia.rs` (implementado; forma global do preço pendente da `0040` e do ajuste de código) | `PUT /cities/{code}/tax` e `PUT /items/{item_index}/price` gravam e auditam na mesma transação; faixa/preço inválido é `422` sem transação; cidade ou item fora do catálogo é `404`; linha ausente com `expected_* = 0/0` faz `INSERT` e audita `before = null`; `expected_*` divergente é `409`; replay não duplica auditoria; concorrência produz um `200` e um `409`; rollback desfaz a escrita | banco efêmero + fixture de cidade e item do catálogo; cada teste parte sem linha em `game.city` ou `game.item_price` |
| Integração | `tests/sistema/kick_broadcast.rs` (implementado) | kick sem ack/timeout não grava `released_at`, auditoria nem chave; `200` grava liberação e audita; sessão ausente é `404`, já liberada é `409`; broadcast audita sem tabela de jogo; replay não reenvia; concorrência da mesma chave executa uma vez; chaves diferentes deixam uma vencer | banco efêmero + fixture de conta, dois canais e sessão; dublê de `CanalControle` para ack, falha e timeout |
| Integração | `tests/sistema/auditoria.rs` (implementado) | resposta de moderação, carteira, canal, imposto e preço liga `audit_id` à linha de `ops.audit_log`, com ação/alvo fechados; replay reusa o mesmo `audit_id` sem segunda linha; erro de contrato não grava; concorrência da mesma chave grava uma auditoria | banco efêmero + fixture de conta/carteira, canal, cidade e item; nenhuma migration nova |
| Sistema | `tests/sistema/papel.rs` | `401`/`403` no processo real e `GRANT` do papel | banco efêmero com o papel de `LAC-ADM-01` |
| E2E | portal (Playwright) | tela → BFF → admin → banco | fora deste sistema; contrato coberto aqui |

E2E do admin é Rust, coerente com `AGENTS.md` §8: quem tem navegador é o portal.

## O que cada teste precisa provar

1. **Nenhuma escrita sem validação:** corpo inválido não chega ao banco (contador de transações).
2. **Nenhuma escrita duplicada:** duas chamadas com a mesma chave produzem uma linha em
   `account_ledger` e um evento em `audit_log`.
3. **Nenhuma escrita parcial:** rollback forçado deixa carteira e ledger no estado anterior e sem
   linha de auditoria.
4. **Nenhuma escrita com papel errado:** `wyd_admin` sem `INSERT` falha com `503`/`500` tipado, nunca
   com sucesso.
5. **Concorrência:** dois ajustes simultâneos com o mesmo `expected_coin` — um `200`, um `409`.
6. **Timeout não é sucesso:** dublê do `wyd-server` que não responde gera `504` e sessão intacta.

## Isolamento

- A série completa de migrations é aplicada no PostgreSQL 17 do CI; cada cenário limpa as fixtures que
  usa (`TRUNCATE … RESTART IDENTITY CASCADE`) em vez de depender de ordem ou de id mágico.
- Fixtures por factory: conta com carteira, canal, cidade e item; nenhum id mágico.
- Proibido `sleep` como sincronização; concorrência usa duas chamadas concorrentes contra a mesma linha.
- Nenhum `SKIP` silencioso: falta de `WYD_ADMIN_TEST_URL`/`WYD_DB_URL_ADMIN` reprova o alvo.

## Comandos

```bash
cargo test --manifest-path crates/wyd-admin/Cargo.toml --lib
cargo test --manifest-path crates/wyd-admin/Cargo.toml --features pg --test sistema -- --test-threads=1
cargo llvm-cov --manifest-path crates/wyd-admin/Cargo.toml --features pg --all-targets --fail-under-lines 85
```

Os sete assuntos viram um alvo só (`V`, 2026-12-11): `tests/sistema.rs` declara os sete com
`#[path] mod` e o `Cargo.toml` não tem `[[test]]`. Para rodar um assunto, o nome do módulo é o
filtro: `--test sistema custodia`, `--test sistema canais`, e assim por diante. A feature `pg`
continua no manifesto; a exigência dela mora em cada assunto (`#![cfg(feature = "pg")]`).

O alvo de 85% vem de `estrategia-de-testes.md` §6 e é medido na verificação do sistema; cobertura de linha não
substitui os seis comportamentos acima. Medido em 2026-12-01 com os alvos PostgreSQL: **87,78% de
linha** (5.495 linhas).

## CI, cobertura e monitoramento

- **CI:** o job `esqueleto` de `.github/workflows/ci.yml` roda, para cada crate da matriz, `cargo fmt --check`, `clippy --all-targets -- -D warnings` e `cargo test --locked` (action `testes-rust`); o `cargo deny check` roda no job `audit e deny`.
- **Cobertura:** o alvo é 85% por capacidade, medido na verificação do sistema; o job `coverage-admin` de `.github/workflows/ci.yml` sobe PostgreSQL 17, aplica a série e roda `cargo llvm-cov --features pg --all-targets --fail-under-lines 85`, publicando resumo e LCOV. O job `coverage-db` cobre `wyd-db` com PostgreSQL 17 e piso de 85% de linha desde 2026-12-07, e o `cobertura` cobre `wyd-launcher` com o mesmo piso (medido em 2026-11-29). Cobertura de linha não substitui os comportamentos listados acima; `#[ignore]` exige issue dona e prazo.
- **Monitoramento:** Log estruturado por ação com `trace_id`, contadores por rota/status e latência por ação. O painel do `wyd-ops` alerta em `5xx`, `504` e falha de escrita; o limiar numérico é medido no ambiente efêmero e não é inventado aqui.
- **Critério verificável:** o comando de teste e a verificação de documentação exit 0; nenhuma falha é mascarada por `| tail`, `--no-fail-fast` ou `SKIP` silencioso.

## Critério de saída da `0.1.0`

Todos os testes de contrato, ação, idempotência e papel verdes; nenhum `#[ignore]` sem issue dona; os
comandos acima exit 0. `kick` e `broadcast` entram no critério com o dublê do controle e com um
servidor HTTP local no teste unitário do cliente, porque o elo foi decidido em 2026-11-22
(`../arquitetura/autenticacao-e-controle.md` §3) e o endpoint real é obrigação do plano do
`wyd-server`.
