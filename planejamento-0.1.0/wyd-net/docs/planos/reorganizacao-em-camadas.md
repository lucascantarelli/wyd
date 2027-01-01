# Plano do `wyd-net`: camadas, testes e contratos de transporte

> Pergunta: "como o `wyd-net` separa política de sessão, caso de uso de conexão e adaptador Tokio, sem deixar arquivos vazios, sem duplicar protocolo e com testes reais de transporte?"
> Público: desenvolvimento, arquitetura e QA do `wyd-net`
> Dono: equipe do `wyd-net`
> Base: [reorganização do `wyd-protocol`](../../../wyd-protocol/docs/planos/reorganizacao-em-camadas.md); [reorganização do `wyd-server`](../../../wyd-server/docs/planos/reorganizacao-em-camadas.md); [reorganização do `wyd-db`](../../../wyd-db/docs/planos/proposta-reorganizacao-em-camadas.md); [reorganização do `wyd-admin`](../../../wyd-admin/docs/planos/reorganizacao-em-camadas.md); [reorganização do `wyd-portal`](../../../wyd-portal/docs/planos/reorganizacao-em-camadas.md)
> Revisado em: 2026-12-18

**Estado:** aceito (2026-12-15). As fases `N0`, `N1` e `N2` foram aplicadas em 2026-12-15: `reconnect` e `routing` removidos, limites e erros públicos registrados, a suíte de integração cobre concorrência, timeout, desligamento, fila, taxa e quadro inválido e o domínio puro de sessão, taxa e pressão foi extraído sem Tokio. Em 2026-12-17 a janela de medição `LNET-01` foi executada em loopback no Compose (`wyd-ops/docs/planos/medicoes-lnet-01-lbot-03.md` §4.6.2) e fechou a lacuna. A `N3` foi aplicada em 2026-12-17: `modelo/perfil.rs` congela o perfil medido (taxa 486–493 req/s, teto combinado (1, 10), timeouts 10 s/120 s), `porta/` e `aplicacao/` foram criados, o erro de recusa é tipado por `MotivoDeRecusa` e o listener CPSock do `wyd-server` aplica admissão, taxa e prazos com contadores por motivo (`tests/rede.rs`, `cpsock/testes_rede.rs`); a verificação pós-`N3` em loopback no Compose está na §4.6.3 da medição. A `N4` foi aplicada em 2026-12-17: `adaptador/mod.rs` e `adaptador/tokio/{mod,servidor,cliente,relogio,sonda,conexao}.rs` concentram TCP, tasks e timeouts; `transport` e `probe` viraram fachadas de reexportação; o listener CPSock consome `ListenerTokio`/`ConexaoDeRede`/`RuntimeTokio`/`EscritorTokio` sobre o perfil medido, sem duplicar regra no adaptador. A verificação em loopback pós-`N4` está na §4.6.4 da medição. A `N5` foi fechada em 2026-12-17: `tests/qualidade/guardas.rs` (5 testes) e `tests/qualidade/guardas/regras.rs` varrem `src/`, provam a fronteira de importação/camadas, o confinamento do `tokio` em `adaptador/tokio` e o teto de 300 linhas com reprovação pelo caminho do módulo. A revisão da `N4` (2026-12-18) corrigiu o prazo total do handshake (bytes durante o handshake não renovam `TimeoutHandshake`), adicionou testes de handshake lento e de serialização de escritores concorrentes, reordenou runtime/listener no CPSock, trocou `key_word` para `Acquire`/`Release`, aplicou o prazo ocioso medido à escrita do `EscritorTokio` e de `ConexaoDeRede::escrever` e cobriu EOF prematuro em `ler_exato`; após a revisão da escrita (2026-12-18), `cargo test -p wyd-net --all-targets` tem 78 testes verdes (29 lib, 17 `adaptador_tokio`, 1 carga, 5 guardas, 12 integração, 10 rede, 4 sessão), `src/` tem 35 `.rs`/2775 linhas/89 funções públicas (maior `adaptador/tokio/servidor.rs`, 273) e a cobertura da N5 (89,03% linhas/89,77% regiões, medição de 2026-12-17) foi remedida em 2026-12-19 em 91,12% linhas/91,54% regiões/91,77% funções; o plano de camadas `N0`–`N5` está concluído e não há próximo item executável desbloqueado na fila.

**Revisão da `N3` (2026-12-17, `V`):** o loop de aceite do CPSock (`cpsock/listener.rs`) espera com recuo exponencial de 50 ms até 1 s após falha de aceite, registra `result=accept_falhou` com tentativa e espera, registra `result=accept_recuperado` ao recuperar e volta ao intervalo inicial depois do sucesso; teste de roteiro em `cpsock/testes_rede.rs` prova a contenção e a recuperação. Testes com socket real em `cpsock/testes_rede.rs` provam que encerrar uma conexão devolve a vaga total e a cota por IP no limite configurado. `ConexoesPorIp` é fachada de `RegistroDeConexoes` (um só ponto de verdade) e os aliases `PRAZO_HANDSHAKE`/`OCIOSIDADE_SESSAO` apenas derivam das constantes de `PerfilDeRede`; `cpsock/testes_rede.rs` tem 10 testes. `cargo test -p wyd-net` = 68 testes na ocasião; `src/` tinha 35 `.rs`/2606 linhas/89 funções públicas (maior `dominio/taxa.rs`, 270); `cargo test -p wyd-server --all-targets` = 281 verdes (232 lib, 21 contrato, 9 e2e, 19 integração). As medições `llvm-cov` de 2026-12-17 (N4/N5) ficam abaixo como histórico; a remediação de 2026-12-19 deu 91,12% linhas/91,54% regiões/91,77% funções (1475 linhas, 131 perdidas; 1631 regiões, 138 perdidas; 231 funções, 19 perdidas).

