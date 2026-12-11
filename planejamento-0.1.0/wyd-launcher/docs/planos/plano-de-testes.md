> Pergunta: "como o `wyd-launcher` prova manifesto, assinatura e patch sem inventar byte?"
> Público: QA e desenvolvedor do `wyd-launcher`
> Dono: equipe do wyd-launcher
> Base: `AGENTS.md` §8; `wyd-launcher-0.1.0.md` §6; `wyd-protocol/docs/planos/plano-de-testes.md` (molde, não conteúdo)
> Revisado em: 2026-11-27

**Estado:** proposto (2026-11-25).

**Suíte:** implementada em 2026-12-03, sem `#[ignore]`; cobertura 89,70% de linha.

## Pirâmide e alvos

| Nível | Alvo | O que prova | Dado |
|---|---|---|---|
| Unitário | `tests/unidade.rs` | canonização RFC 8785, ciclo de assinatura em memória e decodificação `.wyt` | funções puras |
| Contrato | `tests/contrato.rs` | manifesto, assinatura, `serverlist.bin` dourado e schema publicado | JSON, `.sig`, `.bin` e schema versionados |
| Integração | `tests/integracao.rs` | patch em disco, download por HTTP local, assinador como processo e roundtrip do `serverlist` | arquivos temporários, socket local, processo |
| Sistema | (n/a) | — | — |
| E2E | (n/a) | app nativo | — |
| Propriedade | (planejado) | fuzz de manifesto | corpus gerado |

**Medido em 2026-12-11 (`cargo nextest run -p wyd-launcher`):** **3 alvos**, descobertos pelo Cargo
em `tests/<alvo>.rs` e sem `[[test]]` no manifesto; o assunto de cada um entra por `#[path] mod`.

| Alvo | Assuntos | Testes |
|---|---|---:|
| `unidade` | `rfc8785`, `ciclo-assinatura`, `wyt` | 10 |
| `contrato` | `schema`, `serverlist_golden`, `assinatura`, `manifesto` | 23 |
| `integracao` | `atualizacao`, `assinador`, `patch`, `serverlist_integracao` | 23 |

Os testes dos alvos mais os 67 de `src/` dão **testes e **0** `#[ignore]`. Antes eram 12
arquivos soltos, 14 binários e testes: o `patch_1_0_0.rs` saiu em 2026-12-11, com a decisão do
§5.4 de `ajustes-devops.md`, e levou os seus testes. Nenhum comportamento planejado ficou sem
alvo; a pasta `tests/propriedade/` continua só planejada, e o domínio `antiskip` do gate reprova
`#[ignore]`.

`tests/fixtures/serverlist/golden-7662.bin` (7040 B) é a **fixture dourada** do `serverlist.bin`: gerada por `deprecated/tools/client/serverlist.mjs` a partir de `tests/fixtures/serverlist/servers.txt`, com endereços de teste próprios e nenhum conteúdo do cliente, e verificada por `tests/contrato/serverlist_golden.rs` no CI. Ela dá um oráculo independente do encoder Rust sem versionar a árvore ignorada `wyd-client/files/`, que a `LCLI-05` mantém fora da distribuição. Para regerar: `node deprecated/tools/client/serverlist.mjs --in crates/wyd-launcher/tests/fixtures/serverlist/servers.txt --out crates/wyd-launcher/tests/fixtures/serverlist/golden-7662.bin`.

A paridade com os arquivos reais do cliente 7662 — inclusive os `.wyt` de `wyd-client/files/client/`, arte do cliente em megabytes — é a ferramenta `cargo run --example paridade_cliente`, não um teste `#[ignore]`: ela falha nomeando o caminho quando o cliente está ausente. Copiar arquivos do cliente para `tests/` não é opção: a `LCLI-05` congela a distribuição e só dados e peças próprias entram no repositório. O domínio `antiskip` do gate reprova `#[ignore]` em qualquer crate.

## O que cada teste precisa provar

