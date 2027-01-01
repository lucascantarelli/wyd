# `wyd-net` — lacunas e decisões pendentes (registro único)

> **Estado: registro vivo (2027-01-01).** Este é o **único** lugar onde uma lacuna do `wyd-net` tem
> dono, impacto e estado. `LNET-02` fechou em 2026-11-23 pela decisão do dono (`Q-NET-2` = A) e
> `LNET-03` na mesma data pela regra já fixada fora daqui; `LNET-04` fechou na mesma data por
> **regra vigente** (`X10`, `LAC-POR-06` e `AGENTS.md` §5, item 7), sem escolha do usuário. `Q-NET-1` = A
> fixou a **política** de limites em 2026-11-23, formalizada em `ADR-NET-0001` (aceito em 2026-11-25);
> `LNET-01` foi **medida e fechada em 2026-12-17** em loopback no Compose (escada 1/10/25/50/100/200
> conexões × 60 s × 2 execuções, timeouts 10,085 s/120,769 s; ver
> [`medicoes-lnet-01-lbot-03.md`](../../wyd-ops/docs/planos/medicoes-lnet-01-lbot-03.md) §4.6.2). A `N3`
> do plano de camadas foi fechada em 2026-12-17: `modelo/perfil.rs` congela o perfil medido,
> `porta/{transporte,relogio,metricas}` e `aplicacao/{aceitar_conexao,manter_sessao,drenar_saida}`
> foram criados, `Erro::Recusa` + `MotivoDeRecusa` identificam a recusa e o listener CPSock do
> `wyd-server` (`RedeCpsock`, `listener.rs`) aplica admissão, taxa e prazos com contadores por motivo
> em `/metrics`; o HTTP `/health` fica fora do teto de 10 para preservar o job `bots_carga` (64
> conexões). A `N4` foi fechada em 2026-12-17: `adaptador/mod.rs` e
> `adaptador/tokio/{mod,servidor,cliente,relogio,sonda,conexao}.rs` concentram TCP, tasks e timeouts,
> `transport`/`probe` reexportam o adaptador e o listener CPSock do `wyd-server` consome
> `ListenerTokio`/`ConexaoDeRede`/`RuntimeTokio`/`EscritorTokio` sobre o perfil medido, sem duplicar
> regra no adaptador; a verificação pós-`N4` em loopback está na §4.6.4 da medição (bots,
> `TooManyTotal`, `TimeoutHandshake`, `TimeoutIdle` e HTTP sem erros). A `N5` foi fechada em 2026-12-17:
> `tests/qualidade/guardas.rs` (5 testes) e `tests/qualidade/guardas/regras.rs` guardam a fronteira de importação/camadas, o
> confinamento do `tokio` em `adaptador/tokio` e o teto de 300 linhas de `src/`. A revisão da `N4`
> (2026-12-18) corrigiu o prazo total do handshake (bytes durante o handshake não renovam
> `TimeoutHandshake`), adicionou testes de handshake lento e de serialização de escritores concorrentes,
> reordenou a criação de runtime/listener no listener CPSock, trocou `key_word` para `Acquire`/`Release`,
> aplicou o prazo ocioso medido (120 s) à escrita do `EscritorTokio` e de `ConexaoDeRede::escrever` e cobriu EOF prematuro em `ler_exato`;
> o prazo de escrita reutiliza `timeout_ocioso_ms` de `LNET-01` (sem número nem lacuna novos);
> a suíte tem 78 testes verdes (29 lib, 17 `adaptador_tokio`, 12 integração, 10 rede, 4 sessão, 1 carga) e
> 35 `.rs` em `src/` (2775 linhas; maior `adaptador/tokio/servidor.rs`, 273); a cobertura `llvm-cov` remedida em 2026-12-18 está
> em 91,12% de linhas/91,54% de regiões (1475 linhas, 131 perdidas; 1631 regiões, 138 perdidas); a revisão da `N3` (2026-12-17) fechou o recuo
> de aceite do CPSock (50 ms–1 s, logado e com recuperação testada) e a prova em socket real de liberação
> de vaga total e cota por IP, com `ConexoesPorIp` delegando a `RegistroDeConexoes` e aliases de timeout
> derivados de `PerfilDeRede`; `cpsock/testes_rede.rs` tem 10 testes; o plano `N0`–`N5` está concluído e
> não há próximo item executável na fila. A revisão da escrita (2026-12-18) eliminou a isenção das primitivas cruas, inclusive na sonda: `Transporte::escrever_com_timeout(dados, prazo)` é a única escrita na porta; `escrever_na_metade_com_prazo` é o único primitivo de escrita no socket, compartilhado por `ConexaoTokio::escrever(dados, prazo)` e `EscritorTokio`; `ConexaoTokio::escritor` é `pub(crate)`, então o escritor público só nasce em `ConexaoDeRede` com o prazo ocioso do perfil; `EscritorTokio::escrever_com_limite` usa `min(prazo_ocioso, limite)`; `SessaoDeRede::escrever` deriva o prazo restante da fase, traduz o estouro para `Erro::Recusa` e renova a última atividade na sessão autenticada. Quatro testes em `tests/adaptador_tokio.rs` cobrem o caminho bloqueado em socket real (`EscritorTokio`/`ConexaoDeRede`, `SessaoDeRede` e `ConexaoTokio::escrever`), com espera máxima de 2 s e falha em menos de 1 s para o prazo de 50 ms; três em `tests/rede.rs` cobrem prazo restante autenticado, tradução de timeout e handshake. A sonda passou a conectar, escrever e ler pela porta `Transporte` com `PerfilDeRede::medido().timeout_handshake_ms`; `sondar_caminho` atende `/ready` no `wyd-server` e os testes da sonda e de `tests/adaptador_tokio.rs` não usam escrita crua; `cargo check -p wyd-net -p wyd-server -p wyd-admin --all-targets` = 0 (únicos crates do workspace que dependem de `wyd-net`); a revisão final (2026-12-18) deixou `cargo check --all-targets` do workspace = 0 ao remover o método obsoleto de consumo de troca de `crates/wyd-bots/tests/jogo/suporte.rs` e fechou o parser das guardas com testes dos ramos novos (`extern crate tokio`, `pub(crate) use`, `#[cfg(test)]` multilinha e `use` agrupado/multilinha). A suíte fica em 78 testes (10 em `tests/rede.rs`), `tests/` em 7 `.rs`/2679 linhas e `src/` em 35 `.rs`/2775 linhas/89 funções públicas. A pauta em
> `../checklist-aceite-donos.md` §2 e os documentos donos registram as respostas. Em 2027-01-01,
> `LNET-05` foi aberta para o override de limites de dev/teste da fase `S-BOT-0` e fechada no
> mesmo dia (`V`), sem alterar o padrão medido.