**Revisão da `N4` (2026-12-18, `V`):** corrigiu o prazo total do handshake em `aplicacao/manter_sessao.rs` (bytes recebidos durante o handshake não renovam `TimeoutHandshake`), adicionou testes de handshake lento e de serialização de escritores concorrentes, reordenou a criação de runtime/listener no listener CPSock, trocou `key_word` para `Acquire`/`Release`, aplicou o prazo ocioso medido à escrita do `EscritorTokio` e de `ConexaoDeRede::escrever` e cobriu EOF prematuro em `ler_exato`; na ocasião, a suíte e `src/` tinham as contagens daquela revisão; no estado atual após a revisão da escrita são 78 testes (29 lib, 17 `adaptador_tokio`, 1 carga, 5 guardas, 12 integração, 10 rede, 4 sessão) e 35 `.rs`/2775 linhas/89 funções públicas (maior `adaptador/tokio/servidor.rs`, 273); `cargo test -p wyd-server --all-targets` = 281 verdes (232 lib, 21 contrato, 9 e2e, 19 integração).

**Revisão da escrita (2026-12-18, `V`):** eliminou a isenção das primitivas cruas de escrita: `Transporte::escrever_com_timeout(dados, prazo)` é a única escrita na porta; o primitivo único no socket `escrever_na_metade_com_prazo` concentra timeout e `Shutdown::Both` e é usado por `ConexaoTokio::escrever(dados, prazo)` e `EscritorTokio`; `ConexaoTokio::escritor` passou a `pub(crate)`, então o escritor público só nasce em `ConexaoDeRede` com `timeout_ocioso_ms` do perfil; `EscritorTokio::escrever_com_limite` usa `min(prazo_ocioso, limite)`, nunca mais que o perfil; `SessaoDeRede::escrever` deriva o prazo restante da fase do perfil, traduz o estouro para `Erro::Recusa { motivo, maximo }` e renova a última atividade na sessão autenticada; `drenar_saida::{enviar,drenar}` recebem `prazo` e usam `escrever_com_timeout`. `cargo test -p wyd-net --all-targets` = 78 testes (29 lib, 17 `adaptador_tokio`, 1 carga, 5 guardas, 12 integração, 10 rede, 4 sessão); `src/` tem 35 `.rs`/2775 linhas/89 funções públicas (maior `adaptador/tokio/servidor.rs`, 273); `tests/` tem 7 `.rs` (2679 linhas); quatro testes reais em `tests/adaptador_tokio.rs` cobrem o caminho bloqueado por cliente que não lê (cliente espera no máximo 2 s; a escrita com prazo de 50 ms falha em <1 s; o teste de sessão usa handshake 5 s/ocioso 50 ms para provar a fase), e três em `tests/rede.rs` cobrem prazo restante autenticado, tradução de timeout e handshake.

**Revisão da escrita no workspace (2026-12-18, `V`):** fechou o último caminho de escrita crua fora do CPSock: `adaptador/tokio/sonda.rs::{sondar,sondar_caminho}` passou a conectar com `conectar_com_prazo`, escrever por `Transporte::escrever_com_timeout` e ler por `Transporte::ler_com_timeout`, com `PerfilDeRede::medido().timeout_handshake_ms` (10 s), em thread própria com `RuntimeTokio`; `saude::sondar_prontidao` do `wyd-server` delega a `sondar_caminho(endereco, "/ready")`; os testes da sonda (`sonda.rs`, `saude/testes.rs`) e o cliente de `tests/adaptador_tokio.rs` usam o transporte em vez de escrita direta no socket. `cargo check -p wyd-net -p wyd-server -p wyd-admin --all-targets` = 0 — únicos crates do workspace que dependem de `wyd-net`; `cargo test -p wyd-net --all-targets` = 78 verdes (29 lib, 17 `adaptador_tokio`, 1 carga, 5 guardas, 12 integração, 10 rede, 4 sessão); `src/` tem 35 `.rs`/2775 linhas/89 funções públicas (maior `adaptador/tokio/servidor.rs`, 273) e `tests/` tem 7 `.rs`/2679 linhas. `cargo check --all-targets` do workspace = 0; a revisão final (2026-12-18) removeu o método obsoleto de consumo de troca de `crates/wyd-bots/tests/jogo/suporte.rs`, que quebrava o alvo de testes do `wyd-bots`, e endureceu o parser das guardas (`extern crate tokio`, `pub(crate) use`, `#[cfg(test)]` multilinha com `[T; N]` e `use` agrupado/multilinha) com testes dos ramos novos.

