# ADR-OPS-0001 — Workspace Cargo único, toolchain e versões

> Pergunta: "qual decisão estrutural esta ADR registra e como verificá-la?"
> Público: Arquitetura e desenvolvimento
> Dono: `wyd-ops` (com aprovação do dono do produto)
> Base: `dossie-d-05.md`; `plano-migracao-d-05.md`; `docs/arquitetura/adr/index.md`; `auditoria-de-organizacao.md` §3; `AGENTS.md` §5 e §8
> Revisado em: 2026-11-25; medido em 2026-12-04

**Estado:** aceito (2026-11-25) e **executado em 2026-12-04**. A decisão D-05 = A foi aprovada pelo dono do produto em 2026-11-25 e o workspace entrou no mesmo dia da entrega do launcher. **Medição de 2026-12-04:** `test -f Cargo.toml` na raiz devolve verdadeiro, `find crates wyd-client/tools -name Cargo.lock` não devolve nada e `cargo metadata --no-deps` lista **11** pacotes (10 em `crates/` + a CLI `wyd-captura`). O `ci.yml` deixou de usar `--manifest-path` por crate: `fmt`, `clippy+unit`, `cobertura` e os alvos PostgreSQL usam `-p <pacote>`, e `audit`/`deny` leem o único lock da raiz.

**Implementação:** [#418](https://github.com/lucascantarelli/wyd/issues/418)

## Contexto

Quando esta decisão foi tomada, o repositório tinha **9** diretórios em `crates/`, mas só **1** `Cargo.toml` real (`crates/wyd-db`) e **8** diretórios com `.gitkeep`. Não havia `Cargo.toml` de workspace nem `Cargo.lock` na raiz; `rust-toolchain.toml` e `Makefile` foram criados depois como fachada de toolchain/comandos, sem workspace Cargo. O então `code.yml` (hoje `ci.yml`) usava **6** comandos `--manifest-path crates/wyd-db/Cargo.toml`, e o job de segurança escolhia o primeiro manifesto/lock com `find ... -print -quit` — hoje o `analise` percorre todos os locks de `crates/*`. Duas imagens externas (`python:3.15-slim`, `postgres:17`) e três tags GHCR não estão fixadas por digest.

Sem workspace, o segundo crate repetiria lock, toolchain e configuração; com vários locks, o `security` poderia auditar apenas o primeiro. A decisão foi tomada com a árvore nesse estado (`V`, 2026-11-25).

## Decisão

Adotar **um workspace Cargo único na raiz**, com membros explícitos, **um** `Cargo.lock`, `rust-toolchain.toml` com canal exato, `Makefile` com alvos únicos, ações por SHA e imagens por digest.

## Consequências

- Positivas: um único lock/toolchain; o segundo crate nasce sem repetir configuração; o `security` deixa de escolher um lock arbitrário; comandos locais e de CI convergem.
- Negativas/custos: criar workspace, mover/gerar o lock, criar toolchain e Makefile, atualizar os comandos `--manifest-path` do crate, resolver digests de **2** imagens externas.
- O que muda nos outros sistemas: todos os crates Rust passam a usar o workspace; `wyd-db` continua o único membro real até outro crate ganhar manifesto. O gate de documentação não é afetado, porque é Python e não lê Cargo.

## Alternativas consideradas

| Alternativa | Por que não |
|---|---|
| B — crates independentes | pode chegar a **9** locks; o `security` audita só o primeiro; cada crate pode divergir em toolchain. |
| C — híbrido | comando local pode não provar o mesmo que o CI; a dívida de versões permanece parcial. |

## Como verificar

```bash
cargo metadata --no-deps --format-version 1
test -f Cargo.toml && test -f Cargo.lock && test -f rust-toolchain.toml && test -f Makefile
find crates wyd-client/tools -name Cargo.lock   # não deve imprimir nada
docker compose --profile gate run --rm gate
```

A decisão está em vigor: os comandos acima passam, o `ci.yml` usa `-p <pacote>` e um único lock, e o gate de layout exige `Cargo.toml`/`Cargo.lock` na raiz em vez de um lock por crate (`V`, 2026-12-04).

## Execução e consequências medidas (2026-12-04)

| O que | Antes | Depois |
|---|---|---|
| Manifestos Cargo | 11 soltos, cada um com sua versão | 1 workspace + 11 membros herdando `version.workspace` |
| `Cargo.lock` | 11 | 1 |
| Versão das dependências | repetida por crate, podendo divergir | `[workspace.dependencies]` na raiz |
| `cargo-deny`/`cargo-audit` | um manifesto/lock por vez | um grafo |
| Dependabot | 3 entradas Cargo | 1 entrada na raiz |

O crate `crates/wyd-ops-signer` foi **removido em 2026-12-04** junto: era um segundo lock e um segundo manifesto só para duplicar a canonização do launcher. A janela Tauri (`crates/wyd-launcher-ui`) entrou como membro, mas fica fora de `default-members` porque só compila no Windows; o job `launcher /` a constrói em `windows-latest`.

## Referências

- Issue: não criada.
- Lacuna fechada: D-05 (decisão de foco, não lacuna de sistema).
- Achado da auditoria: `wyd-ops/auditoria-de-organizacao.md` §3.
- Seção de especificação: `wyd-0.1.0.md` §8.7.
- Documentos donos: `dossie-d-05.md`; `plano-migracao-d-05.md`; `docs/prioridade-do-projeto.md` §0.1.
