> Pergunta: "quais contratos o `wyd-net` tem com `wyd-protocol`, `wyd-core`, `wyd-server` e banco, e o que cada um garante?"
> Público: Desenvolvedor do `wyd-net` e dos sistemas vizinhos
> Dono: equipe do wyd-net

**Estado:** implementado até a `N5` (2026-12-17).
O crate tem 35 arquivos `.rs` em `src/` (2775 linhas) e **89 funções públicas** (medido em 2026-12-18); a `N2` extraiu `modelo/` e `dominio/` puros sem Tokio, a `N3` criou `porta/` e `aplicacao/` com o perfil medido de `LNET-01`, a `N4` adicionou `adaptador/tokio` (TCP, runtime, relógio, sonda e fachada `ConexaoDeRede`), consumido pelo listener CPSock do `wyd-server`, e a `N5` adicionou a guarda de importação/300 linhas em `tests/guardas.rs` + `tests/guardas/regras.rs` (78 testes verdes no estado atual, 68 na `N5`, cobertura da N5 de 2026-12-17 em 89,03% linhas/89,77% regiões, não remedida após as revisões em 2026-12-18; plano `N0`–`N5` concluído e sem próximo item executável desbloqueado). A revisão da `N4` (2026-12-18) corrigiu o prazo total do handshake, adicionou testes de handshake lento e de serialização de escritores concorrentes, reordenou runtime/listener no CPSock, trocou `key_word` para `Acquire`/`Release`, aplicou o prazo ocioso medido à escrita do `EscritorTokio` e de `ConexaoDeRede::escrever` e cobriu EOF prematuro em `ler_exato`. A revisão da escrita (2026-12-18) fechou a isenção da escrita crua: a porta `Transporte` só expõe `escrever_com_timeout(dados, prazo)`, o primitivo único `escrever_na_metade_com_prazo` é compartilhado por `ConexaoTokio::escrever(dados, prazo)` e `EscritorTokio`, `ConexaoTokio::escritor` passou a `pub(crate)`, `EscritorTokio::escrever_com_limite` usa `min(prazo_ocioso, limite)` e `SessaoDeRede::escrever` deriva o prazo restante da fase. A revisão no workspace (2026-12-18) fechou também a sonda: `sondar`/`sondar_caminho` usam `conectar_com_prazo` e `Transporte::escrever_com_timeout`/`ler_com_timeout` com `PerfilDeRede::medido().timeout_handshake_ms`, e os testes da sonda e de `tests/adaptador_tokio.rs` não usam escrita crua; `cargo check -p wyd-net -p wyd-server -p wyd-admin --all-targets` = 0. A revisão da `N3` (2026-12-17) fechou o recuo de aceite do listener CPSock (50 ms–1 s, logado e com recuperação testada), provou em socket real a liberação de vaga/cota por IP no limite, reduziu `ConexoesPorIp` a fachada de `RegistroDeConexoes` e documentou os aliases de timeout derivados de `PerfilDeRede`; o handshake real continua bloqueado por `LPRT-03`/`LPRT-06` (fechadas como decisão de escopo/registro em 2026-12-16; a captura real do `WYD.exe` segue operacional pendente). A tabela descreve a fronteira acordada e o ponto onde o código a realiza.

Esta página é a **consulta rápida** dos contratos entre sistemas. O detalhe de unidade de código é de
[componentes](../arquitetura/componentes.md); o que o `wyd-protocol` garante do fio é do contrato do codec
dele. Aqui ficam só a direção, a garantia e o dono de cada elo.

## 1. Contratos com os vizinhos

| # | Contrato | Direção | Garantia | Dono | Estado |
|---|---|---|---|---|---|
| N1 | `decode`/`encode` do codec | net → `wyd-protocol` | buffer completo por conexão; bytes crus não saem do crate | `wyd-protocol` | decidido (`LPRT-18`) |
| N2 | reação a erro de codec | net decide | classificação é do codec; recuperar ou fechar é da conexão | `wyd-net` | decidido (`LPRT-13`) |
| N3 | `Type` desconhecido | net decide | log, descarte ou encerramento é política da conexão; não há queda automática | `wyd-net` | decidido (`LPRT-08`) |
| N4 | ordem entre mensagens | net garante | FIFO por conexão, sem paralelismo de despacho | `wyd-net` | decidido (`LPRT-12`) |
| N5 | entrega ao `wyd-core` | net → core | mensagem tipada e validada em faixa; nenhum offset cru atravessa | `wyd-core` | proposto |
| N6 | limite, timeout de leitura/escrita e rate-limit | net decide | balde por conexão, teto por IP, teto por shard, timeout por fase/escrita; recusa tipada `Erro::Recusa` + `MotivoDeRecusa` para leitura/escrita de sessão, `Erro::Timeout` na conexão crua com prazo, contador por motivo e fechamento | `wyd-net` | política decidida (`Q-NET-1` = A); valores medidos em `LNET-01` (2026-12-17), aplicados pela `N3` no listener CPSock, transportados pelo adaptador Tokio desde a `N4` e fechados na escrita em 2026-12-18 |
| N7 | versão de protocolo na sessão | net impõe | build 7662 aceito; qualquer outro build é recusado com erro tipado | `wyd-net` + `wyd-client` | decidido e implementado no CPSock (`validar_versao`/`PROTOCOL_VERSION`) |

