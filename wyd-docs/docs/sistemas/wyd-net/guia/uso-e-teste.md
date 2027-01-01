> Pergunta: "como executo e testo o `wyd-net` hoje, e o que preciso provar quando o transporte existir?"
> Público: Desenvolvedor do `wyd-net`, QA e operação
> Dono: equipe do wyd-net

**Estado:** vigente (2026-12-18). F1–F4 implementadas e `N0`/`N1`/`N2`/`N3`/`N4`/`N5` aplicadas; `LNET-01` medida em loopback no Compose em 2026-12-17 (`planejamento-0.1.0/wyd-ops/docs/planos/medicoes-lnet-01-lbot-03.md` §4.6.2), aplicada pelo listener CPSock do `wyd-server` desde a `N3` (verificação na §4.6.3), transportada pelo adaptador Tokio desde a `N4` (verificação na §4.6.4) e guardada pela `N5` (`tests/qualidade/guardas.rs` + `tests/qualidade/guardas/regras.rs`, 68 testes na `N5` e 78 no estado atual, cobertura remedida em 2026-12-19 em 91,12% linhas/91,54% regiões/91,77% funções); a revisão da `N3` (2026-12-17) adicionou o recuo de aceite no listener CPSock e testes reais de liberação de vaga/cota em `cpsock/testes_rede.rs` (10 testes), sem alterar `src/` do net. O plano `N0`–`N5` está concluído e não há próximo item executável desbloqueado na fila. A seção 1 descreve o que roda hoje; as seções 2 e 4 descrevem o contrato e o que ainda depende de captura.

## 1. Rodar e testar hoje

```bash
cargo test --manifest-path crates/wyd-net/Cargo.toml --all-targets
cargo clippy --manifest-path crates/wyd-net/Cargo.toml --all-targets -- -D warnings
```

O crate tem 35 arquivos `.rs` em `src/` (2775 linhas, maior `adaptador/tokio/servidor.rs`, 273), 89 funções públicas,
`tests/` com 7 `.rs`/2679 linhas,
6 alvos (`tests/adaptador_tokio.rs`, `tests/carga.rs`, `tests/qualidade/guardas.rs`, `tests/integracao.rs`,
`tests/rede.rs` e `tests/sessao.rs`) + `tests/qualidade/guardas/regras.rs` e 78 testes verdes (29 lib, 17
`adaptador_tokio`, 1 carga, 5 guardas, 12 integração, 10 rede, 4 sessão). O adaptador Tokio (`adaptador/tokio`: TCP, runtime, relógio, sonda e `ConexaoDeRede`), a sessão
única, os limites, o backpressure, as métricas, `porta/`, `aplicacao/` e `modelo/perfil.rs` existem;
`reconnect`/`routing` saíram na `N0`, a `N2` extraiu `modelo/` e `dominio/{sessao,taxa,pressao}` puros (sem
Tokio), a `N3` congelou o perfil medido, criou portas/casos de uso, trocou `LimiteExcedido` por
`Erro::Recusa` + `MotivoDeRecusa` e aplicou o perfil no listener CPSock do `wyd-server` com contadores por
motivo, a `N4` moveu TCP, tasks e timeouts para `adaptador/tokio`, com `transport`/`probe` reexportando
o adaptador e o listener CPSock consumindo `ListenerTokio`/`ConexaoDeRede` sobre o mesmo perfil, e a `N5`
adicionou a guarda de importação/camadas, o confinamento do `tokio` em `adaptador/tokio` e o teto de 300
linhas em `src/` (reprovação por caminho/linha e pelo nome/contagem do módulo; árvore sintética 300
aceito/301–302 reprovados). A revisão da `N4` (2026-12-18) corrigiu o prazo total do handshake, adicionou
testes de handshake lento e de serialização de escritores concorrentes, reordenou a criação de
runtime/listener no CPSock e trocou `key_word` para `Acquire`/`Release`; aplicou o prazo ocioso medido ao `EscritorTokio` e a `ConexaoDeRede::escrever` (timeout de escrita com `Erro::Timeout { operacao: "escrita" }` e fechamento do socket) e cobriu EOF prematuro em `ler_exato`; a revisão da escrita (2026-12-18) eliminou a isenção das primitivas cruas: `Transporte::escrever_com_timeout(dados, prazo)` é a única escrita na porta, o primitivo único `escrever_na_metade_com_prazo` concentra timeout e `Shutdown::Both` para `ConexaoTokio::escrever(dados, prazo)` e `EscritorTokio`, `ConexaoTokio::escritor` passou a `pub(crate)` (escritor público só em `ConexaoDeRede` com prazo ocioso do perfil), `EscritorTokio::escrever_com_limite` usa `min(prazo_ocioso, limite)` e `SessaoDeRede::escrever` deriva o prazo restante da fase e traduz o estouro para `Erro::Recusa`; a sonda (`adaptador/tokio/sonda.rs`) usa `conectar_com_prazo` e `Transporte::{escrever,ler}_com_timeout` com `PerfilDeRede::medido().timeout_handshake_ms`, atende `/health` e `/ready` por `sondar_caminho`, e os testes da sonda e de `tests/adaptador_tokio.rs` não usam escrita crua; `cargo check -p wyd-net -p wyd-server -p wyd-admin --all-targets` = 0; a suíte tem 78 testes verdes, `tests/` tem 7 `.rs`/2679 linhas e
`src/` tem 35 `.rs`/2775 linhas/89 funções públicas (maior `adaptador/tokio/servidor.rs`, 273). O crate
não abre listener próprio; o handshake de fio segue sem golden de captura. Os comandos rodam no workspace
com `cargo test -p wyd-net` e `cargo clippy -p wyd-net --all-targets -- -D warnings`. A cobertura foi medida
em 2026-12-17 (antes da revisão da `N4` de 2026-12-18) com `RUSTFLAGS="-Cinstrument-coverage"` + `llvm-profdata`/`llvm-cov report` sobre os 7
binários de teste do crate (lib + 6 alvos): `src/` 89,03% de linhas/89,77% de regiões/89,86% de funções;
novos módulos `adaptador/tokio/servidor` 95,15%, `cliente` 90,91%, `conexao` 76,27%, `relogio` 100%,
`sonda` 100% de linhas (e cobertura anterior das unidades da `N3`: `dominio/taxa` 93,1%, `drenar_saida`
100%, `manter_sessao` 94,7%, `observability` 90,4–95,5%). A medição acima é histórica (2026-12-17, anterior às revisões da `N3`/`N4`); remedida em 2026-12-19 com o mesmo método sobre os 7 binários, `src/` tem 91,12% linhas/91,54% regiões/91,77% funções (1475 linhas, 131 perdidas; 1631 regiões, 138 perdidas; 231 funções, 19 perdidas), acima do piso de 85% de linhas.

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

