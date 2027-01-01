> Pergunta: "quais unidades de código o `wyd-net` tem, qual é a API de cada uma e o que ela não pode violar?"
> Público: Desenvolvedor do `wyd-net`
> Dono: equipe do wyd-net

**Estado:** implementado em 2026-12-17 (`N0`/`N1`/`N2`/`N3`/`N4`/`N5` aplicadas: domínio puro, portas e aplicação, perfil medido de `LNET-01`, recusa tipada, listener CPSock do `wyd-server`, adaptador Tokio e guarda de importação/300 linhas; verificações em loopback nas §4.6.3/§4.6.4 de `planejamento-0.1.0/wyd-ops/docs/planos/medicoes-lnet-01-lbot-03.md`); a revisão da `N3` (2026-12-17) fechou o recuo de aceite no listener CPSock e a prova real de liberação de vaga/cota; a revisão da `N4` (2026-12-18) corrigiu o prazo total do handshake, adicionou testes de handshake lento e de serialização de escritores concorrentes, reordenou runtime/listener no CPSock e trocou `key_word` para `Acquire`/`Release`; o `EscritorTokio` e a fachada `ConexaoDeRede::escrever` usam o prazo ocioso da sessão como timeout de escrita (estouro vira `Erro::Timeout { operacao: "escrita" }`, conta timeout/erro e desliga o socket) e `ler_exato` devolve `UnexpectedEof` em EOF prematuro sem tocar o resto do buffer; a revisão da escrita (2026-12-18) eliminou a isenção das primitivas cruas: `Transporte::escrever_com_timeout(dados, prazo)` é a única escrita na porta, o primitivo único `escrever_na_metade_com_prazo` concentra timeout e `Shutdown::Both` para `ConexaoTokio::escrever(dados, prazo)` e `EscritorTokio`, `ConexaoTokio::escritor` passou a `pub(crate)` (o escritor público nasce só em `ConexaoDeRede` com o prazo ocioso do perfil), `EscritorTokio::escrever_com_limite` usa `min(prazo_ocioso, limite)` e `SessaoDeRede::escrever` deriva o prazo restante da fase e traduz o estouro para `Erro::Recusa`; a revisão no workspace (2026-12-18) fechou a sonda no mesmo caminho: `sondar`/`sondar_caminho` usam `conectar_com_prazo` e `Transporte` com `timeout_handshake_ms`, `saude::sondar_prontidao` consulta `/ready` por `sondar_caminho` e os testes da sonda e de `tests/adaptador_tokio.rs` não escrevem mais direto no socket; `cargo check -p wyd-net -p wyd-server -p wyd-admin --all-targets` = 0; a suíte tem 78 testes verdes (10 em `tests/rede.rs`), `tests/` tem 7 `.rs`/2679 linhas e `src/` tem 35 `.rs`/2775 linhas/89 funções públicas (maior `adaptador/tokio/servidor.rs`, 273); a cobertura `llvm-cov` remedida em 2026-12-19 é 91,12% linhas/91,54% regiões/91,77% funções (medição de 2026-12-17: 89,03% linhas/89,77% regiões). O plano de camadas `N0`–`N5` está concluído e não há próximo item executável desbloqueado na fila.

## `modelo`

- **Responsabilidade:** tipos de valor sem IO (`N2`).
- **API:** `ContaId`, `SessaoId` (`modelo/identidade.rs`); `MAX_QUADRO`, `MAX_BLOCO` (`modelo/limite.rs`); `PerfilDeRede::medido/validar` e constantes `TAXA_POR_SEGUNDO_PADRAO`, `RAJADA_PADRAO`, `MAX_CONEXOES_POR_IP_PADRAO`, `MAX_CONEXOES_POR_SHARD_PADRAO`, `TIMEOUT_HANDSHAKE_MS_PADRAO`, `TIMEOUT_OCIOSO_MS_PADRAO` (`modelo/perfil.rs`, cada uma aponta para §4.6.2).
- **Invariantes:** não abre socket nem importa Tokio; limites são constantes nomeadas.
- **Depende de:** nenhum.
- **Testes:** cobertos pelos testes de sessão, quadro e transporte.
- **Risco:** baixo.

## `dominio`