1. **Manifesto:** JSON canônico; hash por arquivo; divergência reprova.
2. **Assinatura:** Ed25519 verificada antes de aplicar; chave errada reprova.
3. **Patch:** arquivo divergente não inicia; patch aplicado só com assinatura válida.
4. **Integridade:** arquivo ok/divergente/ausente classificado.
5. **Canais:** canal fora do ar oculto; cache local.
6. **Sem segredo no binário:** varredura de binário.
7. **Updater:** update disponível/indisponível.

## Isolamento

- Testes Rust com `cargo test`; arquivos temporários por teste.
- Fixtures por arquivo JSON versionado.
- Proibido `sleep` como sincronização.
- Cobertura mínima de 85% por capacidade.

## Fixtures byte-exatas

As fixtures vivem em `crates/wyd-launcher/tests/fixtures/` e são **byte-exatas**: o teste compara
bytes, não texto. `assinatura/manifest.json.sig` é a assinatura Ed25519 em hexadecimal sobre a forma
canônica RFC 8785 de `assinatura/manifest.json`, `chave-publica.hex` e `chave-errada.hex` são chaves
em hexadecimal, e `dados/tabela.bin` é a tabela cujo hash e tamanho o manifesto declara. Um `\n` a
mais no fim de qualquer uma delas muda o valor lido e reprova o teste sem que nenhuma linha de código
mude.

`dados/tabela.bin` não tem byte NUL, então o git não a reconhece como binária e `text=auto` a
trataria como texto. Por isso a exclusão é explícita, em dois lugares, e as duas precisam continuar
existindo:

- `.gitattributes`: `crates/wyd-launcher/tests/fixtures/** -text` impede a conversão de fim de linha
  no checkout.
- `.pre-commit-config.yaml`: `trailing-whitespace` e `end-of-file-fixer` excluem o mesmo caminho.

Não remova a exclusão nem “formate” a fixture: o valor esperado vem dos bytes. Fixture nova nasce da
geração com a chave de teste e é conferida pelo hash, não de edição manual.

## Comandos

```bash
cargo test --manifest-path crates/wyd-launcher/Cargo.toml --locked --all-targets
# Mesmo comando do job `coverage` do CI, que falha abaixo de 85% de linha.
cargo llvm-cov --manifest-path crates/wyd-launcher/Cargo.toml --fail-under-lines 85
```

## CI, cobertura e monitoramento

- **CI:** o job `clippy+unit` de `.github/workflows/ci.yml` roda `cargo fmt --manifest-path crates/wyd-launcher/Cargo.toml -- --check`, `cargo clippy --manifest-path crates/wyd-launcher/Cargo.toml --all-targets -- -D warnings` e `cargo test --manifest-path crates/wyd-launcher/Cargo.toml --locked --all-targets` em `ubuntu-latest`; `cargo deny` cobre o crate no job `audit e deny` do mesmo workflow. O núcleo é Rust puro (sem Tauri nem `cfg(windows)`), então fmt, clippy e teste rodam em Linux; só o empacotamento NSIS do instalador, quando existir, exige Windows.
- **Cobertura:** `cargo llvm-cov --fail-under-lines 85` é o piso, aplicado pelo job `cobertura` do `ci.yml` em `ubuntu-latest` desde 2026-11-27; medição de 2026-12-03: 89,70% de linha (981 linhas, 101 não cobertas). A cobertura de linha não substitui os comportamentos listados acima e `#[ignore]` exige issue dona e prazo. `wyd-db` passou a ter piso bloqueante no job `coverage-db` desde 2026-12-07 (`D-02 = B` executada).
- **Monitoramento:** Resultado da verificação de manifesto, hash divergente, falha de assinatura e update aplicado. Log local sem token nem conteúdo do jogador; não há telemetria remota por desenho.
- **Critério verificável:** o comando de teste e o gate de documentação exit 0; nenhuma falha é mascarada por `| tail`, `--no-fail-fast` ou `SKIP` silencioso.

## Critério de saída da `0.1.0`

Todos os testes de manifesto, assinatura, patch e integridade verdes; `LLCH-01`–`LLCH-04` implementados; nenhuma lacuna de prova aberta. `LLCH-01`–`LLCH-04` fechadas; implementação pendente.