**Início do planejamento (2026-12-14).** As 17 perguntas de aceite foram respondidas
([`checklist-aceite-donos.md`](../../../checklist-aceite-donos.md) §3.2). O plano foi aceito em
2026-12-15 e a fase `N0` foi executada no mesmo dia.

A marcação foi por sistema (opção A da §9.1 do checklist): a linha deste sistema está marcada como aceita desde 2026-12-15.

| Decisão | Como fica neste plano |
|---|---|
| `Q2` camadas | confirmadas como escritas na §3 e na §4 |
| `Q3` fases | `N0`–`N5` e o critério de saída da §5 valem |
| `Q4` matriz | matriz reduzida: a prova é esta página, com a revisão §2 |
| `Q9` ramo | piso de 80% lido do `lcov.info`, em passo novo |
| `Q10` `tests/` | fora do denominador da cobertura, como no `wyd-db` |
| `Q11` teto | 300 linhas com guarda; nenhum arquivo acima hoje; guarda executada em `tests/qualidade/guardas.rs`/`tests/qualidade/guardas/regras.rs` (`N5`, 2026-12-17) |
| `Q13` GAP | citação por seção e item, lida em 2026-12-14 |
| `Q17` verificação | aceite documental; a validação de documento é `make doc-build` (Zensical `--strict`) na fase `N0` e no primeiro PR |
| `LNET-01` limite | medido e fechado em 2026-12-17 (`V`): escada 1–200 × 60 s × 2 em loopback no Compose, §4.6.2 de `medicoes-lnet-01-lbot-03.md`; handshake 10,085 s, ocioso 120,769 s, taxa 486–493 req/s em 1 conexão, saturação (1, 10) conexões em origem única; a `N3` congelou o perfil em `modelo/perfil.rs`, aplicou os tetos no listener CPSock do `wyd-server` e provou as recusas por motivo (§4.6.3) |

**Estado do planejamento (`V`, 2026-12-14)**

| Estado | O que |
|---|---|
| Decidido | as 17 perguntas de aceite, as fases `N0`–`N5`, o teto de 300 linhas, `LNET-01` = esperar a medição antes da `N3`, sem valor provisório, e a remoção de `reconnect`/`routing` (2026-12-14) |
| Em aberto | nenhuma decisão de dono; `LNET-01` fechada pela medição de 2026-12-17; `N3`, `N4` e `N5` fechadas em 2026-12-17; plano de camadas concluído e nenhum item executável desbloqueado na fila |
| Depende de | plano de camadas concluído (`N5` fechada em 2026-12-17); `wyd-server` consome o perfil, a admissão e o adaptador Tokio desde a `N3`/`N4` (§2.2) |

**Níveis de afirmação nesta página**

| Nível | Cobre, nesta página | Fonte |
|---|---|---|
| `P` | árvore-alvo, fases, critérios de saída | esta página |
| `H` | risco de concorrência e limite ainda não medido | §8, com o ID da lacuna |
| `V` | módulos, tamanhos e testes existentes | comando, caminho e data na §2 |
| sem marca | contrato de rede e de protocolo | páginas citadas em `Base:` |

## 1. Escopo e limites

O `wyd-net` é a camada de transporte e sessão. Ele aceita conexão, aplica limite, valida quadro
básico, mantém uma sessão única por identidade e entrega bytes ao `wyd-protocol` ou ao chamador.
Ele não autentica jogador, não executa regra de mundo e não escreve no banco.

Fronteiras preservadas:

- `wyd-protocol` define bytes; `wyd-net` transporta e enquadra.
- `wyd-server` decide login, canal e sessão de jogo; o net oferece o transporte.
- Nenhum SQL, token ou regra de item entra aqui.
- Backpressure e rate limit são política do net; não são “melhoria opcional”.

## 2. O que existe (`V`, 2026-12-14)

Comandos na raiz:

```bash
find crates/wyd-net/src -name '*.rs' -exec wc -l {} +
find crates/wyd-net/tests -type f
```

| Fato | Medição |
|---|---|
| arquivos em `src/` | 35 arquivos `.rs` (medido em 2026-12-18) |
| maior módulo | `adaptador/tokio/servidor.rs`, com 273 linhas |
| módulos acima de 300 linhas | nenhum |
| módulos de uma linha | nenhum (`reconnect` e `routing` saíram na `N0`) |
| dependência de produção | `tokio` com net, io-util, sync, rt, rt-multi-thread, time e macros, confinado a `adaptador/tokio/` (as portas, `dominio/`, `modelo/`, `porta/`, `aplicacao/`, `transport` e `probe` não importam `tokio` de produção) |
| testes | `tests/adaptador_tokio.rs` (17), `tests/qualidade/guardas.rs` (5, com `tests/qualidade/guardas/regras.rs`), `tests/integracao.rs` (12), `tests/rede.rs` (10), `tests/sessao.rs` (4) e `tests/carga.rs` (1); 78 testes verdes no crate, 29 na lib (medido em 2026-12-18) |

### 2.1 O que cada módulo já cobre