- **Responsabilidade:** política pura de sessão, taxa e pressão (`N2`).
- **API:** `dominio::sessao::{Registro, Sessao, Estado}`; `dominio::taxa::{LimiteTaxa (novo/consumir/permitir/fichas), ConexoesPorIp, RegistroDeConexoes}`; `dominio::pressao::FilaSaida`.
- **Invariantes:** sem Tokio, socket, relógio interno ou IO; a regra de sessão é síncrona e testada sem socket; o registro combinado verifica `TooManyTotal` antes de `TooManyPerIp` e devolve `Erro::Recusa` tipado; `ConexoesPorIp` é fachada de `RegistroDeConexoes` com total ilimitado, ponto único da contagem e da recusa.
- **Depende de:** `error`, `modelo`.
- **Testes:** inline em `dominio::sessao::testes` (2 testes síncronos), `dominio::taxa::testes` e `dominio::pressao::testes`.
- **Risco:** alto — sessão e limites são regra.

## `porta` (`N3`)

- **Responsabilidade:** fronteiras substituíveis de transporte, relógio e métricas usadas pela aplicação.
- **API:** `porta::transporte::{Transporte, Conexao}`; `porta::relogio::Relogio`; `porta::metricas::Metricas`.
- **Invariantes:** sem Tokio, socket concreto, relógio do sistema ou Prometheus; o chamador injeta os adaptadores (dublês nos testes); não existe escrita sem prazo na porta, que expõe `escrever_com_timeout(dados, prazo)`.
- **Depende de:** `error`, `modelo`.
- **Testes:** dublês em `tests/rede.rs`; `ConexaoDeRede`/`ConexaoTokio` implementam a porta via adaptador Tokio desde a `N4`.
- **Risco:** médio — a fronteira permanece substituível pelo adaptador Tokio (`N4`).

## `aplicacao` (`N3`)

- **Responsabilidade:** casos de uso `aceitar_conexao` (admissão por IP × shard), `manter_sessao` (prazos por fase e taxa por quadro) e `drenar_saida` (envio e fila), coordenando domínio e portas.
- **API:** `ControleDeConexoes::novo/abrir` + `PermissaoDeConexao`; `SessaoDeRede`/`FaseSessao`; `enviar`/`drenar` (com `prazo: Duration`).
- **Invariantes:** não abre listener nem cria driver; toda recusa sai como `Erro::Recusa { motivo, maximo }` e o timeout é traduzido pelo prazo da fase; `SessaoDeRede::escrever` usa o prazo restante da fase (`timeout_handshake_ms` ou `timeout_ocioso_ms`) pela porta `escrever_com_timeout`, traduz estouro para `Erro::Recusa` e renova a última atividade na sessão autenticada; `EscritorTokio::escrever`/`ConexaoDeRede::escrever` continuam com o prazo ocioso medido.
- **Depende de:** `dominio`, `modelo`, `porta`, `error`.
- **Testes:** `tests/rede.rs` (10 testes: admissão IP × shard, timeout total de handshake sem renovação por bytes, timeout ocioso, taxa, drenagem, porta Tokio com dublê/relógio falso, prazo restante da escrita autenticada, prazo restante da escrita no handshake e tradução de timeout de escrita); cobertura `llvm-cov` de 2026-12-17 (medição histórica da lib, anterior às revisões; remediação completa em 2026-12-19: 91,12% linhas/91,54% regiões/91,77% funções): `drenar_saida` 100%, `manter_sessao` 94,7%, `aceitar_conexao` 78,4% (lib).
- **Risco:** alto — coordena a política de rede.

## `adaptador/tokio` (`N4`)

