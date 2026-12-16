> Pergunta: "quais unidades de código o `wyd-net` tem, qual é a API de cada uma e o que ela não pode violar?"
> Público: Desenvolvedor do `wyd-net`
> Dono: equipe do wyd-net

**Estado:** implementado em 2026-12-15 (`N0`/`N1`/`N2` aplicadas: `reconnect`/`routing` removidos, integração de concorrência, timeout, desligamento, fila, taxa e quadro e domínio puro sem Tokio; `LNET-01` aberta).

## `modelo`

- **Responsabilidade:** tipos de valor sem IO (`N2`).
- **API:** `ContaId`, `SessaoId` (`modelo/identidade.rs`); `MAX_QUADRO`, `MAX_BLOCO` (`modelo/limite.rs`).
- **Invariantes:** não abre socket nem importa Tokio; limites são constantes nomeadas.
- **Depende de:** nenhum.
- **Testes:** cobertos pelos testes de sessão, quadro e transporte.
- **Risco:** baixo.

## `dominio`

- **Responsabilidade:** política pura de sessão, taxa e pressão (`N2`).
- **API:** `dominio::sessao::{Registro, Sessao, Estado}`; `dominio::taxa::{LimiteTaxa, ConexoesPorIp}`; `dominio::pressao::FilaSaida`.
- **Invariantes:** sem Tokio, socket, relógio interno ou IO; a regra de sessão é síncrona e testada sem socket.
- **Depende de:** `error`, `modelo`.
- **Testes:** inline em `dominio::sessao::testes` (2 testes síncronos), `dominio::taxa::testes` e `dominio::pressao::testes`.
- **Risco:** alto — sessão e limites são regra.

## `transport`

- **Responsabilidade:** aceitar conexão TCP, ler/escrever bytes por conexão, aplicar timeout e fechar.
- **API:** `Listener::bind/local_addr/accept`; `Conexao::nova/ler/ler_com_timeout/escrever/encerrar/peer_addr`; `MAX_BLOCO = 64 KiB`.
- **Invariantes:** uma conexão = uma sessão; leitura/escrita acima de `MAX_BLOCO` falha com `Erro::AcimaDoLimite` sem alocar o restante; timeout vira `Erro::Timeout`.
- **Depende de:** `tokio`, `error`.
- **Testes:** inline (`transport::testes`), `tests/carga.rs` (32 conexões em loopback) e `tests/integracao.rs` (timeout tipado e desligamento com EOF).
- **Risco:** alto — é a superfície de entrada do fio.

## `session` (compatibilidade) e `dominio/sessao`

- **Responsabilidade:** identidade por conexão, uma sessão viva por conta, revogação e estado da sessão; a regra mora em `dominio/sessao` e o wrapper async da API histórica delega para ela.
- **API:** `Registro::novo/abrir/ativa/revogar/vivas`; `Sessao::id/conta/estado/ativa/autenticar/fechar/revogar/garantir_ativa/acessar_canal`; `Estado::{Conectado, Autenticado, Fechando, Fechado}`.
- **Invariantes:** segunda sessão viva da mesma conta é recusada (`SessaoDuplicada`); sessão revogada não acessa canal; fechamento impede novo acesso; domínio síncrono não abre socket.
- **Depende de:** `error`, `modelo::identidade`.
- **Testes:** `dominio::sessao::testes` (2 síncronos, sem socket) e `session::testes` (4 async) — segunda sessão recusada, revogação, fechamento e transição inválida; `tests/integracao.rs` prova duas aberturas concorrentes da mesma conta via `tokio::join!`.
- **Risco:** alto — sessão é identidade.

## `protocol_bridge`

- **Responsabilidade:** validar o build-alvo no handshake local, sem inventar payload de fio.
- **API:** `BUILD_ALVO = 7662`; `Handshake::novo/build`.
- **Invariantes:** somente build `7662` é aceito; qualquer outro retorna `BuildIncompativel`; bytes crus não saem do crate.
- **Depende de:** `error`.
- **Testes:** inline (`aceita_somente_o_build_alvo`).
- **Risco:** alto — é o ponto de tradução fio ↔ domínio; o handshake real segue sem golden de captura (`LPRT-03`/`LPRT-06` fechadas como decisão de escopo/registro em 2026-12-16).