| Área | Módulo | Estado de partida |
|---|---|---|
| aceitar conexão e ler/escrever | `transport` | implementado |
| sessão única e identidade | `dominio/sessao` + `session` (compatibilidade) | política pura em `dominio`; wrapper async delega sem socket |
| validar quadro | `validacao/quadro` + `modelo/limite` + `validation` (compatibilidade) | harness local e limite puro |
| bridge com protocolo | `protocol_bridge` | implementado |
| backpressure | `dominio/pressao` + `backpressure` (compatibilidade) | política pura |
| limite de taxa | `dominio/taxa` + `rate_limit` (compatibilidade) | política pura |
| observabilidade | `observability` | implementado |
| sonda | `probe` | implementado |
| identidade e limite | `modelo/identidade`, `modelo/limite` | tipos de valor sem IO |

Os dois marcadores foram removidos em 2026-12-15 (`N0`, decisão B da §8.1): `reconnect` volta com a
sessão de jogo quando houver consumidor e contrato (a `N4` fechou o adaptador sem reintroduzi-lo);
`routing` pertence ao `wyd-server`. A matriz de limites por conexão, a concorrência medida e a lista
de erros públicos estão em `wyd-docs/docs/sistemas/wyd-net/arquitetura/componentes.md`.

### 2.2 Pontos de integração (`V`, 2026-12-14)

Medido por busca e leitura no código nesta data. Só entra o que tem arquivo e linha.

| Relação | Evidência no código | Estado |
|---|---|---|
| `net` → `protocol` | `src/protocol_bridge/mod.rs` fixa `BUILD_ALVO = 7662` e **não** importa `wyd-protocol` | a ponte é só verificação de build; byte de fio fica no protocolo |
| `server` → `net` | `crates/wyd-server/src/adaptador/entrada/http/saude.rs` reexporta `wyd_net::probe::{sondar, sondar_caminho, status_ok}` e `sondar_prontidao` delega a `sondar_caminho(endereco, "/ready")`; `cpsock/{rede,listener,servidor,conexao,selecao}.rs` consomem `wyd_net::adaptador::tokio` e `wyd_net::aplicacao::aceitar_conexao::ControleDeConexoes`; `Cargo.toml` declara `wyd-net` | sonda + transporte real do CPSock |
| `server` → socket de login | `cpsock/servidor.rs` ainda abre o `std::net::TcpListener` do canal; `cpsock/listener.rs` o entrega a `RuntimeTokio::listener_de_std`/`ListenerTokio` e cada conexão admitida vira `ConexaoDeRede` sobre `ConexaoTokio`; `leitura.rs` lê pelo `ConexaoDeRede` | o login usa o adaptador Tokio do `wyd-net` desde a `N4` (o bind TCP do processo fica no `bootstrap`/`servidor.rs`) |
| `net` → Tokio e `std` | `src/adaptador/tokio/{servidor,cliente,conexao,relogio}.rs` usam `tokio`; `src/transport/mod.rs` e `src/probe.rs` são fachadas de reexportação; `probe` delega à sonda em `src/adaptador/tokio/sonda.rs` | IO de produção confinado ao adaptador Tokio; a sonda usa `Transporte` com o prazo de handshake do perfil, sem `TcpStream` cru |

**O que a doc dizia e o código mostra após a `N4`.** A §7 chama o `wyd-server` de principal consumidor
do crate. Desde a `N3`/`N4` (2026-12-17) o `wyd-server` consome a sonda, o perfil medido
(`RedeCpsock`), a admissão (`ControleDeConexoes`) e o adaptador Tokio no listener CPSock
(`ListenerTokio`, `ConexaoDeRede`, `RuntimeTokio`, `EscritorTokio`); o bind TCP continua no
`bootstrap`/`cpsock::servir_listener`, e o `tokio` de produção do `wyd-net` mora em `adaptador/tokio`.

## 3. Regras de organização (`P`)

| Regra | Forma no `wyd-net` |
|---|---|
| uma responsabilidade por arquivo | sessão não abre socket; transporte não decide identidade |
| dependência aponta para dentro | `dominio` não importa `tokio`; `aplicacao` não importa adaptador concreto |
| porta antes do driver | transporte, relógio e métricas são traits; Tokio é adaptador |
| sessão única é invariante | a decisão de sessão pertence ao domínio, com teste de concorrência |
| limite explícito | tamanho, taxa, fila e prazo têm constante nomeada e teste de fronteira |
| sem `sleep` em teste | usar relógio controlado ou canal de sincronização |
| erro por camada | erro de IO não vaza como erro de protocolo; cada camada traduz |
| teto de 300 linhas | `session/mod.rs` é o primeiro candidato a pasta por estado |
| nomes em português | `Sessao`, `Transporte`, `PoliticaDeTaxa`, `FilaDeSaida` |

### 3.1 Teto de arquivo e exceção declarada

Não há exceção ao teto de 300 linhas nesta proposta: o maior módulo tem 270 linhas
(`dominio/taxa.rs`), abaixo do teto, e a divisão de `sessao` é por estado, não por conveniência. O alvo de leitura é **150 linhas**
(`Q18` = A): passar de 150 não reprova arquivo; reprova só o teto de 300, pela guarda da fase `N5`, executada em 2026-12-17 em `tests/qualidade/guardas.rs` (com `tests/qualidade/guardas/regras.rs`): a varredura real de `src/` passa sem violação e a árvore sintética prova 300 aceito e 301/302 reprovados pelo nome (`src/dominio/grande.rs (301 linhas)`, `src/dominio/grande2.rs (302 linhas)`).