| Alvo | O que prova | Estado |
|---|---|---|
| unitários de `adaptador/tokio`, `transport`, `porta`, `aplicacao`, `dominio/sessao`, `dominio/taxa`, `dominio/pressao`, `modelo/perfil`, `error` e `observability` | aceite, timeout, identidade, taxonomia, política pura sem socket, recusa tipada por motivo e métrica por motivo | inline nos módulos (29 testes na lib) |
| `tests/adaptador_tokio.rs` | sockets TCP reais: caminho feliz e métricas, `TooManyPerIp`, `TooManyTotal`, `TimeoutHandshake`, `TimeoutIdle`, `RateLimited`, `conectar_com_prazo`, drenagem em ordem, fachada síncrona `ConexaoDeRede`, `ler_com_prazo` sem recusa de perfil, `encerrar` acordando leitura bloqueada, serialização de escritores concorrentes, timeout de escrita com cliente que não lê em `EscritorTokio`, `ConexaoDeRede::escrever`, `SessaoDeRede::escrever` e `ConexaoTokio::escrever(dados, prazo)` no caminho bloqueado (prazo de 50 ms, falha em <1 s, cliente com espera máxima de 2 s), e EOF prematuro em `ler_exato` sem lixo | existe (17 testes) |
| `tests/sessao.rs` | `Sessao` async: segunda sessão recusada, revogação, fechamento e transição inválida | existe (4 testes) |
| `tests/integracao.rs` | conexão real, sessão única concorrente, timeout, fila fechada, EOF, taxa e quadro inválido | existe (12 testes) |
| `tests/rede.rs` | admissão IP × shard (`TooManyPerIp`/`TooManyTotal`), timeout total de handshake/ocioso (`TimeoutHandshake`/`TimeoutIdle`), taxa (`RateLimited`), drenagem/fila, porta Tokio com dublê/relógio falso, prazo restante da escrita autenticada e no handshake, e tradução do timeout da porta para recusa da fase | existe (10 testes) |
| `tests/carga.rs` | concorrência, backpressure e overflow | existe (1 teste) |
| `tests/qualidade/guardas.rs` (+ `tests/qualidade/guardas/regras.rs`) | fronteira de importação/camada, `tokio` de produção só em `adaptador/tokio`, IO/relógio fora do adaptador e teto de 300 em `src/` reprovados pelo caminho e nome; árvore real e sintética (comentário de linha/bloco e `#[cfg(test)]` no meio ignorados, `use` agrupado/multi-linha lido; 300 aceito/301–302 reprovados) | existe (5 testes) |
| `cpsock/testes_rede.rs` (no `wyd-server`) | o listener CPSock real recusa com `TooManyPerIp`, `TooManyTotal`, `TimeoutHandshake`, `TimeoutIdle`, `RateLimited`, expõe o motivo no erro, ecoa a sonda UDP na mesma porta do TCP, contém e registra erro persistente de aceite com recuo de 50 ms–1 s e recuperação, e prova em socket real que encerrar conexão devolve vaga total e cota por IP no limite | existe (10 testes) |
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

