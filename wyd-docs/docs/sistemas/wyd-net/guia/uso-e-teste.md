> Pergunta: "como executo e testo o `wyd-net` hoje, e o que preciso provar quando o transporte existir?"
> Público: Desenvolvedor do `wyd-net`, QA e operação
> Dono: equipe do wyd-net
> Base: `crates/wyd-net/` (medido em 2026-12-04); `plano-de-testes.md`; `requisitos.md`; `lacunas.md`
> Revisado em: 2026-12-04

**Estado:** proposto (2026-11-30); **F1–F4 implementadas em 2026-12-04** (`V`, PR #335). A seção 1
descreve o que roda hoje; as seções 2 e 4 descrevem o contrato e o que ainda depende de captura.

## 1. Rodar e testar hoje (`V`, 2026-12-04)

```bash
cargo test --manifest-path crates/wyd-net/Cargo.toml --all-targets
cargo clippy --manifest-path crates/wyd-net/Cargo.toml --all-targets -- -D warnings
```

O crate tem 11 arquivos `.rs`, 41 funções públicas, 2 alvos (`tests/integracao.rs` e `tests/carga.rs`) e
25 blocos `#[test]`. O transporte Tokio, a sessão única, os limites, o backpressure, a reconexão e as
métricas existem; não há listener ligado ao codec real. Não há `Cargo.toml` de workspace na raiz; por
isso todo comando usa `--manifest-path` ou é rodado dentro de `crates/wyd-net/`.

## 2. O fluxo de uma conexão quando existir (`P`)

1. `transport` aceita o socket e associa a conexão a uma sessão.
2. `session` identifica a conta, impõe o build **7662** e recusa a segunda conexão da mesma conta.
3. `protocol_bridge` entrega o buffer ao codec do `wyd-protocol` e recebe `Frame` tipado.
4. `routing` despacha em FIFO por conexão, sem paralelismo.
5. `wyd-core` recebe a mensagem tipada; nenhum offset cru atravessa.

Em erro, a classe vem do codec (`HeaderError`/`TransformError`/`PayloadError`) e a decisão — recuperar,
descartar ou fechar — é da conexão. `UnknownType` é logado ou descartado, e a conexão continua. As
garantias e os donos estão na [referência de contratos](../referencia/contratos.md) §1–§4.

## 3. Testar

| Alvo planejado | O que prova | Estado |
|---|---|---|
| unitários de `transport`, `session`, `error` | aceite, timeout, identidade, taxonomia | inline nos módulos |
| `tests/integracao.rs` | conexão real, sessão única e revogação | existe |
| `tests/carga.rs` | concorrência, backpressure e overflow | existe |
| `tests/e2e/` | fio ponta a ponta com codec real | bloqueado por `LPRT-03` |
| `tests/propriedade/` | fuzz de buffer sem panic | não existe |

O que cada teste precisa provar (nove comportamentos, da ordem FIFO à recusa da segunda conexão) está em
`planejamento-1.0.0/wyd-net/docs/planos/plano-de-testes.md` §"O que cada teste precisa provar". Isolamento:
socket efêmero por teste, fixture por factory de bytes, timeout explícito em vez de `sleep`, nenhum estado
global e nenhum `#[ignore]` sem issue dona. Cobertura mínima de 85% por capacidade.

O job `esqueleto / wyd-net` do CI roda fmt, clippy e teste deste crate; a matriz `cobertura / wyd-net`
roda `cargo llvm-cov --all-targets` com piso de **85% de linha** (`--fail-under-lines 85`), como
`wyd-core`, `wyd-sim`, `wyd-bots` e `wyd-server`; `wyd-db` é informativo.

## 4. Medir limites (`LNET-01`)

Só depois de existir transporte e cenário de carga: a escada roda no CI efêmero, o valor medido entra no
código e a lacuna fecha com data e artefato. A política já está fechada — balde por conexão, teto por IP,
teto por shard, timeouts e recusa contada por motivo — e o número **não** pode ser inventado nem herdado do
legado.

## 5. O que ainda não dá para fazer

- **Conectar ao cliente:** o handshake real depende de `LPRT-03`/`LPRT-06`; o enquadramento local não é prova de fio.
- **Afirmar limite:** `LNET-01` bloqueada como medição; nenhuma página publica timeout, teto ou P99.
- **Rodar o fluxo ponta a ponta:** depende do codec real e da captura aceita; `wyd-core` tem comportamento, mas o fio não foi provado.