N1–N4 vêm de decisões do `wyd-protocol`: o `wyd-net` as consome e não as reabre. N5 é proposta desta abertura; N6 tem política fechada, números medidos em 2026-12-17, aplicação em `porta/`/`aplicacao/` + CPSock desde a `N3` e transporte pelo adaptador Tokio desde a `N4`; N7 está decidida e implementada no CPSock.

## 2. Sessão e versão

| Regra | Efeito | Onde foi decidido |
|---|---|---|
| build-alvo 7662 | handshake aceita só esse build; outro recebe erro tipado | `LNET-02`, `Q-NET-2` = A |
| uma sessão viva por conta | segunda conexão da mesma conta é recusada | `LNET-03`, `R6`/`D9`/`ux_session_viva_por_conta` |
| queda libera a conta | fechamento limpa a sessão e permite nova conexão | `LNET-03` |
| sem tabela de compatibilidade | não existe negociação de versão nem lista de builds suportados | `LNET-02` |

A sessão de jogo **não** é persistida por este sistema: `game.session` é do `wyd-db`; o `wyd-net` mantém
apenas o estado da conexão viva.

## 3. Limites e backpressure

A política é a **A** do `Q-NET-1`, formalizada no [ADR-NET-0001](../arquitetura/adr/adr-net-0001-politica-de-limites.md):
balde por conexão, teto por IP, teto por shard, timeout de handshake e timeout ocioso, com recusa tipada,
contador por motivo e fechamento.

Os números foram medidos em 2026-12-17 em loopback no Compose
(`planejamento-0.1.0/wyd-ops/docs/planos/medicoes-lnet-01-lbot-03.md` §4.6.2): handshake 10,085 s, ocioso
120,769 s, taxa sustentada 486–493 req/s por conexão em 1 conexão, saturação no par (1, 10) conexões em
origem única, 0 recusas na medição. A `N3` congelou o perfil (`PerfilDeRede::medido`), aplicou-o ao
listener CPSock do `wyd-server` e provou as recusas por motivo em `tests/rede.rs` e
`cpsock/testes_rede.rs`; a verificação pós-`N3` está na §4.6.3 (login 90 ms, 11ª conexão recusada com
`TooManyTotal`, handshake 10,001 s com `TimeoutHandshake`, carga HTTP sem regressão). A `N4` transportou
essas recusas e prazos por `adaptador/tokio`, com 17 testes em sockets reais em `tests/adaptador_tokio.rs` (incluindo escrita bloqueada por cliente que não lê em `EscritorTokio`, `ConexaoDeRede::escrever`, `SessaoDeRede::escrever` e `ConexaoTokio::escrever(dados, prazo)`, com prazo de 50 ms e falha em <1 s)
e verificação pós-`N4` na §4.6.4 (log 208 ms, 11ª conexão `TooManyTotal`, handshake 10,003 s, ocioso
120,012 s e escada HTTP sem erros). A `N5` fechou em 2026-12-17 a guarda de importação/camadas, o
confinamento do `tokio` em `adaptador/tokio` e o teto de 300 linhas em `src/` (5 testes de guarda +
regras puras; 78 testes verdes no estado atual (68 na `N5`) e cobertura da N5 de 2026-12-17, não remedida após as revisões em 2026-12-18), concluindo o plano
`N0`–`N5`. O HTTP `/health` fica fora do teto de 10 para preservar o job `bots_carga` (64 conexões);
overflow de saída fecha a conexão com erro tipado, sob a mesma política. Na revisão da `N3`
(2026-12-17), o recuo de aceite do listener CPSock (50 ms–1 s, log com tentativa/espera e
`result=accept_recuperado`) ficou coberto por teste de roteiro e por sockets reais que provam a devolução
de vaga total e cota por IP no limite configurado em `cpsock/testes_rede.rs` (10 testes); `ConexoesPorIp`
delega a `RegistroDeConexoes` e os aliases `PRAZO_HANDSHAKE`/`OCIOSIDADE_SESSAO` derivam das constantes
donas de `PerfilDeRede`.

## 4. Observabilidade

`/metrics` expõe conexões abertas, bytes por sentido, erros por classe, timeouts e recusas por motivo; o log
carrega só metadados. Payload, credencial e PII nunca entram em log (`AGENTS.md` §5, item 7; `LNET-04`). Nomes de métrica são implementação, não contrato público.

## 5. O que não é deste contrato

| Assunto | Dono |
|---|---|
| layout do fio, cabeçalho, ofuscação, checksum e catálogo de `Type` | `wyd-protocol` |
| regra de jogo, tick, combate, cena e IA | `wyd-core` / `wyd-sim` |
| topologia de processo, canal e lifecycle | `wyd-server` |
| persistência de sessão e de conta | `wyd-db` (`game.session`) |
| kick, broadcast e manutenção de processo | `wyd-admin` → `wyd-server` (`LAC-ADM-03`) |

O `wyd-net` **não** interpreta payload e **não** decide o que a mensagem significa; se um consumidor
precisa de offset, o contrato N5 está incompleto.
