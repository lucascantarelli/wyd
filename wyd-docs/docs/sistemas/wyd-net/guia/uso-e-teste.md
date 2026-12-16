> Pergunta: "como executo e testo o `wyd-net` hoje, e o que preciso provar quando o transporte existir?"
> Público: Desenvolvedor do `wyd-net`, QA e operação
> Dono: equipe do wyd-net

**Estado:** vigente (2026-12-15). F1–F4 implementadas e `N0`/`N1`/`N2` aplicadas (`reconnect`/`routing` removidos, integração ampliada e domínio puro sem Tokio). A seção 1 descreve o que roda hoje; as seções 2 e 4 descrevem o contrato e o que ainda depende de captura.

## 1. Rodar e testar hoje

```bash
cargo test --manifest-path crates/wyd-net/Cargo.toml --all-targets
cargo clippy --manifest-path crates/wyd-net/Cargo.toml --all-targets -- -D warnings
```

O crate tem 19 arquivos `.rs` em `src/`, 48 funções públicas, 2 alvos (`tests/integracao.rs` e
`tests/carga.rs`) e 36 testes verdes (23 lib, 12 integração, 1 carga). O transporte Tokio, a sessão
única, os limites, o backpressure, as métricas e a sonda existem; `reconnect`/`routing` saíram na `N0`,
a `N1` cobriu concorrência de sessão, timeout tipado, fila fechada, desligamento com EOF, taxa excedida
e quadro inválido, e a `N2` extraiu `modelo/` e `dominio/{sessao,taxa,pressao}` puros (sem Tokio), com
2 testes síncronos de sessão sem socket em `dominio/sessao.rs`. Não há listener ligado ao codec real. Os comandos rodam no workspace com
`cargo test -p wyd-net` e `cargo clippy -p wyd-net --all-targets -- -D warnings`.

## 2. O fluxo de uma conexão quando existir (`P`)

1. `transport` aceita o socket e associa a conexão a uma sessão.
2. `session` identifica a conta, impõe o build **7662** e recusa a segunda conexão da mesma conta.
3. `protocol_bridge` entrega o buffer ao codec do `wyd-protocol` e recebe `Frame` tipado.
4. O `wyd-server` roteia a mensagem tipada; `routing` saiu do net na `N0`.
5. O `wyd-core` recebe a mensagem tipada; nenhum offset cru atravessa.

Em erro, a classe vem do codec (`HeaderError`/`TransformError`/`PayloadError`) e a decisão — recuperar,
descartar ou fechar — é da conexão. `UnknownType` é logado ou descartado, e a conexão continua. As
garantias e os donos estão na [referência de contratos](../referencia/contratos.md) §1–§4.

## 3. Testar

| Alvo planejado | O que prova | Estado |
|---|---|---|
| unitários de `transport`, `dominio/sessao`, `dominio/taxa`, `dominio/pressao`, `error` | aceite, timeout, identidade, taxonomia e política pura sem socket | inline nos módulos (23 blocos em `src/`) |
| `tests/integracao.rs` | conexão real, sessão única concorrente, timeout, fila fechada, EOF, taxa e quadro inválido | existe (12 testes) |
| `tests/carga.rs` | concorrência, backpressure e overflow | existe |
| `tests/e2e/` | fio ponta a ponta com codec real | sem golden de captura real; o fluxo CPSock é coberto no `wyd-server` |
| `tests/propriedade/` | fuzz de buffer sem panic | não existe |

O que cada teste precisa provar (nove comportamentos, da ordem FIFO à recusa da segunda conexão) está na
§5 de `planejamento-0.1.0/wyd-net/docs/planos/reorganizacao-em-camadas.md`. Isolamento:
socket efêmero por teste, fixture por factory de bytes, timeout explícito em vez de `sleep`, nenhum estado
global e nenhum `#[ignore]` sem issue dona. Cobertura mínima de 85% por capacidade.

O job `esqueleto / wyd-net` do CI roda fmt, clippy e teste deste crate; a matriz `cobertura / wyd-net`
roda `cargo llvm-cov --all-targets` com piso de **85% de linha** (`--fail-under-lines 85`), como
`wyd-core`, `wyd-sim`, `wyd-bots` e `wyd-server`; `wyd-db` é informativo.

## 4. Medir limites (`LNET-01`)

O transporte existe; a janela de carga com o server no Compose e os bots em loopback ainda não foi
rodada. O valor medido entra no código e a `LNET-01` fecha com data e artefato. A política já está
fechada — balde por conexão, teto por IP, teto por shard, timeouts e recusa contada por motivo — e o
número **não** pode ser inventado nem herdado do referência.

## 5. O que ainda não dá para fazer

- **Conectar ao cliente:** o handshake real segue sem golden de captura (`LPRT-03`/`LPRT-06` fechadas como escopo/registro em 2026-12-16); o enquadramento local não é prova de fio.
- **Afirmar limite:** `LNET-01` bloqueada como medição; nenhuma página publica timeout, teto ou P99.
- **Rodar o fluxo ponta a ponta:** depende do codec real e da captura aceita; `wyd-core` tem comportamento, mas o fio não foi provado.