## 4. Árvore-alvo (`P`)

```text
crates/wyd-net/src/
├── lib.rs                     reexports públicos
├── erro.rs                    erro de rede, com origem por camada
├── modelo/                    tipos de valor sem IO
│   ├── identidade.rs
│   ├── limite.rs
│   └── endereco.rs
├── dominio/                   política pura
│   ├── sessao.rs
│   ├── taxa.rs
│   └── pressao.rs
├── porta/                     contratos
│   ├── transporte.rs
│   ├── relogio.rs
│   └── metricas.rs
├── aplicacao/                 coordenação
│   ├── aceitar_conexao.rs
│   ├── manter_sessao.rs
│   └── drenar_saida.rs
├── adaptador/
│   ├── tokio/                 TCP, tarefas e timeout
│   │   ├── servidor.rs
│   │   ├── cliente.rs
│   │   └── relogio.rs
│   ├── protocolo/             ponte de quadro, sem depender do crate
│   │   └── quadro.rs
│   └── observabilidade/       contadores e log
│       └── metricas.rs
└── validacao/                 limites de quadro e de conexão
    └── quadro.rs
```

Aplicada em 2026-12-17 (`N4`): além da árvore-alvo, `adaptador/mod.rs` e
`adaptador/tokio/{mod,servidor,cliente,relogio,sonda,conexao}.rs` existem; `transport` e `probe` são
fachadas de reexportação. A ponte `adaptador/protocolo` troca bytes de quadro e **não** importa o crate
`wyd-protocol`: o contrato de bytes é do protocolo, e o net não interpreta payload. O checksum também é do protocolo;
o net recusa quadro grande, curto ou lento.

| Camada | Responsabilidade | Limite |
|---|---|---|
| `modelo` | identidade, endereço e limite | não abre socket |
| `dominio` | sessão única, taxa e pressão | não importa Tokio nem relógio do sistema |
| `porta` | transporte, relógio e métricas | não conhece TCP nem driver |
| `aplicacao` | aceitar, manter e drenar | não abre listener diretamente |
| `adaptador/tokio` | TCP, tasks e timeout | não decide identidade |
| `validacao` | limite de quadro e conexão | não interpreta payload de jogo |

### 4.1 Mapa de migração (`P`)

Uma linha por módulo de hoje. “Origem” é o que existe (`V`, §2); “destino” é arquivo da árvore de §4.

| Origem (hoje) | Destino | O que muda |
|---|---|---|
| `lib.rs` | `lib.rs` | reexports públicos |
| `session/mod.rs` | `dominio/sessao.rs` + `aplicacao/manter_sessao.rs` | política pura e caso de uso |
| `transport/mod.rs` | `porta/transporte.rs` + `adaptador/tokio/{servidor,cliente}.rs` | porta antes do driver |
| `validation/mod.rs` | `modelo/limite.rs` + `validacao/quadro.rs` | limite tipado e validação de quadro |
| `backpressure/mod.rs` | `dominio/pressao.rs` + `aplicacao/drenar_saida.rs` | fila e política separadas |
| `rate_limit/mod.rs` | `dominio/taxa.rs` | política pura |
| `protocol_bridge/mod.rs` | `adaptador/protocolo/quadro.rs` | ponte é adaptador, não domínio |
| `observability/mod.rs` | `adaptador/observabilidade/metricas.rs` | métrica concreta |
| `probe.rs` | `adaptador/tokio/sonda.rs` (reexportado por `probe.rs`) | sonda é entrada de transporte e usa `Transporte`/`PerfilDeRede` |
| `reconnect/mod.rs` | removido (decisão de 2026-12-14) | reconexão volta com a sessão de jogo quando houver consumidor/contrato; não foi reintroduzida na `N4` |
| `routing/mod.rs` | removido (decisão de 2026-12-14) | rota pertence ao servidor |
| `error/mod.rs` | `erro.rs` | um erro por camada |

## 5. Passos