## 0. Como ler

| Estado | Significado |
|---|---|
| **fechada** | decidida ou produzida, com a evidência citada na coluna própria |
| **bloqueada** | falta decisão, execução ou evidência; a linha nomeia o desbloqueio (dono e documento) |

Dono: `arquitetura` propõe, o dono do sistema aprova. Fechar lacuna sem o dono é proibido
(`AGENTS.md` §5, item 8).

## 1. Situação em uma linha

| Grupo | Lacunas | Bloqueadas | Fechadas |
|---|---:|---:|---:|
| Conexão e limites | 3 | 0 | 3 |
| Sessão e identidade | 1 | 0 | 1 |
| Operação | 1 | 0 | 1 |
| **Total** | **5** | **0** | **5** |

## 2. Lacunas

| ID | Pergunta | Por que importa | Dono | Estado |
|---|---|---|---|---|
| `LNET-01` | Qual é o limite por conexão, o timeout ocioso e a política de rate-limit, e com que valor medido? | sem número, o limite vira opinião; abuso e conexão zumbi não têm defesa declarada | arquitetura + frente `wyd-ops` | **fechada pela medição em 2026-12-17** (`V`): execução em loopback no Compose, §4.6.2 de `../wyd-ops/docs/planos/medicoes-lnet-01-lbot-03.md`; valores medidos: handshake **10,085 s** (2/2), ocioso **120,769 s** (1), taxa sustentada de **486,4–492,9 req/s** em 1 conexão por 60 s (P99 5,38–5,75 ms), par de saturação **(1, 10) conexões** (último ponto saudável 1; primeiro ponto de saturação 10 nas duas execuções; origem única, teto por IP × shard não separável), **0 recusas** na medição original (listener sem limitador; `wyd_net_*` permaneceu 0). A `N3` foi aplicada em 2026-12-17 (`modelo/perfil.rs`, `porta/`, `aplicacao/` e listener CPSock do `wyd-server`) e a verificação pós-`N3` em loopback está na §4.6.3: 11ª conexão recusada com `TooManyTotal`, handshake ocioso em 10,001 s com `TimeoutHandshake`, login CPSock aceito em 90 ms e carga HTTP sem regressão (32/32, P95 37 ms; escada 1/10/32/100/200 sem erros). A `N4` foi fechada em 2026-12-17 (adaptador Tokio consumido pelo CPSock) e a verificação pós-`N4` está na §4.6.4: `qa` 200/200, `carga` 32/32 (P95 31 ms), `convivencia` 8/8 e 64/64, `login` aceito em 208 ms, 11ª conexão recusada com `TooManyTotal` em 0,001 s, handshake fechado em 10,003 s com `TimeoutHandshake`, sessão ociosa fechada em 120,012 s com `TimeoutIdle` e escada HTTP 1/10/25/50/100/200 com 0 erros. Histórico: decisão de 2026-12-14 (opção A) de esperar a medição antes da `N3`; política `Q-NET-1` = A em `ADR-NET-0001` (2026-11-25) |
| `LNET-02` | A versão de protocolo é negociada na sessão ou imposta pelo build do cliente? | `LPRT-09` fixou o build-alvo em 7662 + SHA-256 e esta lacuna decidiu a política: impor em vez de negociar evita tabela de compatibilidade sem prova e offset ambíguo | frente `wyd-client` + arquitetura | fechada (2026-11-23: decisão do dono, `Q-NET-2` opção **A** — impor o build-alvo 7662 no handshake, com erro tipado para build não suportado; registro em `docs/proposta-decisoes-net.md` §4 e §6; implementação verificada em 2026-12-17 (`V`): `PROTOCOL_VERSION` validado em `crates/wyd-server/src/dominio/login.rs::validar_versao` e gate em `aplicacao/autenticar_conta.rs`/`adaptador/entrada/cpsock/{servidor,troca}.rs`) |
| `LNET-03` | Qual é o modelo de sessão: quantas conexões por conta, como se identifica a sessão e o que acontece na segunda conexão? | a regra já está fixada fora daqui — uma sessão viva por conta e a segunda recusada; resta ao transporte implementá-la, não escolher o modelo | arquitetura + produto | fechada (2026-11-23: `R6`/`D9` em `wyd-db/rascunho-accounts.md` §2/§6 e o índice `ux_session_viva_por_conta`; implementação verificada em 2026-12-17 (`V`): índice único `ux_session_viva_por_conta` em `0007_game_session.sql` e recusa `AlreadyPlaying` no fluxo CPSock/servidor) |
| `LNET-04` | O que o transporte expõe como métrica e log, e o que nunca entra em log? | `wyd-ops` opera por Prometheus/Loki; logar payload ou credencial viola `AGENTS.md` §5, item 7 | frente `wyd-ops` | fechada (2026-11-23: **derivada das regras vigentes, sem escolha do usuário** — `X10` fixa `/metrics` Prometheus coletado pelo `wyd-ops`, `LAC-POR-06` fixa a fonte externa e `AGENTS.md` §5, item 7 proíbe payload/PII em log; o transporte expõe conexões, erros por tipo, bytes e latência e registra só metadados; nomes de métrica são implementação; registro em `docs/proposta-decisoes-net.md` §4 e §6) |
| `LNET-05` | Como aceitar 29 conexões CPSock por IP/shard em dev/teste sem mudar o limite medido de 10/10 em produção? | a população híbrida de bots usa 29 contas CPSock; sem override, o listener recusa a 11ª conexão por IP/shard | `wyd-net` + `wyd-server`; QA do `wyd-bots` | **fechada em 2027-01-01 (`V`)**: `PerfilDeRede::com_limites` em `modelo/perfil.rs`; leitura em `bootstrap/configuracao.rs`; aplicação em `subir_login` via `RedeCpsock::com_perfil_e_operacoes`; `.env.example` e `docker-compose.yml` atualizados; testes de padrão 10 e 29 conexões em loopback verdes (`testes_rede_limites.rs`) e de configuração verdes; plano em [`s-bot-0-limite-de-rede.md`](../wyd-server/docs/planos/s-bot-0-limite-de-rede.md) |