- **Responsabilidade:** driver real de TCP, runtime, escritor serializado, relógio, sonda e fachada síncrona (`ConexaoDeRede`) sobre as portas da `N3`; não decide identidade, admissão, taxa nem prazo de perfil.
- **API:** `RuntimeTokio::{novo,bloquear,listener_de_std,conexao_de_std}`; `ListenerTokio::{bind,de_std,local_addr,aceitar,accept}`; `ConexaoTokio::{nova,de_std,ler,ler_com_timeout,escrever,encerrar,peer_addr}` (com `escrever(dados, prazo: Duration)`; `escritor` é `pub(crate)`); `EscritorTokio::{escrever,escrever_com_limite,encerrar}` (escritor público com prazo do perfil); `ConexaoDeRede::{nova,escritor,fase,autenticar,consumir_taxa,ler,ler_exato,ler_com_prazo,escrever,encerrar,peer_addr}`; `RelogioTokio::novo`; `cliente::{conectar,conectar_com_prazo}`; `sonda::{sondar,sondar_caminho,status_ok}`.
- **Invariantes:** `tokio` de produção fica confinado a `adaptador/tokio/`; `transport` e `probe` reexportam; `ConexaoDeRede` embrulha `SessaoDeRede` sobre `ConexaoTokio` e apenas transduz I/O, sem classificar tempo/taxa/admissão; tetos, taxa e timeouts vêm de `PerfilDeRede::medido`/`SessaoDeRede`; leitura/escrita acima de `MAX_BLOCO` falha com `Erro::AcimaDoLimite` sem alocar o restante; timeout de operação vira `Erro::Timeout`; os caminhos públicos com perfil `EscritorTokio::escrever` e `ConexaoDeRede::escrever` usam `PerfilDeRede::timeout_ocioso_ms` (120 s medidos em `LNET-01` §4.6.2, sem número novo) como prazo de cada escrita, incluindo a espera pelo mutex; `EscritorTokio::escrever_com_limite` usa `min(prazo_ocioso, limite)` e nunca passa do prazo do perfil; estouro devolve `Erro::Timeout { operacao: "escrita" }`, incrementa `timeout`/`erro`, desliga o socket (`Shutdown::Both`) para não continuar após bytes parciais e não conta `bytes_saida`; `ler_com_prazo` não conta recusa de perfil; `bytes_saida` só é contado depois de escrita concluída; `ler_exato` com EOF antes do bloco devolve `Erro::Io(UnexpectedEof)` sem alterar o restante do buffer. O único primitivo de escrita no socket é `escrever_na_metade_com_prazo` (timeout + `Shutdown::Both`), usado por `ConexaoTokio::escrever(dados, prazo)` e `EscritorTokio::escrever_com_prazo`; a porta `Transporte` só expõe `escrever_com_timeout(dados, prazo)`; `ConexaoTokio::escritor` é `pub(crate)`, e o escritor público nasce só em `ConexaoDeRede::nova`/`escritor` com o prazo derivado do perfil; `SessaoDeRede::escrever` deriva o prazo restante da fase e traduz o estouro para `Erro::Recusa`; a sonda `sondar`/`sondar_caminho` conecta com `conectar_com_prazo`, escreve/lê por `Transporte::{escrever,ler}_com_timeout` com `PerfilDeRede::medido().timeout_handshake_ms` (10 s) e não usa `TcpStream` cru na produção; os testes da sonda e de `tests/adaptador_tokio.rs` usam o transporte.
- **Depende de:** `tokio` (net/io-util/sync/rt/rt-multi-thread/time), `porta`, `aplicacao`, `modelo::perfil`, `error`.
- **Testes:** inline em `adaptador/tokio/{servidor,cliente,relogio}`; `tests/adaptador_tokio.rs` (17 testes em sockets TCP reais com motivo tipado: caminho feliz, `TooManyPerIp`, `TooManyTotal`, `TimeoutHandshake`, `TimeoutIdle`, `RateLimited`, `conectar_com_prazo`, `drenar_saida`, fachada síncrona, `ler_com_prazo`, `encerrar`, serialização de escritores concorrentes, timeout de escrita com cliente que não lê em `EscritorTokio`, `ConexaoDeRede::escrever`, `SessaoDeRede::escrever` e `ConexaoTokio::escrever(dados, prazo)` no caminho bloqueado (prazo de 50 ms, falha em <1 s e cliente com espera máxima de 2 s), e EOF prematuro em `ler_exato` sem lixo); cobertura `llvm-cov` (2026-12-17; medição histórica, anterior às revisões; remediação completa em 2026-12-19: 91,12% linhas/91,54% regiões/91,77% funções): `servidor` 95,15%, `cliente` 90,91%, `conexao` 76,27%, `relogio` 100%, `sonda` 100% de linhas.
- **Risco:** médio — superfície de I/O real; o perfil e a política continuam fora do adaptador.

## `transport` (fachada de `adaptador/tokio`)