## `validation` (compatibilidade), `validacao/quadro` e `modelo/limite`

- **Responsabilidade:** harness local de enquadramento de quadro (não é o layout real do fio); `validation` reexporta o caminho histórico.
- **API:** `MAX_QUADRO = 60 KiB`; `enquadrar(tipo, corpo)`; `ler_quadro(buffer)`; `log_descarte(erro, recebido)`; `Quadro { tipo, corpo }`.
- **Invariantes:** corpo acima de `MAX_QUADRO`, cabeçalho incompleto ou corpo truncado viram `PacoteMalformado`/`AcimaDoLimite`; log só com motivo e tamanho, nunca corpo.
- **Depende de:** `error`, `modelo::limite`.
- **Testes:** inline (`validacao::quadro::testes`) e `tests/integracao.rs` (cabeçalho incompleto, corpo acima do teto, corpo truncado e log de descarte).
- **Risco:** médio.

## `backpressure` (compatibilidade) e `dominio/pressao`

- **Responsabilidade:** fila de saída limitada por conexão, com overflow explícito; a política pura mora em `dominio/pressao`.
- **API:** `FilaSaida::nova/enviar/drenar/fechar/pendentes/capacidade`.
- **Invariantes:** capacidade é parâmetro do chamador e zero é inválido; fila cheia retorna `FilaCheia`; fila fechada recusa novo item; drenagem libera espaço.
- **Depende de:** `error`.
- **Testes:** inline (`dominio::pressao::testes`) e `tests/integracao.rs` (fila fechada preserva itens pendentes e drena em ordem).
- **Risco:** médio.

## `rate_limit` (compatibilidade) e `dominio/taxa`

- **Responsabilidade:** balde de fichas por sessão sem relógio interno e teto de conexões por IP; a política pura mora em `dominio/taxa`.
- **API:** `LimiteTaxa::novo/permitir/fichas`; `ConexoesPorIp::novo/abrir/fechar/abertas`.
- **Invariantes:** taxa/capacidade/teto positivos; recusa é `LimiteExcedido`; o valor de produção espera `LNET-01`.
- **Depende de:** `error`.
- **Testes:** inline (`dominio::taxa::testes`) e `tests/integracao.rs` (taxa excedida recusa e recarrega no tempo).
- **Risco:** médio — limites sem medição viram opinião.

## `error`

- **Responsabilidade:** taxonomia tipada do transporte e da sessão.
- **API:** `Erro` (enum abaixo).
- **Invariantes:** códigos estáveis (`E_IO`, `E_SESSION`, `E_HANDSHAKE`, `E_FRAME`, `E_LIMIT`, `E_TIMEOUT`, `E_BACKPRESSURE`); sem payload/PII na mensagem.
- **Depende de:** nenhum módulo de negócio.
- **Testes:** inline (`error::testes`).
- **Risco:** médio.

## `observability`

- **Responsabilidade:** contadores Prometheus do transporte (conexões, bytes, erros, timeouts, recusas, malformados).
- **API:** `Metricas::novas/conexao_aberta/conexao_fechada/bytes_entrada/bytes_saida/erro/timeout/recusa/malformado/render`.
- **Invariantes:** render Prometheus sem payload/PII; nomes de métrica são implementação.
- **Depende de:** `error`.
- **Testes:** inline (`observability::testes`) e `tests/integracao.rs`.
- **Risco:** baixo.

## `probe`

- **Responsabilidade:** sonda TCP de saúde (`GET /health`) usada por `wyd-server` e `wyd-admin`.
- **API:** `status_ok(linha)`; `sondar(endereco) -> std::io::Result<bool>`.
- **Invariantes:** aceita somente linha de status `200`; erro de I/O volta ao chamador.
- **Depende de:** `std::net`.
- **Testes:** inline (`probe::tests`).
- **Risco:** baixo.

## Removidos na `N0` (decisão B de 2026-12-14)

- `reconnect`: removido; a política de reconexão volta com a sessão de jogo na `N4`.
- `routing`: removido; o roteamento pertence ao `wyd-server`.

## Limites e erros públicos (`N0`, 2026-12-15)

