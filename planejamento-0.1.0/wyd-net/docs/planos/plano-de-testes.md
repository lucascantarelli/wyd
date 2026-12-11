> Pergunta: "como o `wyd-net` prova o transporte sem inventar byte nem latência?"
> Público: QA e desenvolvedor do `wyd-net`
> Dono: equipe do wyd-net
> Base: `AGENTS.md` §8; `wyd-net-0.1.0.md` §6; `wyd-protocol/docs/planos/plano-de-testes.md` (molde, não conteúdo)
> Revisado em: 2026-11-25

**Estado:** proposto (2026-11-25). Nenhum teste escrito.

## Pirâmide e alvos

| Nível | Alvo | O que prova | Dado |
|---|---|---|---|
| Integração | `tests/integracao.rs` | conexão real, framing, limites, backpressure e métricas | socket em `127.0.0.1` |
| Carga | `tests/carga.rs` | P95 de 32 conexões de loopback abaixo do teto | socket local, teto de 2 s |
| Unitário, Contrato, Sistema, E2E, Propriedade | (n/a) | um assunto por nível; sem pasta | — |

Fechado em 2026-12-11: dois alvos. `carga` é alvo próprio porque mede tempo, não comportamento.

**Sem arquivo no repositório (medido em 2026-11-29):** nenhum dos alvos da tabela existe — `crates/wyd-net/tests/` está vazio e o `Cargo.toml` não declara `[[test]]`; nenhum alvo tem arquivo.

## O que cada teste precisa provar

1. **Nenhum byte afirmado sem prova:** toda afirmação de layout aponta para golden do `wyd-protocol` ou captura datada.
2. **Ordem por conexão preservada:** nenhuma reordenação de mensagens por conexão.
3. **Bytes crus não atravessam:** nenhum offset cru chega ao `wyd-core`.
4. **`UnknownType` não causa queda:** logado/descartado, conexão segue.
5. **Segunda conexão da mesma conta recusada:** `R6`/`D9`.
6. **Build fora do alvo recusado:** erro tipado no handshake.
7. **Overflow fecha a conexão:** com erro tipado.
8. **Timeout ocioso fecha:** com contador.
9. **Medição de limites:** valores entram só após primeira execução no CI efêmero (`LNET-01`).

## Isolamento

- Testes Rust com `cargo test`; socket efêmero por teste, sem estado compartilhado.
- Fixtures por factory de bytes; nenhum id mágico.
- Proibido `sleep` como sincronização; usar timeout explícito.
- Nenhum estado global entre testes; nenhum `#[ignore]` sem issue dona.
- Cobertura mínima de 85% por capacidade, não por linha.

## Comandos

```bash
cargo test -p wyd-net --all-targets
cargo llvm-cov -p wyd-net --fail-under-lines 85
```

## CI, cobertura e monitoramento

- **CI:** o job `esqueleto` de `.github/workflows/ci.yml` roda, para cada crate da matriz, `cargo fmt --check`, `clippy --all-targets -- -D warnings` e `cargo test --locked` (action `testes-rust`); o `cargo deny check` roda no job `audit e deny`.
- **Cobertura:** o alvo é 85% por capacidade, medido no gate do sistema; nenhum job mede cobertura deste crate — o job `coverage-db` cobre `wyd-db` com PostgreSQL 17 e piso de 85% de linha (desde 2026-12-07) e o `cobertura` cobre `wyd-launcher` com o mesmo piso (medido em 2026-11-29). Cobertura de linha não substitui os comportamentos listados acima; `#[ignore]` exige issue dona e prazo.
- **Monitoramento:** `/metrics` com conexões abertas, bytes por sentido, erros por classe, timeouts e recusas por motivo; log só de metadados. `LNET-01` continua aberta: nenhum limite ou P99 é afirmado antes da medição.
- **Critério verificável:** o comando de teste e o gate de documentação exit 0; nenhuma falha é mascarada por `| tail`, `--no-fail-fast` ou `SKIP` silencioso.

## Critério de saída da `0.1.0`

Todos os testes de transporte, sessão, contrato e backpressure verdes; `LNET-01` fechada com medição datada; nenhuma lacuna de prova aberta; nenhuma página de `transport/` reprovada. `LNET-01` permanece aberta até medição real.
