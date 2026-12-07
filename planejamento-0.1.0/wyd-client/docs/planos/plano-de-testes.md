> Pergunta: "como o `wyd-client` prova captura, anonimização e golden sem inventar dado?"
> Público: QA e desenvolvedor do `wyd-client`
> Dono: equipe do wyd-client
> Base: `AGENTS.md` §8; `wyd-client-0.1.0.md` §6; `wyd-protocol/docs/planos/plano-de-testes.md` (molde, não conteúdo)
> Revisado em: 2026-11-25

**Estado:** proposto (2026-11-25). Nenhum teste escrito.

## Pirâmide e alvos

| Nível | Alvo | O que prova | Dado |
|---|---|---|---|
| Unitário | `build-identity`, `anonymization` | hash, remoção de PII | funções puras |
| Contrato | `tests/contrato/` | golden, ficha | captura datada |
| Integração | `tests/integracao/` | captura local | ambiente controlado |
| Sistema | (n/a) | — | — |
| E2E | `tests/e2e/` | fluxo do launcher/cliente | Playwright |
| Propriedade | `tests/propriedade/` | fuzz de manifesto | corpus gerado |

**Sem arquivo no repositório (medido em 2026-11-29):** `crates/wyd-client` não existe (o cliente é árvore local ignorada pelo git); todos os alvos da tabela são planejados — nenhum tem arquivo.

## O que cada teste precisa provar

1. **Build-alvo:** 7662 + SHA-256 medido; comparação entre builds não medida.
2. **Captura:** ambiente sintético; sem dado de jogador; interrupção se surgir dado real.
3. **Anonimização:** frame sem PII; varredura de log.
4. **Ficha:** data, build, cenário, operador, QA; segunda leitura por pessoa diferente.
5. **Golden:** origem datada; rejeição sem origem.
6. **IP/direitos:** distribuição congelada; nenhum conteúdo publicado sem autorização.
7. **Patch:** lista candidata; hash verificado.

## Isolamento

- Testes Rust com `cargo test`; ambiente controlado por teste.
- Fixtures por captura datada; nenhum id mágico.
- Proibido `sleep` como sincronização.
- Cobertura mínima de 85% por capacidade.

## Comandos

```bash
cargo test -p wyd-client --all-targets
cargo llvm-cov -p wyd-client --fail-under-lines 85
```

## CI, cobertura e monitoramento

- **CI:** não existe `crates/wyd-client` e nenhum job de `.github/workflows/ci.yml` compila o cliente (medido em 2026-11-29); quando o crate nascer, o `audit e deny` já o alcança, porque percorre `crates/*/Cargo.toml`.
- **Cobertura:** o alvo é 85% por capacidade, medido no gate do sistema; nenhum job mede a cobertura do cliente. Cobertura de linha não substitui os comportamentos listados acima; `#[ignore]` exige issue dona e prazo.
- **Monitoramento:** Contagem de arquivos, hash do inventário, resultado da captura e falha de integridade. Não há telemetria do jogador nem envio de conteúdo do cliente; a prova é o artefato de captura anonimizado.
- **Critério verificável:** o comando de teste e o gate de documentação exit 0; nenhuma falha é mascarada por `| tail`, `--no-fail-fast` ou `SKIP` silencioso.

## Critério de saída da `0.1.0`

Todos os testes de captura, anonimização e golden verdes; `LCLI-01` fechado; `LCLI-02` fechada em 2026-11-25 com teste de hash divergente no verificador do launcher; `LCLI-05` fechada por decisão de uso em 2026-12-04; `LCLI-03` aberta até a ficha assinada; nenhuma lacuna de prova aberta. `LCLI-04` fechada; implementação pendente. A1 autorizada.