| Escopo | Limite hoje | Onde | Estado |
|---|---|---|---|
| Conexão por conta | 1 sessão viva; segunda recusada | `dominio::sessao::Registro` (`session` compatibilidade) | implementado e testado sem socket |
| Bloco de leitura/escrita | `MAX_BLOCO = 64 KiB` | `transport` (limite em `modelo/limite`) | implementado e testado |
| Quadro local | `MAX_QUADRO = 60 KiB` | `validacao/quadro` (`validation` compatibilidade) | harness local; layout real bloqueado |
| Fila de saída | capacidade do chamador; zero inválido | `dominio::pressao::FilaSaida` (`backpressure` compatibilidade) | implementado e testado |
| Taxa por sessão | `LimiteTaxa::novo(taxa, capacidade)` | `dominio::taxa` (`rate_limit` compatibilidade) | forma decidida (`Q-NET-1 = A`); valor em `LNET-01` |
| Conexões por IP | `ConexoesPorIp::novo(maximo)` | `dominio::taxa` (`rate_limit` compatibilidade) | forma decidida; valor em `LNET-01` |
| Timeout | por operação (`ler_com_timeout(prazo)`) | `transport` | implementado; valor de produção em `LNET-01` |
| Build do cliente | `7662` | `protocol_bridge` | implementado e testado |

**Concorrência medida:** `tests/carga.rs` abre 32 conexões concorrentes em loopback e exige p95 abaixo de
2 s (teto de segurança do teste, não valor de produção). `dominio::sessao::testes` (2 testes síncronos
sem socket), `session::testes` e `tests/integracao.rs`
(`duas_conexoes_concorrentes_da_mesma_conta_nao_coexistem`, com `tokio::join!`) provam a recusa da segunda
sessão da mesma conta sem `sleep`.

**Erros públicos de `error::Erro`:**

| Variante | Código | Uso |
|---|---|---|
| `Io` | `E_IO` | falha de socket |
| `SessaoRevogada` | `E_SESSION` | sessão revogada ou fila fechada |
| `SessaoDuplicada` | `E_SESSION` | segunda sessão viva da conta |
| `SessaoDesconhecida` | `E_SESSION` | revogação de id ausente |
| `Transicao` | `E_SESSION` | transição inválida de estado |
| `BuildIncompativel` | `E_HANDSHAKE` | build diferente de `7662` |
| `AcimaDoLimite` | `E_FRAME` | bloco/quadro acima do teto |
| `LimiteExcedido` | `E_LIMIT` | conexões por IP ou taxa |
| `PacoteMalformado` | `E_FRAME` | cabeçalho/corpo inválido no harness local |
| `Timeout` | `E_TIMEOUT` | prazo de leitura/escrita |
| `FilaCheia` | `E_BACKPRESSURE` | overflow da fila de saída |

`LNET-01` continua aberta: os parâmetros de produção (taxa, teto por IP, fila e prazo) dependem da
medição em loopback com `wyd-bots` contra o Compose; nenhum valor foi inventado.

## Árvore de código e de teste

```text
crates/wyd-net/src/
├── lib.rs
├── error/mod.rs
├── observability/mod.rs
├── probe.rs
├── protocol_bridge/mod.rs
├── transport/mod.rs
├── modelo/
│   ├── identidade.rs
│   ├── limite.rs
│   └── mod.rs
├── dominio/
│   ├── sessao.rs
│   ├── taxa.rs
│   ├── pressao.rs
│   └── mod.rs
├── validacao/
│   ├── quadro.rs
│   └── mod.rs
├── backpressure/mod.rs   # compatibilidade
├── rate_limit/mod.rs     # compatibilidade
├── session/mod.rs        # compatibilidade
└── validation/mod.rs     # compatibilidade
crates/wyd-net/tests/
├── carga.rs
└── integracao.rs
```

*Página de arquitetura. As unidades existem em `crates/wyd-net/src/` (19 `.rs`, 48 funções públicas,
23 blocos `#[test]`/`#[tokio::test]` em `src/`, 2 alvos `integracao`/`carga` e 36 testes verdes no
crate); o handshake real segue sem golden de captura (lacunas `LPRT-03`/`LPRT-06` fechadas como decisão de escopo/registro em 2026-12-16).*