| Fase | Atividades | Critério de saída |
|---|---|---|
| `N0` verdade — **feito (2026-12-15)** | aplicar a remoção de `reconnect` e `routing` (2026-12-14); medir concorrência e limites atuais; listar erros públicos | nenhum módulo de uma linha; matriz de limite por conexão e erros públicos em `componentes.md` |
| `N1` testes primeiro — **feito (2026-12-15)** | teste de duas conexões com a mesma identidade em `tokio::join!`, fila fechada preservando pendentes, taxa excedida, quadro inválido, timeout tipado com `ler_com_timeout`, desligamento com EOF e escrita/leitura real; 6 testes novos em `tests/integracao.rs` | `cargo test -p wyd-net` verde (34 testes: 21 lib, 12 integração, 1 carga); teste de concorrência sem `sleep` arbitrário |
| `N2` domínio — **feito (2026-12-15)** | extrair `modelo/`, sessão, taxa e pressão pura; remover `tokio` do domínio | `dominio/{sessao,taxa,pressao}` e `modelo/{identidade,limite}` criados; `cargo test -p wyd-net` verde (36 testes: 23 lib, 12 integração, 1 carga); `tokio` fora de `dominio/`/`modelo/`; regra de sessão testada sem socket (2 testes síncronos) |
| `N3` portas e aplicação — **feito (2026-12-17)** | criar traits de transporte/relógio/métricas (`porta/`); mover aceitar, manter e drenar para `aplicacao/`; congelar o perfil medido em `modelo/perfil.rs`; aplicar os tetos no listener CPSock do `wyd-server` (`RedeCpsock`, `listener.rs`) com recusa tipada e contador por motivo em `/metrics`; manter o HTTP `/health` sem o teto de 10 para não quebrar o job `bots_carga` (64 conexões) | `porta/{transporte,relogio,metricas}` e `aplicacao/{aceitar_conexao,manter_sessao,drenar_saida}` com dublês; `tests/rede.rs` (6 testes) e `cpsock/testes_rede.rs` (6 testes na `N3`; 10 no estado atual com sonda UDP, recuo de aceite e liberação de vaga/cota) provam `TooManyPerIp`, `TooManyTotal`, `RateLimited`, `TimeoutHandshake` e `TimeoutIdle`; 50 testes verdes em `wyd-net` na `N3` (78 no estado atual após a revisão da escrita em 2026-12-18); cobertura das novas unidades medida com `llvm-cov` (lib + `tests/rede`) |
| `N4` adaptador Tokio — **feito (2026-12-17)** | criar `adaptador/mod.rs` e `adaptador/tokio/{mod,servidor,cliente,relogio,sonda,conexao}.rs`; mover TCP, tasks e timeouts para o adaptador; fazer `transport`/`probe` reexportarem e o listener CPSock do `wyd-server` consumir `ListenerTokio`/`ConexaoDeRede`/`RuntimeTokio`/`EscritorTokio` sobre `PerfilDeRede::medido`, sem regra duplicada; manter a bridge do protocolo separada | 63 testes verdes na `N4` (78 no estado atual após a revisão da escrita em 2026-12-18: 29 lib, 17 `adaptador_tokio`, 12 integração, 10 rede, 4 sessão, 1 carga), com motivo tipado asserido em sockets reais (`TooManyPerIp`, `TooManyTotal`, `TimeoutHandshake`, `TimeoutIdle`, `RateLimited`) e caminho feliz; 223 testes na lib e 20 no contrato do `wyd-server`; 10 em `cpsock` do `wyd-bots`; cobertura `llvm-cov` de 89,03% de linhas/89,77% de regiões e novos módulos `servidor` 95,15%, `cliente` 90,91%, `conexao` 76,27%, `relogio` 100%, `sonda` 100% linhas; loopback pós-`N4` na §4.6.4 (bots, recusas/timeouts e HTTP sem erro); nenhum `use tokio` de produção fora de `adaptador/tokio` |
| `N5` guarda e documentação — **feito (2026-12-17)** | criar teste de importação/fronteira; criar guarda de 300 linhas que reprova por nome o módulo acima do teto; atualizar métricas, plano de testes e limites | `tests/qualidade/guardas.rs` (5 testes) e `tests/qualidade/guardas/regras.rs` criados: a varredura real de `src/` (35 `.rs`) prova ausência de violação de importação/camada, `tokio` de produção confinado a `adaptador/tokio`, nenhum IO/relógio fora do adaptador e nenhum dos 35 módulos acima de 300 (maior `adaptador/tokio/servidor.rs`, 286 na N5; 273 no estado atual); árvore sintética prova reprovação pelo caminho e linha (`src/modelo/ruim.rs:1`, `src/dominio/ruim.rs:1`, `src/porta/ruim.rs:1`, `src/aplicacao/ruim.rs:1`, `src/adaptador/tokio/ruim.rs:1`, `src/protocol_bridge/ruim.rs:1`), comentário de linha e de bloco e `#[cfg(test)]` no meio do arquivo ignorados, `use` agrupado/multi-linha lido, e teto 300 aceito/301 e 302 reprovados (`src/dominio/grande.rs (301 linhas)`); `cargo test -p wyd-net` verde com 68 testes na `N5` (78 no estado atual: 29 lib, 17 `adaptador_tokio`, 1 carga, 5 guardas, 12 integração, 10 rede, 4 sessão); `cargo test -p wyd-server --lib` 223, `--test contrato` 20 e `cargo test -p wyd-bots --test cpsock` 10 verdes; `cargo clippy -p wyd-net --all-targets -- -D warnings` verde; cobertura `llvm-cov` da N5 de 2026-12-17 em 89,03% de linhas/89,77% de regiões/89,86% funções (1377 linhas, 151 perdidas; 1505 regiões, 154 perdidas; remedida em 2026-12-19 em 91,12% linhas/91,54% regiões/91,77% funções); nenhum arquivo de `src/` alterado na N5; plano `N0`–`N5` concluído e sem próximo item executável desbloqueado | `cargo test -p wyd-net` e `cargo test -p wyd-server` verdes; nenhum módulo acima de 300 |

### 5.1 Documentação que acompanha o código

A mudança de código e a página dona saem no mesmo PR. Documento desatualizado reprova a entrega; a
fase só fecha com o dono do número refletindo o crate.