- **Responsabilidade:** reexportar o transporte real (`ConexaoTokio as Conexao`, `ListenerTokio as Listener`), mantendo o caminho público histórico; a implementação mora em `adaptador/tokio/servidor.rs`.
- **API:** `Listener::{bind,local_addr,accept}`; `Conexao::{nova,ler,ler_com_timeout,escrever(dados,prazo),encerrar,peer_addr}`; `MAX_BLOCO = 64 KiB`.
- **Invariantes:** uma conexão = uma sessão; leitura/escrita acima de `MAX_BLOCO` falha com `Erro::AcimaDoLimite` sem alocar o restante; `ler_com_timeout` e `escrever(dados, prazo)` viram `Erro::Timeout`; `Conexao::escrever` (`ConexaoTokio::escrever(dados, prazo)`) aplica o prazo explícito e desliga o socket no estouro; a escrita com prazo da conexão com perfil passa por `ConexaoDeRede::escrever`/`EscritorTokio::escrever` (prazo ocioso) e por `SessaoDeRede::escrever` (prazo restante da fase do perfil).
- **Depende de:** `adaptador::tokio::servidor`, `error`.
- **Testes:** inline em `adaptador/tokio/servidor.rs`, `tests/carga.rs` (32 conexões em loopback), `tests/integracao.rs` (timeout tipado e desligamento com EOF) e `tests/adaptador_tokio.rs`.
- **Risco:** alto — é a superfície de entrada do fio.

## `session` (compatibilidade) e `dominio/sessao`

- **Responsabilidade:** identidade por conexão, uma sessão viva por conta, revogação e estado da sessão; a regra mora em `dominio/sessao` e o wrapper async da API histórica delega para ela.
- **API:** `Registro::novo/abrir/ativa/revogar/vivas`; `Sessao::id/conta/estado/ativa/autenticar/fechar/revogar/garantir_ativa/acessar_canal`; `Estado::{Conectado, Autenticado, Fechando, Fechado}`.
- **Invariantes:** segunda sessão viva da mesma conta é recusada (`SessaoDuplicada`); sessão revogada não acessa canal; fechamento impede novo acesso; domínio síncrono não abre socket.
- **Depende de:** `error`, `modelo::identidade`.
- **Testes:** `dominio::sessao::testes` (2 síncronos, sem socket) e `tests/sessao.rs` (4 async) — segunda sessão recusada, revogação, fechamento e transição inválida; `tests/integracao.rs` prova duas aberturas concorrentes da mesma conta via `tokio::join!`.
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
- **API:** `LimiteTaxa::novo/consumir/permitir/fichas`; `ConexoesPorIp::novo/abrir/fechar/abertas`; `RegistroDeConexoes::novo/abrir/fechar/abertas/total`.
- **Invariantes:** taxa/capacidade/teto positivos; recusa é `Erro::Recusa { motivo, maximo }` com `MotivoDeRecusa` (`RateLimited`, `TooManyPerIp`, `TooManyTotal`); `ConexoesPorIp` delega a `RegistroDeConexoes`, sem duplicar a regra; o perfil medido em `LNET-01` (2026-12-17) é aplicado pelo listener CPSock do `wyd-server` desde a `N3`; no listener, erro persistente de aceite recua de 50 ms a 1 s com log e recuperação, e `PRAZO_HANDSHAKE`/`OCIOSIDADE_SESSAO` são aliases públicos derivados das constantes de `PerfilDeRede`.
- **Depende de:** `error`.
- **Testes:** inline (`dominio::taxa::testes`) e `tests/integracao.rs`/`tests/rede.rs` (taxa excedida, recusa por IP e por shard).
- **Risco:** médio — limites medidos em 2026-12-17 (origem única, 1 vCPU); a `N3` aplica os valores com recusa tipada e contadores por motivo.

## `error`

- **Responsabilidade:** taxonomia tipada do transporte e da sessão.
- **API:** `Erro` (enum abaixo).
- **Invariantes:** códigos estáveis (`E_IO`, `E_SESSION`, `E_HANDSHAKE`, `E_FRAME`, `E_LIMIT`, `E_TIMEOUT`, `E_BACKPRESSURE`); sem payload/PII na mensagem.
- **Depende de:** nenhum módulo de negócio.
- **Testes:** inline (`error::testes`).
- **Risco:** médio.

## `observability`

- **Responsabilidade:** contadores Prometheus do transporte (conexões, bytes, erros, timeouts, recusas, malformados).
- **API:** `Metricas::novas/conexao_aberta/conexao_fechada/bytes_entrada/bytes_saida/erro/timeout/recusa(motivo)/recusas_por_motivo/malformado/numa/render`; implementa `porta::metricas::Metricas` e compartilha `Arc<Metricas>` com `ServiceMetrics::rede()` no `wyd-server`.
- **Invariantes:** render Prometheus sem payload/PII; mantém `wyd_net_rejections_total` e acrescenta `wyd_net_rejections_by_reason_total{reason="RateLimited|TooManyPerIp|TooManyTotal|TimeoutHandshake|TimeoutIdle"}`; nomes de métrica são implementação.
- **Depende de:** `error`.
- **Testes:** inline (`observability::testes`) e `tests/integracao.rs`.
- **Risco:** baixo.