## 3. O que não é lacuna deste sistema

- Reação a erro de codec, `UnknownType` e ordem por conexão: **decididas** em `LPRT-13`, `LPRT-08` e
  `LPRT-12` (`planejamento-0.1.0/wyd-protocol/lacunas.md`).
- Layout do fio: dono é `wyd-protocol`; aqui só se consome.
- Escrita de transporte fechada na revisão de 2026-12-18: a porta `Transporte` expõe só `escrever_com_timeout(dados, prazo)`; `ConexaoTokio::escrever(dados, prazo)` e `EscritorTokio` usam o mesmo primitivo `escrever_na_metade_com_prazo` com timeout e `Shutdown::Both` no estouro; `ConexaoTokio::escritor` é interno (`pub(crate)`) e o escritor público nasce só em `ConexaoDeRede` com `PerfilDeRede::timeout_ocioso_ms`; `EscritorTokio::escrever_com_limite` nunca passa de `min(prazo_ocioso, limite)`; `SessaoDeRede::escrever` deriva o prazo restante da fase e traduz o estouro para `Erro::Recusa`. Coberto por sockets reais em `tests/adaptador_tokio.rs` (cliente que não lê, prazo de 50 ms, falha em <1 s) e por dublês/relógio em `tests/rede.rs` (incluindo handshake).
---