| Documento | O que registra | Quando atualizar |
|---|---|---|
| [`métricas`](../../../wyd-ops/docs/planos/metricas.md) e o §6 deste plano | módulos, linhas e testes medidos; níveis, alvos e piso de cobertura | toda fase que mover, dividir ou criar teste |
| [`componentes`](../../../../wyd-docs/docs/sistemas/wyd-net/arquitetura/componentes.md) | fronteira e mapa de módulos | toda fase que mudar camada ou nome público |
| [`requisitos`](../specs/requisitos.md) | RF/RNF do transporte e da sessão | toda mudança de contrato público |
| [`lacunas`](../../lacunas.md) | `LNET-01` e decisões do dono | toda decisão fechada ou medição nova |

## 6. Testes e cobertura

| Nível | Onde | O que prova |
|---|---|---|
| unidade | `#[cfg(test)]` no domínio | sessão única, taxa e fila cheia sem socket |
| contrato | `tests/integracao/` | transporte aceita, lê, escreve e fecha com erro tipado |
| integração | `tests/integracao/` | transporte real em loopback mantém a sessão e a fila |
| concorrência | `tests/integracao/` | duas conexões com a mesma identidade não coexistem |
| carga | `tests/carga.rs` | limite de conexões e fila não travam o processo |
| negativa | validação | quadro grande, curto e lento são recusados; checksum é do `wyd-protocol` |
| desligamento | integração | drenar a fila e fechar sem perder mensagem aceita |
| guarda | `tests/qualidade/guardas.rs` (com `tests/qualidade/guardas/regras.rs`) | fronteira de importação/camada, `tokio` confinado a `adaptador/tokio`, IO/relógio fora do adaptador, teto de 300 em `src/` reprovado pelo nome do módulo (300 aceito; 301/302 reprovados), com `use` agrupado/multi-linha e comentário de bloco lidos |
| aceite e limites | `cpsock/listener.rs` + `cpsock/testes_rede.rs` (no `wyd-server`) | erro persistente de aceite contido com recuo de 50 ms–1 s, log e recuperação; socket real devolve vaga total e cota por IP no limite configurado |
| e2e (não se aplica) | — | não há processo próprio; a prova real é o e2e de login do `wyd-server` |

Não usar `sleep` para sincronizar. Preferir canal, `Notify` ou relógio de teste.

Metas de cobertura: **85% de linha** e **80% de ramo** no crate; **100% das funções públicas de
política** (sessão, taxa e fila) e **100% dos caminhos de erro** do transporte. Medir
com `cargo llvm-cov -p wyd-net`; o teste de carga tem alvo próprio e não substitui cobertura de
regra. **Medido em 2026-12-17 (`N4`/`N5`; contagens atualizadas em 2026-12-18 após a revisão da escrita):**
`cargo test -p wyd-net --all-targets` = 78 testes verdes (29 lib, 17 `adaptador_tokio`, 1 carga, 5 `guardas`, 12
integração, 10 rede, 4 sessão); cobertura manual com `RUSTFLAGS="-Cinstrument-coverage"` +
`llvm-profdata`/`llvm-cov report` sobre os 7 binários (lib + 6 alvos), medida em 2026-12-17 antes da
revisão da `N4`: `src/` com **89,03% de linhas / 89,77% de regiões / 89,86% de funções** (1377 linhas, 151
perdidas; 1505 regiões, 154 perdidas) e `adaptador/tokio` com 326/365 linhas (89,32%); por módulo novo:
`servidor` 95,15%, `cliente` 90,91%, `conexao` 76,27%, `relogio` 100%, `sonda` 100% de linhas (medição manual
histórica, antes da revisão da `N4`). A cobertura `cargo llvm-cov -p wyd-net --all-targets --summary-only --fail-under-lines 85`
remedida em 2026-12-19 é **91,12% de linhas / 91,54% de regiões / 91,77% de funções** (1475 linhas, 131
perdidas; 1631 regiões, 138 perdidas; 231 funções, 19 perdidas); as revisões
da `N4`, da escrita e a revisão no workspace (2026-12-18) alteraram `aplicacao/{manter_sessao,drenar_saida}.rs`, `porta/transporte.rs`, `adaptador/tokio/{conexao,servidor,sonda}.rs`, o listener CPSock e os testes da sonda, adicionaram 11 testes e rotearam a sonda pelo transporte. `tests/` tem 7 `.rs` (2679 linhas). O piso aplicado no CI, o recorte e o que fica fora da conta
estão em [`medicao-de-cobertura-dos-oito.md`](../../../medicao-de-cobertura-dos-oito.md) §2 e §3.

## 7. Variáveis de ambiente e contratos

**Variáveis de ambiente:** nenhuma. O `wyd-net` não lê `.env` nem `std::env`; recebe configuração
por struct no bootstrap do chamador. Porta, limite de conexão, fila e prazo são campos tipados, e
não variáveis escondidas no adaptador. O limite é por canal e entra no campo tipado; o **valor** foi medido em `LNET-01` (2026-12-17, §4.6.2 de
`medicoes-lnet-01-lbot-03.md`) e é congelado em `modelo/perfil.rs::PerfilDeRede::medido`, configurável pelo
chamador e aplicado pela `N3` em `porta/`/`aplicacao/` e no listener CPSock do `wyd-server` com recusa
tipada por motivo; o HTTP `/health` fica fora desse teto para preservar o job `bots_carga` (64 conexões). O dono das variáveis é o `wyd-server`, que as documenta no
`.env.example` com propósito, formato e uso.