## `probe` (fachada de `adaptador/tokio/sonda`)

- **Responsabilidade:** sonda TCP de saúde (`GET /health` e caminho parametrizado, como `/ready`) usada por `wyd-server` e `wyd-admin`; a implementação mora em `adaptador/tokio/sonda.rs` e é reexportada por `probe`.
- **API:** `status_ok(linha)`; `sondar(endereco) -> std::io::Result<bool>`; `sondar_caminho(endereco, caminho) -> std::io::Result<bool>`.
- **Invariantes:** aceita somente linha de status `200`; erro de I/O ou prazo volta ao chamador; usa `Transporte::escrever_com_timeout`/`ler_com_timeout` com `PerfilDeRede::medido().timeout_handshake_ms` (10 s), em thread própria com `RuntimeTokio`.
- **Depende de:** `RuntimeTokio`, `porta::transporte::Transporte` e `modelo::perfil::PerfilDeRede` (via adaptador Tokio), sem `std::net` de produção.
- **Testes:** inline (`adaptador/tokio/sonda.rs`) e `adaptador::entrada::http::saude::testes` no `wyd-server` (usa o mesmo transporte).
- **Risco:** baixo.

## Removidos na `N0` (decisão B de 2026-12-14)

- `reconnect`: removido; a política de reconexão volta com a sessão de jogo quando houver consumidor/contrato (a `N4` não a reintroduziu).
- `routing`: removido; o roteamento pertence ao `wyd-server`.

## Limites e erros públicos (`N0`, 2026-12-15)

| Escopo | Limite hoje | Onde | Estado |
|---|---|---|---|
| Conexão por conta | 1 sessão viva; segunda recusada | `dominio::sessao::Registro` (`session` compatibilidade) | implementado e testado sem socket |
| Bloco de leitura/escrita | `MAX_BLOCO = 64 KiB` | `adaptador/tokio` / `transport` (limite em `modelo/limite`) | implementado e testado |
| Quadro local | `MAX_QUADRO = 60 KiB` | `validacao/quadro` (`validation` compatibilidade) | harness local; layout real bloqueado |
| Fila de saída | capacidade do chamador; zero inválido | `dominio::pressao::FilaSaida` (`backpressure` compatibilidade) | implementado e testado |
| Taxa por sessão | `LimiteTaxa::novo(taxa, capacidade)` | `dominio::taxa` / `modelo::perfil` | aplicado no CPSock (`N3`): `taxa_por_segundo=486`, `rajada=493` (medidos em `LNET-01`: 486,4–492,9 req/s em 1 conexão por 60 s) |
| Conexões por IP | `ConexoesPorIp::novo(maximo)` e `RegistroDeConexoes` | `dominio::taxa` / `modelo::perfil` | aplicado no CPSock (`N3`): teto 10 por IP e 10 por shard, derivados do par combinado (1 saudável, 10 saturação) em origem única; recusas `TooManyPerIp`/`TooManyTotal` contadas por motivo |
| Timeout | por operação (`ler_com_timeout(prazo)`), por fase (`SessaoDeRede` leitura e escrita), escrita por `EscritorTokio::escrever`/`ConexaoDeRede::escrever` (prazo ocioso), `EscritorTokio::escrever_com_limite` (`min(prazo ocioso, limite)`) e `ConexaoTokio::escrever(dados, prazo)` (explícito) | `adaptador/tokio` / `aplicacao` / `modelo::perfil` | aplicado no CPSock (`N3`) e transportado pelo adaptador Tokio (`N4`): handshake 10 s (`TimeoutHandshake`) e ocioso 120 s (`TimeoutIdle`), derivados dos 10,085 s/120,769 s medidos em `LNET-01`; `SessaoDeRede::escrever` devolve `Erro::Recusa` da fase e a escrita bloqueada foi provada em socket real |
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
| `Recusa { motivo, maximo }` | `E_LIMIT`/`E_TIMEOUT` | limite, capacidade, taxa ou prazo; `motivo: MotivoDeRecusa` estável |
| `Configuracao { campo }` | `E_CONFIG` | parâmetro de perfil ou limite nulo/inválido |
| `PacoteMalformado` | `E_FRAME` | cabeçalho/corpo inválido no harness local |
| `Timeout` | `E_TIMEOUT` | prazo de leitura/escrita por fase/prazo explícito: `SessaoDeRede::escrever` devolve `Erro::Recusa` da fase; `EscritorTokio`, `ConexaoDeRede::escrever` e `ConexaoTokio::escrever(dados, prazo)` devolvem `Erro::Timeout { operacao: "escrita" }` (prazo ocioso do perfil ou explícito) |
| `FilaCheia` | `E_BACKPRESSURE` | overflow da fila de saída |