## 4. Bloco de decisão da lacuna bloqueada

O bloco abaixo registra a proposta aceita pelo dono em 2026-11-25 (opção A) e o artefato que fechou
`LNET-01` em 2026-12-17 (`V`, §4.6.2 de `medicoes-lnet-01-lbot-03.md`).

**LNET-01 — limites por conexão.**
- **Dono da decisão:** arquitetura + frente `wyd-ops`, com o dono do sistema aprovando o congelamento;
  o método está em `planejamento-0.1.0/wyd-ops/docs/planos/medicoes-lnet-01-lbot-03.md` §4.
- **Pergunta fechada:** com que valor medido ficam o balde por conexão, o teto por IP, o teto por
  shard, o timeout de handshake e o timeout ocioso, e qual recusa o teste aceita?
- **Opções:** (A) **valores absolutos congelados após a escada de carga** — tetos por conexão/IP/shard e
  timeouts fixos, com recusa contada por motivo; custo: re-medir quando o shard mudar; (B) **política
  adaptativa por taxa de recusa** — o limite abre e fecha conforme a recusa observada; custo: o
  comportamento deixa de ser previsível para o jogador e para o teste.
- **Recomendação:** A, porque `ADR-NET-0001` já fixou política estrita e o que falta é o número que o
  teste de recusa consegue provar.
- **Aceite do dono (2026-11-25):** opção **A** aprovada — valores absolutos congelados após a escada de carga, com recusa contada por motivo; a execução está autorizada e depende do ambiente de `OPS-03.1`.
- **Artefato que fechou (2026-12-17):** execução datada preenchendo `medicoes-lnet-01-lbot-03.md` §4.6.2, com data, ambiente, commit, imagem, perfil, tabela por degrau e valores medidos; a linha `LNET-01` cita a execução. A   `N3` aplicou o perfil (`PerfilDeRede::medido`) em `porta/`/`aplicacao/` e no listener CPSock do `wyd-server`, com recusa tipada e teste de motivo; a verificação pós-`N3` está na §4.6.3 e a pós-`N4` (adaptador Tokio no CPSock) na §4.6.4.

