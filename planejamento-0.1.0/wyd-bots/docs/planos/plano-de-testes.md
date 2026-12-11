> Pergunta: "como o `wyd-bots` prova cenário, carga e relatório sem inventar número?"
> Público: QA e desenvolvedor do `wyd-bots`
> Dono: equipe do wyd-bots
> Base: `AGENTS.md` §8; `wyd-bots-0.1.0.md` §6; `wyd-protocol/docs/planos/plano-de-testes.md` (molde, não conteúdo)
> Revisado em: 2026-11-25

**Estado:** proposto (2026-11-25). Nenhum teste escrito.

## Pirâmide e alvos

| Nível | Alvo | O que prova | Dado |
|---|---|---|---|
| Contrato | `tests/contrato.rs` | config, relatório e executor pela API pública | frames sintéticos |
| Sistema | `tests/sistema.rs` | QA, carga e convivência contra listener local | socket em `127.0.0.1` |
| Unitário, Integração, E2E, Propriedade | (n/a) | cada nível tem um assunto só; não há pasta | — |

Fechado em 2026-12-11: dois alvos, um assunto cada. O nome do arquivo é o nível, porque não existe
segundo assunto para justificar a pasta.

**Sem arquivo no repositório (medido em 2026-11-29):** nenhum dos alvos da tabela existe — `crates/wyd-bots/tests/` está vazio e o `Cargo.toml` não declara `[[test]]`; nenhum alvo tem arquivo.

## O que cada teste precisa provar

1. **QA de fio:** cenário de login + entrada na cena com critério de sucesso.
2. **Carga:** P50/P99, sucesso, recusas em degraus; saturação = primeiro degrau com recusa ou P99 sem retorno.
3. **Coexistência:** presença estável.
4. **Isolamento:** ambiente descartável por execução; sem estado global.
5. **Relatório:** log + captura por execução falha; sem segredo de jogador.
6. **Sem `sleep`:** sincronização por timeout explícito.
7. **Limiar congelado:** valor medido com data; cenário exploratório até lá.

## Isolamento

- Testes Rust com `cargo test`; ambiente efêmero por cenário.
- Seed declarativo em `crates/wyd-db/seeds/dev.sql` (planejado).
- Proibido `sleep` como sincronização.
- Cobertura mínima de 85% por capacidade.

## Comandos

```bash
cargo test -p wyd-bots --all-targets
cargo llvm-cov -p wyd-bots --fail-under-lines 85
```

## CI, cobertura e monitoramento

- **CI:** o job `esqueleto` de `.github/workflows/ci.yml` roda, para cada crate da matriz, `cargo fmt --check`, `clippy --all-targets -- -D warnings` e `cargo test --locked` (action `testes-rust`); o `cargo deny check` roda no job `audit e deny`.
- **Cobertura:** o alvo é 85% por capacidade, medido no gate do sistema; nenhum job mede cobertura deste crate — o job `coverage-db` cobre `wyd-db` com PostgreSQL 17 e piso de 85% de linha (desde 2026-12-07) e o `cobertura` cobre `wyd-launcher` com o mesmo piso (medido em 2026-11-29). Cobertura de linha não substitui os comportamentos listados acima; `#[ignore]` exige issue dona e prazo.
- **Monitoramento:** Conexões simultâneas, duração da execução, taxa de sucesso por cenário, P50/P99 e CPU/RSS do runner. `LBOT-03` continua aberta: nenhum limiar é declarado antes da primeira medição; a execução só entra no CI depois de o cenário existir.
- **Critério verificável:** o comando de teste e o gate de documentação exit 0; nenhuma falha é mascarada por `| tail`, `--no-fail-fast` ou `SKIP` silencioso.

## Critério de saída da `0.1.0`

Todos os testes de cenário, carga e relatório verdes; `LBOT-01`/`LBOT-02`/`LBOT-04` implementados; `LBOT-03` aberta até medição; nenhuma lacuna de prova aberta. `LBOT-03` segue aberta como medição.