A janela de carga com o server no Compose e os bots em loopback foi rodada em 2026-12-17 e fechou
`LNET-01`: escada 1/10/25/50/100/200 conexões × 60 s × 2 execuções, timeouts de handshake 10,085 s e
ocioso 120,769 s, taxa sustentada 486–493 req/s por conexão, saturação no par (1, 10) conexões em origem
única e 0 recusas. O método completo e a tabela por degrau estão em
`planejamento-0.1.0/wyd-ops/docs/planos/medicoes-lnet-01-lbot-03.md` §4.6.2. A `N3` aplicou esses
valores em `modelo/perfil.rs::PerfilDeRede::medido` (`taxa_por_segundo=486`, `rajada=493`, tetos 10/10,
timeouts 10 s/120 s), no listener CPSock do `wyd-server` e nos testes de recusa por motivo; o número não
é inventado nem herdado da referência. A verificação pós-`N3` em loopback está na §4.6.3: login CPSock
aceito em 90 ms, 11ª conexão recusada com `TooManyTotal`, handshake ocioso fechado em 10,001 s com
`TimeoutHandshake`, carga HTTP 1/10/32/100/200 e convivência 64 sem erros, e métricas
`wyd_net_rejections_by_reason_total{reason=...}` no `/metrics`. A verificação pós-`N4` está na §4.6.4:
`qa` 200/200, `carga` 32/32 (P95 31 ms), `convivencia` 8/8 e 64/64, `login` aceito em 208 ms, 11ª conexão
recusada com `TooManyTotal` em 0,001 s, handshake fechado em 10,003 s com `TimeoutHandshake`, sessão ociosa
fechada em 120,012 s com `TimeoutIdle` e escada HTTP 1/10/25/50/100/200 com 0 erros (a vazão/P99 de 10 s
reproduz o patamar da medição de 60 s da §4.6.2 e difere da tabela curta da §4.6.3 por ambiente/cliente de
execução, sem mudança no caminho HTTP). A `N5` fechou em 2026-12-17 sem alterar `src/`: a guarda em `tests/qualidade/guardas.rs` + `tests/qualidade/guardas/regras.rs` (5 testes) prova a árvore real sem violação e a árvore sintética com caminho/linha e teto de 300; 78 testes verdes no estado atual (68 na `N5`) e cobertura de `src/` remedida em 2026-12-19 em 91,12% linhas/91,54% regiões/91,77% funções.

## 5. O que ainda não dá para fazer

- **Conectar ao cliente:** o handshake real segue sem golden de captura (`LPRT-03`/`LPRT-06` fechadas como escopo/registro em 2026-12-16); o enquadramento local não é prova de fio.
- **Afirmar limite:** os valores de `LNET-01` são os medidos em 2026-12-17 para o perfil Compose em loopback (1 vCPU, uma origem) e o limitador do CPSock está ligado desde a `N3`; em origem única o teto por IP e o total do shard não são separáveis, e o fio de jogo do cliente 7662 segue sem captura. O adaptador Tokio dedicado existe desde a `N4` em `adaptador/tokio/` e é consumido pelo listener CPSock; a guarda de importação/300 linhas existe desde a `N5` em `tests/qualidade/guardas.rs` + `tests/qualidade/guardas/regras.rs` e o plano `N0`–`N5` está concluído, sem próximo item executável desbloqueado na fila.
- **Rodar o fluxo ponta a ponta:** depende do codec real e da captura aceita; `wyd-core` tem comportamento, mas o fio não foi provado.