`LNET-01` fechou pela medição em loopback com o server no Compose em 2026-12-17: handshake 10,085 s,
ocioso 120,769 s, taxa sustentada 486–493 req/s em 1 conexão por 60 s, último ponto saudável 1 conexão e
primeiro ponto de saturação 10 em origem única, 0 recusas. A `N3` congelou esses valores em
`modelo/perfil.rs` e os aplicou ao listener CPSock do `wyd-server` (`RedeCpsock`, `listener.rs`,
`selecao.rs`), com `ServiceMetrics::rede()` compartilhando `wyd_net_*` e os contadores por motivo; o
HTTP `/health` fica fora desse teto para preservar o job `bots_carga` (64 conexões). A verificação
pós-`N3` em loopback está na §4.6.3 (login 90 ms, 11ª conexão `TooManyTotal`, handshake 10,001 s com
`TimeoutHandshake`, carga HTTP 1/10/32/100/200 e convivência 64 sem erros). A `N4` moveu TCP, tasks e
timeouts para `adaptador/tokio`, o listener CPSock passou a consumir `ListenerTokio`/`ConexaoDeRede` sobre
o mesmo perfil sem duplicar regra, a suíte foi a 63 testes na `N4` (78 no estado atual após as revisões em 2026-12-18, que também aplicaram o prazo ocioso medido à escrita do `EscritorTokio` e de `ConexaoDeRede::escrever`, criaram o primitivo único de escrita no socket, tornaram `ConexaoTokio::escritor` interno, cobriram EOF prematuro em `ler_exato` e fecharam a escrita crua) e a cobertura `llvm-cov` de 2026-12-17 ficou em 89,03% de
linhas/89,77% de regiões (novos módulos 76,27–100% de linhas; medição histórica, remedida em 2026-12-19 em 91,12% linhas/91,54% regiões/91,77% funções); a verificação pós-`N4` está na §4.6.4
(`login` 208 ms, 11ª conexão `TooManyTotal` em 0,001 s, handshake 10,003 s com `TimeoutHandshake`, sessão
ociosa 120,012 s com `TimeoutIdle` e escada HTTP 1/10/25/50/100/200 sem erros). A `N5` fechou em 2026-12-17
com `tests/qualidade/guardas.rs` (5 testes) + `tests/qualidade/guardas/regras.rs`: a varredura real de `src/` prova ausência de
violação de importação/camada, `tokio` de produção só em `adaptador/tokio`, IO/relógio proibido fora do
adaptador e nenhum dos 35 `.rs` acima de 300 (maior `adaptador/tokio/servidor.rs`, 273); árvore sintética prova
reprovação por caminho/linha e teto 300 aceito/301–302 reprovados; `cargo test -p wyd-net` tem 78 testes
verdes no estado atual e a cobertura `llvm-cov` da N5 de 2026-12-17 foi 89,03% linhas/89,77% regiões/89,86% funções; remedida em 2026-12-19, ficou em 91,12% linhas/91,54% regiões/91,77% funções. A revisão da `N3` (2026-12-17) fechou o recuo de aceite do listener CPSock (50 ms–1 s,
logado e com recuperação testada), provou em socket real a liberação de vaga total e cota por IP no limite,
reduziu `ConexoesPorIp` a fachada de `RegistroDeConexoes` e manteve os aliases `PRAZO_HANDSHAKE`/
`OCIOSIDADE_SESSAO` derivados das constantes de `PerfilDeRede`; `cpsock/testes_rede.rs` tem 10 testes; o
plano `N0`–`N5` está concluído e não há próximo item executável desbloqueado na fila. Relatório:
`planejamento-0.1.0/wyd-ops/docs/planos/medicoes-lnet-01-lbot-03.md` §4.6.2/§4.6.3/§4.6.4.

