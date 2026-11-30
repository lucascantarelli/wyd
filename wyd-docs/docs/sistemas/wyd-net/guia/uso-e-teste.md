> Pergunta: "como executo e testo o `wyd-net` hoje, e o que preciso provar quando o transporte existir?"
> Público: Desenvolvedor do `wyd-net`, QA e operação
> Dono: equipe do wyd-net
> Base: `crates/wyd-net/` (medido em 2026-11-30); `plano-de-testes.md`; `requisitos.md`; `lacunas.md`
> Revisado em: 2026-11-30

**Estado:** proposto (2026-11-30). O crate é esqueleto: a seção 1 descreve o que roda hoje; as demais
descrevem o contrato e o processo, não comportamento medido.

## 1. Rodar e testar hoje (`V`, 2026-11-30)

```bash
cargo test --manifest-path crates/wyd-net/Cargo.toml --all-targets
cargo clippy --manifest-path crates/wyd-net/Cargo.toml --all-targets -- -D warnings
```

O crate tem 10 arquivos `.rs` (nove módulos e `lib`), **0 funções públicas** e **0 testes**: a pasta
`tests/` não existe e o `Cargo.toml` não declara `[[test]]`. Não há binário, listener nem cenário de carga —
não existe nada para conectar. Não há `Cargo.toml` de workspace na raiz; por isso todo comando usa
`--manifest-path` ou é rodado dentro de `crates/wyd-net/`.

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
| unitários de `transport`, `session`, `error` | aceite, timeout, identidade, taxonomia | 0 arquivos |
| `tests/contrato/` | contrato com `wyd-protocol` e `wyd-core` | 0 arquivos |
| `tests/integracao/` | conexão real, buffer parcial, timeout | 0 arquivos |
| `tests/sistema/` | portas falsas, backpressure, overflow | 0 arquivos |
| `tests/e2e/` | fio ponta a ponta com codec real | 0 arquivos |
| `tests/propriedade/` | fuzz de buffer sem panic | 0 arquivos |

O que cada teste precisa provar (nove comportamentos, da ordem FIFO à recusa da segunda conexão) está em
`planejamento-1.0.0/wyd-net/docs/planos/plano-de-testes.md` §"O que cada teste precisa provar". Isolamento:
socket efêmero por teste, fixture por factory de bytes, timeout explícito em vez de `sleep`, nenhum estado
global e nenhum `#[ignore]` sem issue dona. Cobertura mínima de 85% por capacidade.

O job `esqueleto` do CI roda fmt, clippy e teste deste crate; a matriz de `cobertura` cobre só `wyd-db` e
`wyd-launcher`, então nenhum job mede cobertura aqui.

## 4. Medir limites (`LNET-01`)

Só depois de existir transporte e cenário de carga: a escada roda no CI efêmero, o valor medido entra no
código e a lacuna fecha com data e artefato. A política já está fechada — balde por conexão, teto por IP,
teto por shard, timeouts e recusa contada por motivo — e o número **não** pode ser inventado nem herdado do
legado.

## 5. O que ainda não dá para fazer

- **Conectar:** não há listener, sessão nem transporte; nenhum byte é aceito.
- **Afirmar limite:** `LNET-01` bloqueada como medição; nenhuma página publica timeout, teto ou P99.
- **Medir cobertura:** nenhum job cobre este crate.
- **Rodar o fluxo ponta a ponta:** depende de `wyd-core` e do codec real, ambos ainda sem comportamento.