- Nenhuma porta, tamanho de fila ou prazo fica hardcoded no adaptador; valores vêm de configuração.
- O `wyd-server` é o principal consumidor. Mudança de trait pública exige teste de composição.
- Logs não incluem payload de jogador, token ou endereço pessoal; usar identificador de sessão.

## 8. Riscos e decisões abertas (`H`/`P`)

| Risco/decisão | Efeito | Mitigação |
|---|---|---|
| reintroduzir `reconnect`/`routing` sem contrato | capacidade prometida e inexistente | removidos em 2026-12-14 (§8.1); só voltam com consumidor e teste |
| mover sessão para adaptador | regra presa ao Tokio | `N2` antes de `N4` |
| teste de concorrência com `sleep` | falha intermitente | sincronização por canal e prazo; recusas/timeouts reais asseridos em `tests/adaptador_tokio.rs` |
| fila sem limite | memória cresce com cliente lento | limite de fila e métrica de descarte |
| timeout global | fechar conexão saudável | prazo por operação e teste de borda |

Decisões do dono: as 17 perguntas foram respondidas em 2026-12-14 — o registro está em
[`checklist-aceite-donos.md`](../../../checklist-aceite-donos.md) §3.1. A decisão de `reconnect`/`routing` foi tomada pelo dono em 2026-12-14 e está na §8.1.

### 8.1 Decisão registrada — `reconnect` e `routing`

- **Pergunta:** `reconnect/mod.rs` e `routing/mod.rs` têm 1 linha cada. Eles viram contrato com teste
  ou saem do crate? A fase `N0` pede a decisão; o dono decidiu em 2026-12-14 pela opção B, registrada
  abaixo e aplicada na `N0`.
- **Opções:**

| Opção | O que muda | Custo e risco |
|---|---|---|
| A — contrato para `reconnect`, remover `routing` | reconexão vira política com prazo e orçamento, testada sem socket; rota fica no servidor | cria contrato para um consumidor que ainda não existe; `routing` sai agora |
| B — remover os dois | some a promessa; reconexão nasce quando o servidor tiver sessão de jogo | menos código hoje; reconexão nasce quando houver consumidor/contrato (a `N4` fechou o adaptador sem reintroduzi-la) |
| C — manter os dois com contrato | as duas capacidades passam a existir e a ser testadas | dois contratos sem consumidor medido; risco de regra que ninguém usa |

- **Recomendada: B. Escolhida: B (2026-12-14).** Efeito: os dois arquivos saem do crate; a reconexão
  volta com a sessão de jogo quando houver consumidor/contrato (a `N4` fechou o adaptador sem
  reintroduzi-la) e `routing` fica no servidor. Custo aceito: a política de reconexão entra mais tarde,
  com mais escopo lá.
- **Aplicada em 2026-12-15 (`N0`):** `src/reconnect/` e `src/routing/` removidos de `lib.rs` e do crate.

## 9. Alinhamento com o jogo

- `canais-e-cidadania.md` define servidor × canal; o net não escolhe canal, só entrega a sessão
  ao servidor.
- Login, personagem, cena e combate são payloads do protocolo; o net não interpreta regra.
- Mapas, NPCs, mobs e itens não entram no net; apenas tráfego de bytes.
- Sessão única precisa respeitar a identidade de conta/personagem definida pelo servidor.
- Classes, skills, quests, itens, economia e progressão não são interpretados pelo net; mapas,
  NPCs e mobs entram só como identificadores de sessão. Não há raça jogável. As regras ficam no
  `wyd-core`/`wyd-sim`/`wyd-db`.

**Herança dos três pilotos:** camadas e fronteira (§3/§4), mapa de migração (§4.1) e citação de GAP
por seção e item (`Q13` = A) são exigência deste plano. A auditoria de organização de `wyd-db`,
`wyd-admin` e `wyd-portal` é referência de leitura, não cópia.

**GAPs do inventário aplicáveis (`GAP_INVENTORY`, lido em 2026-12-14):** o `GAP_INVENTORY` cobre DB/admin/portal, não este crate. Valem
como dívida transversal: `wyd-portal`, “Próximos passos medidos” item 3 (cobertura de 85% e testes
de integração pendentes); `wyd-admin`, “Gaps / pendências” 5; `wyd-portal`, “Gaps / pendências” 5;
e `wyd-db`, “Gaps / pendências” 10 (teto de 300 linhas). O débito próprio é `LNET-01` (medição de
limites de fio), que não pode ser substituído por número inventado. O dono decidiu em 2026-12-14
(reposto) esperar a medição antes da `N3`, com `wyd-bots` em loopback contra o server no Compose, e na
segunda rodada escolheu a opção A da §9.1 do checklist: a janela de carga é dele, com `wyd-bots` +
`wyd-ops`; não há valor provisório. Destrava a `N3` com valor medido.

## 10. Definição de pronto e o que não entra

Pronto quando: domínio não depende de Tokio, adaptador é substituível, limites têm teste,
sessão única é provada sob concorrência e `reconnect`/`routing` têm decisão explícita.

Não entra: autenticação, banco, regra de combate, mundo, item, chat ou protocolo novo.