## 5. Decisões de aceite do plano (2026-12-14)

Respostas às perguntas de aceite. Nenhuma marca aceite: o plano continua `aceito com ressalva`. O
plano registra as mesmas respostas no bloco **Início do planejamento (2026-12-14)**.

| Pergunta | Resposta | Efeito |
|---|---|---|
| `Q1` leitura | **A** — por sistema | o aceite espera a leitura deste plano |
| `Q2` camadas | **A** — confirmar | camadas valem como escritas; a decisão posterior da §8.1 do plano removeu `routing` e `reconnect` na `N0` (2026-12-15) |
| `Q3` fases | **A** — confirmar | `N0`–`N5` e o critério de saída valem |
| `Q4` matriz | **B** — matriz reduzida | a prova cita a revisão §2 por sistema |
| `Q9` ramo | **A** — piso pelo `lcov.info` | a meta de 80% de ramo passa a ter passo |
| `Q10` `tests/` | **A** — fora do denominador | regex de `tests/` no relatório deste crate |
| `Q11` teto | **A** — 300, alvo 150, guarda | nenhum arquivo de `src/` passa de 300 hoje; a guarda foi executada na `N5` (`tests/qualidade/guardas.rs`/`tests/qualidade/guardas/regras.rs`, 2026-12-17) |
| `Q13` GAP | **A** — seção e item | citação mantém seção, número e data |
| `Q14` registro | **A** — `lacunas.md` + §3.2 | esta tabela é o registro da decisão |
| `Q17` verificação | **A** — aceite documental | a verificação roda na fase `N0` e no primeiro PR |
| `Q18` alvo | **A** — meta de leitura | o alvo de 150 está na §3.1 deste plano, sem reprovar arquivo |
| `Q19` guarda | **A** — teste na fase de guarda | a guarda foi executada na `N5` (`tests/qualidade/guardas.rs`/`tests/qualidade/guardas/regras.rs`): reprova pelo caminho do módulo, com árvore sintética 300 aceito/301 reprovado |

## 6. Decisão registrada — como medir o limite

**Resposta do dono (2026-12-14): opção A.** A medição usa `wyd-bots` em loopback contra o server no
Compose. O harness sintético e o adiamento ficaram fora.

**Decisão reposta em 2026-12-14:** a `N3` espera a medição; não há valor provisório. A pergunta
refeita e a resposta literal estão no [`checklist`](../checklist-aceite-donos.md) §7.

**Execução decidida em 2026-12-14 (segunda rodada, opção A, checklist §9.1):** o dono agenda a janela
com o server no Compose e os bots em loopback, e registra a medição. Dono: `wyd-bots` + `wyd-ops`.
**Executada em 2026-12-17 (`V`):** stack `wyd-lnet01` do Compose em loopback, banco novo por execução,
`wyd-bots` real (qa/carga/convivência/login) e escada 1–200 × 60 s × 2; resultados em
`../wyd-ops/docs/planos/medicoes-lnet-01-lbot-03.md` §4.6.2. `LNET-01` fechou com data e números; a `N3`
foi aplicada em 2026-12-17 com o perfil medido no listener CPSock e testes de recusa por motivo, a
verificação em loopback está na §4.6.3, a `N4` (adaptador Tokio) fechou em 2026-12-17 com verificação
na §4.6.4 e a `N5` (guarda de importação/300 linhas e documentação) fechou em 2026-12-17 com 68 testes
verdes na `N5` (78 no estado atual após as revisões em 2026-12-18) e cobertura da N5 remedida em 2026-12-19 em 91,12% linhas/91,54% regiões/91,77% funções; o plano de camadas está concluído. O fio de jogo do cliente 7662 continua fora desta medição.