## Guardas de fronteira e teto (`N5`)

- **Onde:** `tests/qualidade/guardas.rs` (5 testes) e `tests/qualidade/guardas/regras.rs`; o teste lê `src/` com `std::fs` de fora das camadas.
- **Importação/camada:** `modelo`, `dominio`, `porta`, `aplicacao`, `adaptador/tokio`, `observability`, `protocol_bridge`, `validacao`, `error` e fachadas de compatibilidade têm listas de módulos internos permitidos; `aplicacao` não importa `adaptador`/`observability`, `porta` não conhece driver, `modelo`/`dominio`/`porta`/`aplicacao` não usam `tokio` nem IO/relógio de sistema (`Instant`/`SystemTime`, `std::fs`/`process`/`env`, `TcpStream`/`TcpListener`/`UdpSocket`), e `adaptador/tokio` não importa `dominio`.
- **Tokio de produção:** só em `src/adaptador/tokio/`; a guarda reprova `tokio::`, `use tokio` e `use tokio::{...}` em qualquer outro módulo e prova o formato pelo caminho do módulo.
- **Teto de 300:** vale para `src/` (`Q11`/`Q18`; `tests/` são fixtures); reprova pelo nome e contagem (`src/dominio/grande.rs (301 linhas)`), com árvore sintética determinística 300 aceito/301–302 reprovados.
- **Provas sintéticas:** caminhos reprovados com linha (`src/modelo/ruim.rs:1`, `src/dominio/ruim.rs:1`, `src/porta/ruim.rs:1`, `src/aplicacao/ruim.rs:1`, `src/adaptador/tokio/ruim.rs:1`, `src/protocol_bridge/ruim.rs:1`), comentário de linha e de bloco e `#[cfg(test)]` no meio do arquivo ignorados, `use` agrupado/multi-linha lido, e caminho válido sem falso positivo.
- **Estado real:** 35 `.rs` em `src/` passam sem violação; 78 testes verdes no crate e cobertura de `src/` remedida em 2026-12-19 em 91,12% linhas/91,54% regiões/91,77% funções.

## Árvore de código e de teste

```text
crates/wyd-net/src/
├── lib.rs
├── error/mod.rs
├── observability/mod.rs
├── probe.rs              # fachada da sonda
├── protocol_bridge/mod.rs
├── transport/mod.rs      # fachada de adaptador/tokio
├── adaptador/
│   ├── mod.rs
│   └── tokio/
│       ├── mod.rs
│       ├── servidor.rs
│       ├── cliente.rs
│       ├── relogio.rs
│       ├── sonda.rs
│       └── conexao.rs
├── modelo/
│   ├── identidade.rs
│   ├── limite.rs
│   ├── perfil.rs
│   └── mod.rs
├── dominio/
│   ├── sessao.rs
│   ├── taxa.rs
│   ├── pressao.rs
│   └── mod.rs
├── porta/
│   ├── transporte.rs
│   ├── relogio.rs
│   ├── metricas.rs
│   └── mod.rs
├── aplicacao/
│   ├── aceitar_conexao.rs
│   ├── manter_sessao.rs
│   ├── drenar_saida.rs
│   └── mod.rs
├── validacao/
│   ├── quadro.rs
│   └── mod.rs
├── backpressure/mod.rs   # compatibilidade
├── rate_limit/mod.rs     # compatibilidade
├── session/mod.rs        # compatibilidade
└── validation/mod.rs     # compatibilidade
crates/wyd-net/tests/
├── adaptador_tokio.rs
├── sessao.rs
├── carga.rs
├── guardas.rs
├── guardas/
│   └── regras.rs
├── integracao.rs
└── rede.rs
```

*Página de arquitetura. As unidades existem em `crates/wyd-net/src/` (35 `.rs`, 2775 linhas, 89 funções
públicas, maior `adaptador/tokio/servidor.rs` com 273 linhas; 6 alvos `adaptador_tokio`/`carga`/`guardas`/`integracao`/`rede`/`sessao`
+ `tests/qualidade/guardas/regras.rs` e 78 testes verdes no crate: 29 lib, 17 `adaptador_tokio`, 1 carga, 5 guardas, 12 integração, 10 rede, 4 sessão); o
handshake real segue sem golden de captura (lacunas `LPRT-03`/`LPRT-06` fechadas como decisão de
escopo/registro em 2026-12-16).*
