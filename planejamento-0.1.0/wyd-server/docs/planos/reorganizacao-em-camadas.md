# Plano do `wyd-server`: camadas, testes e processo de canal

> Pergunta: "como o `wyd-server` separa composição do processo, login, controle, entrega e adaptadores HTTP/CPSock/Postgres sem transformar `main.rs` e `login/mod.rs` em depósito, e como cada canal é provado de ponta a ponta?"
> Público: desenvolvimento, arquitetura e QA do `wyd-server`
> Dono: equipe do `wyd-server`
> Base: [plano de testes](plano-de-testes.md); [métricas](metricas.md); [esqueleto de ponta a ponta](esqueleto-de-ponta-a-ponta.md); [manual de domínio](../../../wyd/README.md); [canais e cidadania](../../../wyd/canais-e-cidadania.md); [reorganização do `wyd-protocol`](../../../wyd-protocol/docs/planos/reorganizacao-em-camadas.md); [reorganização do `wyd-net`](../../../wyd-net/docs/planos/reorganizacao-em-camadas.md); [reorganização do `wyd-core`](../../../wyd-core/docs/planos/reorganizacao-em-camadas.md); [reorganização do `wyd-db`](../../../wyd-db/docs/planos/proposta-reorganizacao-em-camadas.md); [reorganização do `wyd-admin`](../../../wyd-admin/docs/planos/reorganizacao-em-camadas.md); [reorganização do `wyd-portal`](../../../wyd-portal/docs/planos/reorganizacao-em-camadas.md)
> Revisado em: 2026-12-17

**Estado:** aceito (2026-12-15). As fases `R0`, `R1`, `R2`, `R3`, `R4`, `R5`, `R6` e `R7` foram aplicadas em 2026-12-15: os achados de `/ready` e `FEATURE_CONTROL` foram corrigidos, o login real é provado nos dois canais com recusa de credenciais/estado inválidos (`tests/e2e/login_dois_canais.rs`), o domínio puro foi extraído para `src/dominio/`, a aplicação/portas para `src/aplicacao/` e `src/porta/`, e os adaptadores para `src/adaptador/` (CPSock, HTTP, arquivo, memória, PostgreSQL, ECAP e peer), com `infra/` e `bootstrap/` separados; o `wyd-core` foi declarado e ligado em `bootstrap/composicao`. A `R5` prepara o arquivo de contas no bootstrap, usa `--ready` no healthcheck real do container e sobe os dois processos no Compose com `db-init`, DSN de entrega e feature flags. A `R6` provou na stack real o login correto/errado nos dois canais, health/ready/métricas e controle kick/broadcast com respostas 200 de dentro da rede, e a página de monitoramento do portal sem “Não medido”. A `R7` fechou o teste de importação entre camadas (`tests/contrato/importacao.rs`), provou que a guarda de 300 linhas reprova pelo nome do módulo (`tests/contrato/adaptadores.rs`), alinhou o `.env.example` e atualizou métricas, plano de testes e páginas do servidor. Em 2026-12-16, `bootstrap/composicao` ligou `Simulacao::checkpoint` ao release de cada conexão e ao shutdown (mundo vazio é no-op no core), com dublê de `PortaDePersistencia` em 3 testes; na mesma data, a persistência real de sessão/personagem entrou no login CPSock (`RepositorioSessao`, `SessoesDoCanal`, `SessaoPostgres`) e o release do CPSock foi ligado ao checkpoint real (`CheckpointDeSessao`/`CheckpointPostgres` sobre o adaptador C4 com `SaveCharacterPosition`, dublês nos testes), com testes PostgreSQL reais `tests/sistema/sessao_pg.rs` (5 verdes, incluindo posição, diagnóstico sem posição e duas sessões em sequência) e `tests/sistema/sessao_processo_pg.rs` (processo real + cliente TCP, 5 verdes incluindo relogin/checkpoint) sob `pg`, e o e2e `tests/e2e/login_com_dsn.rs` foi exercitado contra PostgreSQL 17 descartável e dois processos reais com DSN (sessão viva, personagem consultado pelo adaptador de produção, passo `Action` e release `disconnect`, sem `sleep`); após o vínculo de produção, o `Action`/movimento, o release de duas sessões e a conversa de jogo completa de `G-05` (`MessageChat`), são 405 testes verdes com `pg` desligado (336 lib, 21 contrato, 6 `controle_tls`, 12 e2e, 30 integração; `--features pg --no-run` compila os 18 de sistema), 28 arquivos de teste, todos os módulos com até 300 linhas (184 `.rs`, 28057 linhas, 202 funções públicas; a visibilidade/concorrência soma 35 testes em `testes_visibilidade/` (33 de fio + 2 de domínio), `lacunas.md` §§40–42; a cena do canal passou a 4096×4096 em 2026-12-21 (`LADO_DO_MAPA`, `lacunas.md` §39); a prontidão de banco e tick do `/ready` entrou em 2026-12-18, `lacunas.md` §25; o listener CPSock de produção ecoa a sonda UDP de 4 bytes na mesma porta TCP/UDP desde 2026-12-17 (`status::servir_sonda_udp`; `8281/udp`/`8282/udp` no override do Compose; teste `listener_cpsock_ecoa_sonda_udp_na_mesma_porta_do_tcp` em `cpsock/testes_rede.rs`; `lacunas.md` §22); no Compose de dev, o override publica `/serv00.htm` do canal 1 na porta 80 (`WYD_SERVER_STATUS_PORT`) e o canal 2 no alias `127.0.0.2:8281` TCP+UDP, com `WYD_SERVER_STATUS_PORT=80` no `.env.example` (`lacunas.md` §23; contrato `override_publica_status_na_porta_80_e_alias_do_cliente_7662`); consumo e abertura atômicos do handoff via `OpenSessionWithHandoff` estão em `lacunas.md` §21, com o contrato C4 intacto); o consumo de `kick`/`broadcast` pelo CPSock entrou em 2026-12-17 em `dominio/controle.rs`, `porta/controle.rs`, `aplicacao/consumir_controle.rs` e `adaptador/entrada/cpsock/{controle,servidor,conexao}.rs`, sem camada nova. Em 2026-12-17 o passo 6 passou a consumir `wyd_sim::movement::deslocamento` (terreno neutro, `FORMULA_VERSION = 1`) em `bootstrap/composicao/mundo.rs`, com a velocidade do `Action.speed` propagada por `SessoesDoCanal`/`PresencaDoCanal`; o `wyd-sim` entrou como dependência de produção do crate e a guarda `composicao_liga_o_wyd_sim` cobre a ligação. `economy/repasse` não tem fluxo definido no servidor (§9); a pergunta ao dono está em `lacunas.md` §19 e no registro de execução.

**Início do planejamento (2026-12-14).** As 17 perguntas de aceite foram respondidas
([`checklist-aceite-donos.md`](../../../checklist-aceite-donos.md) §3.2). O plano foi aceito em
2026-12-15; `R0` e a correção dos achados de prontidão/controle foram executados no mesmo dia.

A marcação foi por sistema (opção A da §9.1 do checklist): a linha deste sistema está marcada como aceita desde 2026-12-15.

| Decisão | Como fica neste plano |
|---|---|
| `Q2` camadas | confirmadas como escritas na §3 e na §4 |
| `Q3` fases | `R0`–`R7` e o critério de saída da §5 valem |
| `Q4` matriz | matriz reduzida: a prova é esta página, com a revisão §2 |
| `Q9` ramo | piso de 80% lido do `lcov.info`, em passo novo |
| `Q11` teto | 300 linhas com guarda; a dívida de `R2`–`R4` foi quitada na `R4` com guarda em `tests/contrato/adaptadores.rs` |
| `Q12` ambiente | 18 chaves no `.env.example`; as 11 que faltavam foram escritas em 2026-12-14 |
| `Q13` GAP | citação por seção e item, lida em 2026-12-14 |
| `Q15` fronteira | o server continua **server**, não `admin` (§7) |
| `Q17` verificação | aceite documental; a validação de documento é `make doc-build` (Zensical `--strict`) na fase `R0` e no primeiro PR |

**Estado do planejamento (`V`, 2026-12-14)**

| Estado | O que |
|---|---|
| Decidido | as 17 perguntas de aceite, as fases `R0`–`R7`, a ligação do core na `R4` (opção A), as 18 chaves da §7 e a remoção de `config`/`auth` (2026-12-14) |
| Em aberto | nenhuma decisão de dono; a remoção de `config`/`auth` está na §8.1 |
| Depende de | `wyd-db` para o dreno e o Compose para a prova em stack dos dois canais (`R5`/`R6`); o `wyd-core` foi declarado no `Cargo.toml` e ligado em `bootstrap/composicao` na `R4`; o login e as sondas/controle dos dois canais têm prova local por processo e na stack (`tests/e2e/login_dois_canais.rs`, `R6`) |

**Níveis de afirmação nesta página**

| Nível | Cobre, nesta página | Fonte |
|---|---|---|
| `P` | árvore-alvo, fases, critérios de saída | esta página |
| `H` | protocolo e mundo ainda não provados por captura | §8, com o ID da lacuna |
| `V` | módulos, tamanhos, testes e stack atual | comando, caminho e data na §2 |
| sem marca | contrato de canal, login, controle e métricas | páginas citadas em `Base:` |

## 1. Escopo e limites

O `wyd-server` é a composição de um processo de canal. Ele lê configuração, valida feature flag,
sobe login CPSock, health, métricas, controle, entrega e o peer de captura. Ele **não** é o
`wyd-admin`: os dois têm binários, portas e responsabilidades diferentes.

Fronteiras preservadas:

- `wyd-protocol` define bytes; `wyd-net` transporta; `wyd-server` decide o ciclo do canal.
- `wyd-core` contém mundo e regra; o server não copia combate, skill ou quest. O ponto de composição
  é `bootstrap/composicao` (decisão do dono de 2026-12-14, opção A), aplicado na `R4`: o processo
  cria uma `Simulacao` determinística por canal, com cena vazia até o catálogo de mapas, avança um
  tick no boot e um por conexão no harness. Mundo jogável continua fora; a conversa de jogo completa de `G-05` por `MessageChat` entrou em 2026-12-17 (party em produção pendente do subsistema de party).
- `wyd-db` é o dono do SQL de entrega e estado; o server usa porta/repositório.
- `wyd-admin` chama o controle HTTP; o server só autentica, valida e audita a ação.
- Um processo atende um canal. O Compose sobe dois processos com identidades diferentes.

## 2. O que existe (`V`, 2026-12-14)

Comandos na raiz:

```bash
find crates/wyd-server/src -name '*.rs' -exec wc -l {} +
find crates/wyd-server/tests -type f
docker compose ps
```

| Fato | Medição |
|---|---|
| arquivos em `src/` | 184 arquivos `.rs` (medição de 2026-12-23), incluindo os binários ECAP e peer A1, `dominio/` (inclui `visibilidade.rs`, `teleporte.rs`, `troca_canal.rs`, `conversa.rs`, `conversa/{linha,alcance,filtro,testes}.rs` e `controle_testes.rs`), `aplicacao/` (inclui `sessao_persistida`, `sessao_persistida/{mundo,conversa}.rs`, `sessao_persistida/testes/{canal,extra,token}.rs` e `consumir_controle.rs`), `porta/` (inclui `repositorio_sessao`, `checkpoint`, `mundo`, `conversa`, `controle` e `prontidao`), `adaptador/` (inclui `saida/postgres/sessao.rs`, `saida/postgres/sessao/{ambiente.rs,testes.rs}`, `saida/postgres/checkpoint.rs`, `saida/postgres/checkpoint/testes.rs`, `cpsock/{chat,conversa,conexao,controle}.rs`, `cpsock/testes_movimento.rs`, `cpsock/testes_selecao_erros.rs`, `cpsock/acoes.rs`, `cpsock/testes_acoes.rs`, `cpsock/testes_conversa.rs`/`testes_conversa/{repo,suporte,canais,erros}.rs`, `cpsock/testes_controle.rs`/`testes_controle/repo.rs` e `cpsock/visibilidade/` com `cpsock/testes_visibilidade/`), `infra/`, `bootstrap/` (inclui `prontidao.rs`, `presenca.rs` e `composicao/mundo.rs`) e os módulos de testes `adaptador/entrada/http/saude/testes.rs`, `bootstrap/servicos/testes.rs`/`bootstrap/presenca/testes.rs`/`bootstrap/composicao/testes.rs`/`adaptador/entrada/cpsock/testes_sessao.rs` |
| maior módulo | `adaptador/entrada/cpsock/testes_selecao.rs`, `testes_rede.rs` e `selecao.rs` (300 linhas); `bootstrap/composicao.rs`, `adaptador/entrada/cpsock/testes_pin.rs` e `testes_personagem.rs` (299 linhas); `adaptador/entrada/cpsock/testes_troca/repo.rs` (297 linhas) |
| outros acima de 300 | nenhum; os cinco arquivos acima do teto foram divididos na `R4` e a guarda de `tests/contrato/adaptadores.rs` confere todo `src/` contra 300 linhas |
| dependências de produção | `wyd-net`, `wyd-protocol`, `wyd-core`, `wyd-db`, `wyd-sim`, `argon2`, `password-hash`, `serde_json` (já usado no workspace), `sqlx`, `tokio`; `dominio/` e `aplicacao/` (código de produção) não usam `tokio`, `sqlx`, `std::env`, socket nem arquivo, e `aplicacao/` não importa adaptadores; `porta/` não expõe `sqlx`, socket nem token (`tests/contrato/dominio.rs`) |
| testes | 405 verdes em 2026-12-23 (336 lib, 0 main, 21 contrato, 6 `controle_tls`, 12 e2e, 30 integração; `pg` desligado; 423 com `--features pg`, 18 de sistema que retornam sem DSN; a revisão de visibilidade adicionou 35 testes em `testes_visibilidade/`, 33 de fio + 2 de domínio; revisão da N3 adicionou 3 testes em `cpsock/testes_rede.rs`, 10 no módulo; a revisão §28 acrescentou 6 testes de integração de ECAP/peer/controle e moveu 3 unitários do peer para `peer_a1.rs`; a prontidão de banco/tick adicionou sonda falsa, `SessaoPostgres::banco_alcancavel` sem servidor, bootstrap sem DSN e e2e de processo com DSN fechado sem `sleep`): contrato (inclui `adaptadores` com módulos, core e `wyd-sim`, ausência dos módulos antigos e teto de 300 linhas que reprova pelo nome do módulo, `importacao` com o grafo de imports entre camadas e `monitoramento` com Compose/canais/contas/DSN/healthcheck real e URLs de métricas/controle da R6), integração HTTP/controle/ECAP/peer, e2e de composição/processo/login nos dois canais com health/ready/métricas/controle, e o e2e `login_com_dsn` com servidor real/Compose, DSN, sessão/personagem, passo `Action` (posição resultante/`ClientTick`) e release `disconnect` gravando posição/versão no checkpoint, sem `sleep`, e unidade, com 38 testes do módulo `aplicacao` (inclui 21 de sessão persistida (5 em `testes/token.rs`) e 2 de `ConsumirControle`), 1 e2e do tick do core no processo, 3 testes de checkpoint do release com dublê de `PortaDePersistencia`, 1 teste de bootstrap com checkpoint real no mesmo `SessaoPostgres`, relatório por sessão e presença (`tem_mundo`), 6 testes sem banco de `PresencaDoCanal` (inclui passo com velocidade, reentrada/saída, alvo antigo e
preservação de outra sessão), 7 testes unitários do passo com `wyd_sim::movement` em `bootstrap::composicao::mundo::testes` (inclui velocidade máxima no destino, entidade ausente sem tick e drenagem de eventos), 2 testes CPSock de `Action` (`testes_movimento.rs`, incluindo a velocidade que chega à presença), 2 testes de fio do gate de canal (`testes_acoes.rs`), 11 testes de fio da conversa de jogo de `G-05` (`testes_conversa.rs` + `testes_conversa/{repo,suporte,canais,erros}.rs`, quatro sessões: canais/alcance, sussurro, `/gm`, mute/filtro, CP1252, painel antes da seleção, inválidos sem entrega e ausência de central) e 7 testes unitários de `dominio::conversa`, 5 de `dominio::controle`, 1 unitário e 4 de fio de controle (`testes_controle.rs`/`testes_controle/repo.rs`), 3 testes sem banco de `SessaoPostgres`, 7 de `CheckpointPostgres` e 6 testes de login/diagnóstico em `cpsock/testes_sessao.rs`; `tests/sistema/delivery_pg.rs`, `tests/sistema/sessao_pg.rs`, `tests/sistema/sessao_processo_pg.rs` e `tests/sistema/troca_canal_pg.rs` exigem PostgreSQL sob a feature `pg` (18 testes de sistema no total, incluindo processo real + TCP, relogin/checkpoint, release real de `SessoesDoCanal` com personagem selecionado gravando `game.character.pos_x/pos_y/version`, diagnóstico explícito sem posição mesmo com outra sessão no mundo, falha de gravação sem CNF, banco indisponível sem CNF e rollback atômico do handoff em falha de abertura via `OpenSessionWithHandoff`; sem `WYD_SERVER_TEST_URL`/`WYD_DB_TEST_DSN` retornam sem rodar) |
| stack local | `db`, `db-init`, `admin`, `portal`, `server-canal-1` e `server-canal-2`; os cinco de longa duração ficam healthy; na `R6` os dois canais responderam login real, health/ready/métricas e controle kick/broadcast 200 de dentro da rede, e o portal respondeu a página de monitoramento 200 com métricas reais, sem “Não medido” |
| login | CPSock ativo nos dois canais; `bootstrap/contas` prepara `contas.dev` a partir do `.env` quando o arquivo não existe |

### 2.1 O que cada área já cobre

| Área | Módulo | Estado de partida |
|---|---|---|
| entrada do binário | `main` | fino; chama `bootstrap::processo::subir()` |
| configuração e sondas | `bootstrap/configuracao`, `status` | implementado; `config` removido na `R0` |
| composição | `bootstrap/composicao` | implementado, 297 linhas (+ `composicao/mundo.rs` 254 e `composicao/testes.rs` 293; cena 4096×4096 desde 2026-12-21, `lacunas.md` §39); liga `MotorDoCanal` do `wyd-core` e consome `wyd_sim::movement::deslocamento` no passo do canal (tick de boot e por conexão), drena e descarta os eventos do barramento no boot e a cada avanço (`iniciar` usa `avancar`; teste cobre boot e 100 avanços), mantém o harness de canal e chama `Simulacao::checkpoint` no release (`liberar_sessao`, compartilhada por `Arc<Mutex<Simulacao>>`; mundo vazio é no-op no core; `tick_nao_grava_e_release_grava_checkpoint_com_duble` prova zero gravações no boot/100 ticks e uma no release); `MotorDoCanal` implementa `CheckpointDeSessao` com `RelatorioCheckpoint` e expõe `spawn` para inserir entidade no mundo compartilhado; falha do checkpoint vira `Erro::Persistencia` e o shutdown aguarda tarefas e drena a fila antes de propagar; `bootstrap/servicos.rs` (257 linhas) compartilha o `SessaoPostgres` real, injeta `RelatorioDePosicoes` por sessão e a presença de produção (`PresencaDoCanal` em `bootstrap/presenca.rs`), com teste da montagem em `bootstrap/servicos/testes.rs` |
| domínio | `dominio/{canal,sessao,login,controle,entrega}` | extraído na `R2`; puro, sem IO/ambiente |
| aplicação | `aplicacao/{autenticar_conta,executar_controle,drenar_entrega,publicar_status,sessao_persistida}` | extraído na `R3`; `sessao_persistida` (2026-12-16) abre, seleciona, lê e libera sessão/personagem com dublês (inclui checkpoint opcional no release e presença via `com_mundo`/`mover_personagem`), sem listener/banco |
| portas | `porta/{contas,repositorio_entrega,controle,relogio,metricas,repositorio_sessao,checkpoint,mundo}` | extraídas na `R3`; `repositorio_sessao` (2026-12-16) é o contrato de sessão/personagem, `checkpoint` reúne `CheckpointDeSessao` e `RelatorioDePosicoes` e `mundo` define `PresencaNoMundo`; adaptadores injetados |
| adaptadores | `adaptador/{entrada,saida,captura}` | extraídos na `R4`; CPSock, HTTP, arquivo, memória, PostgreSQL (dreno, `SessaoPostgres` e `CheckpointPostgres` sobre o adaptador C4), ECAP e peer abaixo de 300 linhas |
| infra | `infra/{log,metricas}` | extraído na `R4`; `ServiceMetrics` e `RelogioSistema` concretos |
| canal e feature flags | `dominio/canal` | implementado; `Canal` e `FeatureFlags` puros; env em `bootstrap/configuracao` |
| login CPSock | `adaptador/entrada/cpsock` + `adaptador/saida/arquivo` + `dominio/{login,sessao}` + `aplicacao/{autenticar_conta,sessao_persistida}` + `adaptador/saida/postgres/sessao` | implementado; `cpsock/{mod,servidor,leitura,resposta}` e `arquivo/contas` implementam `FonteContas`; `bootstrap/contas` prepara o arquivo de dev no start (R5); com `WYD_DB_URL_GAME`, o login aceito abre `game.session` via `SessaoPostgres` antes do CNF e libera com `ReleaseReason::Disconnect` (2026-12-16), e `SessoesDoCanal` seleciona/carrega sessão e personagem; o pool de `SessaoPostgres::abrir` é preguiçoso, então banco indisponível mantém o listener de pé e cada login falha com `Erro::Persistencia` sem CNF; a seleção cria a entidade em `posicao_inicial()` e chama `CheckpointPostgres::vincular`; o release faz despawn/`limpar_sessao` e a limpeza não retém alvos nem contagens; o CPSock trata `Action` (`Action.speed` → `SessoesDoCanal::mover_personagem_com_velocidade` → `PresencaDoCanal::mover_com_velocidade` → `MotorDoCanal::mover_para_com_velocidade`, com `wyd_sim::movement::deslocamento` em terreno neutro, tick/limite da cena,
resposta `ID=30000`/`ClientTick`); o release com personagem selecionado sem checkpoint ou sem posição da própria sessão (recorte por sessão) devolve `CheckpointAusente`/`CheckpointSemPosicao` e chega ao log `result=encerrada motivo=persistência de sessão` |
| controle HTTP | `adaptador/entrada/http/controle` + `adaptador/saida/memoria` + `dominio/controle` + `aplicacao/executar_controle` | implementado; `MemoriaControle` implementa `FilaControle`/`AuditoriaControle`; 255 linhas |
| health e métricas | `adaptador/entrada/http/{saude,metricas}` + `infra/metricas` + `aplicacao/publicar_status` | implementado; `/serv00.htm` publica pelo caso de uso e alimenta `wyd_status_requests_total`; `ServiceMetrics` usa as portas `Relogio`/`Metricas` |
| entrega | `adaptador/saida/postgres` + `dominio/entrega` + `aplicacao/drenar_entrega` | implementado com teste PostgreSQL; `Dreno` implementa `RepositorioEntrega` e injeta o caso de uso |
| captura ECAP | `adaptador/captura/ecap` | implementado; `wydcap` dividido em `mod/formato/gravador/leitura/testes` |
| peer A1 | `adaptador/captura/peer` | implementado, 285 linhas |
| observabilidade | `infra/log` | implementado; padrão de logs e métricas concretas |
| autorização de controle | `adaptador/entrada/http/controle` + `dominio/controle` | implementado; `auth` removido na `R0` |

`config` e `auth` de uma linha foram removidos na `R0` (decisão A de 2026-12-14, §8.1): a
configuração real está em `bootstrap/configuracao` e `dominio::canal`, e a autenticação de controle está
em `adaptador/entrada/http/controle` + `dominio::controle`. Em 2026-12-15, os achados da `R0` foram
corrigidos: `/ready` usa `Prontidao` (listeners habilitados de login, jogo e métricas) e
`bootstrap::processo::controle_do_processo` consulta `FEATURE_CONTROL`. A `R2` extraiu as regras puras
para `dominio/`, a `R3` criou os casos de uso em `aplicacao/` e as portas em `porta/`, e a `R4` moveu os
adaptadores para `adaptador/`, `infra/` e `bootstrap/`, com `FonteContas`, `RepositorioEntrega`,
`FilaControle`, `AuditoriaControle`, `Relogio` e `Metricas` implementadas pelos adaptadores novos.
O core entra no processo por `bootstrap/composicao`; em 2026-12-18 o `LSRV-03` foi fechado no
`/ready`: além dos listeners habilitados, `Prontidao::com_sonda` exige
`SessaoPostgres::banco_alcancavel` (`SELECT 1` com teto de 1 s quando há DSN; no modo em memória não há
banco a consultar) e `MotorDoCanal::ticks() > 0`, com 503 se qualquer condição faltar (`lacunas.md`
§25). Não há promessa de progresso contínuo de tick além do marco de boot do motor.

### 2.2 Pontos de integração (`V`, 2026-12-14)

Medido por busca e leitura no código nesta data. Só entra o que tem arquivo e linha.

| Relação | Evidência no código | Estado |
|---|---|---|
| `server` → `protocol` | `src/adaptador/entrada/cpsock/{servidor,leitura,resposta}.rs` e `src/dominio/login.rs` | ligado no login CPSock |
| `server` → `db` | `Cargo.toml` declara `wyd-db`; `src/adaptador/saida/postgres/entrega.rs` importa `ErroRepositorio` e `drenar`; `src/adaptador/saida/postgres/sessao.rs` usa `AdaptadorCore`/`CoreRepository` e `AdaptadorCore::conta_por_login` | ligado no dreno da fila e na sessão persistida do login/release (2026-12-16) |
| `server` → `net` | `src/adaptador/entrada/http/saude.rs` reexporta `wyd_net::probe::{sondar, sondar_caminho, status_ok}` e `sondar_prontidao` delega a `sondar_caminho(endereco, "/ready")`; o CPSock consome `adaptador::tokio`, `porta` e `aplicacao` | sonda + transporte real do CPSock |
| `server` → `core` | `Cargo.toml` declara `wyd-core`; `src/bootstrap/composicao.rs` cria `Simulacao` e avança tick no boot e por conexão | **ligado na `R4`** |
| `admin` → `server` | `src/adaptador/entrada/http/controle.rs` recebe `POST /internal/v1/control` com `Authorization: Bearer`; a rota é conferida ali | ligado por HTTP |
| `bots` → `server` | `crates/wyd-bots/src/adaptador/cliente/http.rs` chama `/health` e `/ready` por TCP | ligado por HTTP, sem CPSock |

**O que a doc dizia e o código não mostra.** A §1 diz que o net transporta e o server decide o
canal. O adaptador de entrada ainda usa `std::net::TcpListener`, agora em
`adaptador/entrada/cpsock/servidor.rs`; o net entra pela sonda. A regra ficou em `dominio/login.rs` e o
adaptador foi movido na `R4`; o tipo de socket não virou contrato do domínio.

## 3. Regras de organização (`P`)

| Regra | Forma no `wyd-server` |
|---|---|
| composição não decide regra | `bootstrap` lê ambiente e liga adaptadores; `dominio` decide |
| uma responsabilidade por arquivo | login não serve health; health não abre Postgres; controle não monta listener |
| dependência aponta para dentro | `dominio` não importa HTTP, CPSock, SQL, `tokio` ou `std::env` |
| porta antes do adaptador | login, entrega, controle e relógio têm porta testável |
| erro na borda | erro de login não derruba o processo; erro de controle vira status e código |
| teto de 300 linhas | todos os módulos ficaram abaixo do teto na `R4`, com guarda em `tests/contrato/adaptadores.rs` |
| um canal por processo | `WYD_SERVER_CHANNEL` e `WYD_SERVER_GROUP_ID` são lidos uma vez no bootstrap |
| segredo nunca em log | token, senha, hash e DSN não aparecem em evento estruturado |
| nomes em português | `Canal`, `Sessao`, `ControleRemoto`, `Entrega`; nomes de protocolo consagrados ficam |

### 3.1 Teto de arquivo e exceção declarada

Não há exceção ao teto de 300 linhas. Depois da `R4` nenhum arquivo está acima do teto: os cinco
arquivos que passavam (`capture/wydcap.rs` 616, `login/mod.rs` 487, `capture/ecap/mod.rs` 354,
`health/mod.rs` 346 e `control/mod.rs` 302) foram divididos e movidos para `adaptador/`, `infra/` e
`bootstrap/`; os maiores módulos são `bootstrap/servicos.rs` e `adaptador/entrada/cpsock/testes_rede.rs`, com 300 linhas (`adaptador/entrada/cpsock/testes_troca/repo.rs` tem 297 e `adaptador/captura/peer/mod.rs` tem 285). A guarda de
`tests/contrato/adaptadores.rs` reprova qualquer `.rs` de `src/` acima de 300 pelo nome do módulo; a
`R7` fechou a verificação de importação (`tests/contrato/importacao.rs`), `cargo doc` e a página final. O alvo de leitura é **150 linhas** (`Q18` = A):
passar de 150 não reprova arquivo; reprova só o teto de 300.

## 4. Árvore-alvo (`P`)

```text
crates/wyd-server/src/
├── main.rs                    chama bootstrap::processo::subir()
├── lib.rs                     publica as camadas testáveis
├── dominio/                   regra do canal, sem IO
│   ├── canal.rs
│   ├── sessao.rs
│   ├── login.rs
│   ├── controle.rs
│   └── entrega.rs
├── aplicacao/                 casos de uso
│   ├── autenticar_conta.rs
│   ├── executar_controle.rs
│   ├── drenar_entrega.rs
│   └── publicar_status.rs
├── porta/                     contratos
│   ├── contas.rs
│   ├── repositorio_entrega.rs
│   ├── controle.rs
│   ├── relogio.rs
│   └── metricas.rs
├── adaptador/
│   ├── entrada/
│   │   ├── cpsock/            mod, servidor, leitura e resposta
│   │   └── http/              mod, saude, controle e metricas
│   ├── saida/
│   │   ├── postgres/          mod e entrega
│   │   ├── arquivo/           mod e contas
│   │   └── memoria/           mod e controle
│   └── captura/               ecap (config, tipos, escuta, sessao, relatorio, tempo, hash, wydcap) e peer
├── bootstrap/                 configuracao, contas, composicao, processo e servicos
├── infra/                     log e metricas
├── lifecycle/                 sinal e parada
├── status.rs                  sonda UDP (CPSock TCP/UDP e ECAP) e fachada de status
└── bin/                       ECAP e peer A1, finos
```

`login/mod.rs` deixou de ter listener + conta + wire + sessão: o listener foi para
`adaptador/entrada/cpsock/servidor.rs`, a leitura para `leitura.rs`, a resposta para `resposta.rs`, a
conta para `adaptador/saida/arquivo/contas.rs`, e a regra de autenticação fica em `dominio/login.rs` +
`aplicacao/autenticar_conta.rs`. Na `R4`, `dominio/`, `aplicacao/` e `porta/` já existem; CPSock, HTTP,
arquivo, memória, PostgreSQL, ECAP e peer foram movidos para `adaptador/`, `infra/` e `bootstrap/`
foram separados, e `bootstrap/composicao` liga o `wyd-core` ao processo.

| Camada | Responsabilidade | Limite |
|---|---|---|
| `dominio` | canal, sessão, login, controle e entrega | não abre socket, SQL ou HTTP |
| `aplicacao` | autenticar, controlar, drenar e publicar status | não conhece listener concreto |
| `porta` | contas, entrega, controle, relógio e métricas | não expõe `sqlx`, `TcpStream` ou token |
| `adaptador/entrada` | CPSock e HTTP | não decide regra de conta ou controle |
| `adaptador/saida` | Postgres, arquivo e captura | não vaza erro de driver para o domínio |
| `bootstrap` | ambiente, composição e processo | não contém regra de negócio |
| `infra` | log, métricas e relógio | não formata payload de jogador |

### 4.1 Mapa de migração (`P`)

Uma linha por grupo de hoje. “Origem” é o que existe (`V`, §2); “destino” é arquivo da árvore de §4.

| Origem (hoje) | Destino | O que muda |
|---|---|---|
| `main.rs`, `lib.rs` | `main.rs`, `lib.rs` | `main` chama `bootstrap::processo::subir()`; lib reexporta |
| `lifecycle/mod.rs` | `bootstrap/processo.rs` | subida, desligamento e sondas de vida |
| `composition/mod.rs` (206) | `bootstrap/composicao.rs` | liga porta → adaptador |
| `bootstrap/{mod,servicos,sondas}.rs` | `bootstrap/{configuracao,composicao,processo}.rs` | ambiente, composição e processo separados |
| `config/mod.rs` (1 linha), `status.rs` | `bootstrap/configuracao.rs` | `config` sai (decisão de 2026-12-14); a configuração real fica no bootstrap |
| `channel/mod.rs`, `feature_flags.rs` | `dominio/canal.rs` | canal e feature flag são regra |
| `auth/mod.rs` (1 linha) | `dominio/controle.rs` | `auth` sai (decisão de 2026-12-14); a autenticação de controle é regra de `control` |
| `login/{mod,contas,wire}.rs` | `dominio/login.rs` + `aplicacao/autenticar_conta.rs` + `adaptador/entrada/cpsock/{servidor,leitura,resposta}.rs` + `adaptador/saida/arquivo/contas.rs` | listener, wire e regra separados |
| `control/mod.rs` (368) | `dominio/controle.rs` + `aplicacao/executar_controle.rs` + `adaptador/entrada/http/controle.rs` | rota fina; regra no domínio |
| `delivery/mod.rs` | `dominio/entrega.rs` + `aplicacao/drenar_entrega.rs` + `adaptador/saida/postgres/entrega.rs` | dreno é caso de uso |
| `health/mod.rs`, `metrics/mod.rs` | `adaptador/entrada/http/{saude,metricas}.rs` | sonda é entrada HTTP |
| `observability/mod.rs` | `infra/log.rs` + `infra/metricas.rs` | log e métrica concretos |
| `capture/{mod,wydcap,hash}.rs`, `capture/ecap/*.rs`, `peer/mod.rs` | `adaptador/captura/ecap/` + `adaptador/captura/peer/` | captura é adaptador, não regra |
| `bin/ecap/*.rs`, `bin/peer-a1.rs` | `bin/` | binários finos |

## 5. Passos

| Fase | Atividades | Critério de saída |
|---|---|---|
| `R0` verdade — **feito (2026-12-15)** | medir módulos; aplicar a remoção de `config`/`auth` (2026-12-14); mapear cada rota, sonda e feature flag; registrar variáveis do `.env` | matriz rota → caso de uso → teste em `componentes.md`; nenhum módulo de uma linha; achados de `/ready` e `FEATURE_CONTROL` corrigidos |
| `R1` testes primeiro — **feito (2026-12-15)** | cobrir login aceito/recusado, controle sem token, entrega vazia, health/ready e desligamento; usar processo real para e2e | 101 testes verdes na `R1` (70 lib, 1 main, 6 contrato, 7 e2e, 17 integração; `pg` desligado): `/ready` real, `-control`, login nos dois canais por processos com binds `:0` e endereços efetivos publicados em `event=start` e recusa tipada de credencial/estado inválidos em `tests/e2e/login_dois_canais.rs`; após a `R3`, 135; após a `R4`, 144; após a `R5`, 154; após a `R6`, 155; após a `R7`, 158 testes verdes |
| `R2` domínio — **feito (2026-12-15)** | extrair canal, sessão, login, controle e entrega puros; remover decisão de listener/HTTP | `dominio/{canal,sessao,login,controle,entrega}.rs` puros, sem `tokio`, `sqlx`, `std::env`, socket ou arquivo (guarda `tests/contrato/dominio.rs`); env de canal/flags em `bootstrap/configuracao`; login/controle/entrega usam as regras; 116 testes verdes na `R2` |
| `R3` aplicação e portas — **feito (2026-12-15)** | criar casos de uso e portas; adaptador de contas e repositório de entrega injetados | `aplicacao/{autenticar_conta,executar_controle,drenar_entrega,publicar_status}.rs` e `porta/{contas,repositorio_entrega,controle,relogio,metricas}.rs`; `adaptador/saida/arquivo::Contas` implementa `FonteContas`, `adaptador/saida/postgres::Dreno` implementa `RepositorioEntrega`, `Controle` usa `FilaControle`/`AuditoriaControle`, `ServiceMetrics` usa `Relogio`/`Metricas`; 14 testes unitários de caso de uso com dublês, sem socket nem banco; guarda ampliada em `tests/contrato/dominio.rs`; 135 testes verdes |
| `R4` adaptadores — **feito (2026-12-15)** | dividir `login/mod`, `control` e `capture`; mover CPSock, HTTP, Postgres e arquivo para adaptador; ligar o core na composição | `adaptador/{entrada/{cpsock,http},saida/{arquivo,memoria,postgres},captura/{ecap,peer}}`, `infra/{log,metricas}` e `bootstrap/{configuracao,composicao,processo,servicos}`; 67 `.rs`, todos com até 300 linhas (maior: `peer/mod.rs`, 297); `MotorDoCanal` em `bootstrap/composicao` usa `wyd_core::tick::Simulacao` e avança tick no boot e por conexão; guarda `tests/contrato/adaptadores.rs` (3 testes, com `servicos.rs`, `ecap/wydcap` e ausência dos módulos antigos); 144 testes verdes |
| `R5` processo e Compose — **feito (2026-12-15)** | um processo por canal; configurar portas, contas e feature flags; healthcheck real | `bootstrap/contas` prepara `contas.dev` sem sobrescrever arquivo existente; Dockerfile usa `ENTRYPOINT` do binário e `HEALTHCHECK --ready`; Compose liga os dois canais a `db-init`, `WYD_DB_URL_GAME` (`wyd_game`), entregas e binds; `docker compose up -d` observado com os cinco serviços healthy e sem restart loop; 154 testes verdes |
| `R6` prova de ponta a ponta — **feito (2026-12-15)** | autenticar com credencial correta e errada em cada canal; provar health, métricas e controle kick/broadcast | respostas 200 de dentro da rede; portal sem “Não medido” — prova real observada na stack (`server-canal-1`, `server-canal-2`, `portal`): login CPSock correto/errado e conta inexistente nos dois canais; `/health`, `/ready` e `/metrics` 200; kick e broadcast 200 `{"delivered_to":1}` nos dois canais; monitoramento do portal 200 sem “Não medido”; `tests/e2e/login_dois_canais.rs` ampliado e `tests/contrato/monitoramento.rs` com guarda das URLs de métricas/controle; 155 testes verdes |
| `R7` guarda e documentação — **feito (2026-12-15)** | teste de importação; guarda de 300 linhas que reprova por nome o módulo acima do teto; atualizar `.env.example`, métricas, plano de testes e páginas do servidor | `tests/contrato/importacao.rs` (2 testes: grafo real e reprovação de árvore inválida) e `tests/contrato/adaptadores.rs` com 4 testes (teto reprova pelo nome em árvore sintética); `.env.example` revisado; métricas, plano de testes e páginas atualizados; `docker compose config --quiet` e `cargo doc --no-deps` verdes; 68 `.rs`, nenhum módulo acima de 300; 158 testes verdes |

`R2`, `R3` e `R4` preservam os bytes, o HTTP e o login. A partir da `R3`, `/serv00.htm` alimenta o
contador existente `wyd_status_requests_total` pelo caso de uso `PublicarStatus`. A `R4` moveu bytes,
listeners e adaptadores para `adaptador/` e ligou o core; o teste de login real nos dois canais é o
critério que impede regressão no fio.

### 5.1 Documentação que acompanha o código

A mudança de código e a página dona saem no mesmo PR. Documento desatualizado reprova a entrega; a
fase só fecha com o dono do número refletindo o crate.

| Documento | O que registra | Quando atualizar |
|---|---|---|
| [`métricas`](metricas.md) | módulos, linhas e testes medidos | toda fase que mover ou dividir arquivo |
| [`plano de testes`](plano-de-testes.md) | níveis, alvos e piso de cobertura | toda fase que criar alvo, teste ou meta |
| [`componentes`](../../../../wyd-docs/docs/sistemas/wyd-server/arquitetura/componentes.md) | fronteira e mapa de módulos | toda fase que mudar camada ou rota |
| [`esqueleto de ponta a ponta`](esqueleto-de-ponta-a-ponta.md) | login, canal e prova de processo | toda mudança de porta ou feature |
| [`requisitos`](../specs/requisitos.md) | RF/RNF do processo de canal | toda mudança de contrato público |
| [`lacunas`](../../lacunas.md) | decisões abertas do servidor | toda decisão fechada |

## 6. Testes e cobertura

| Nível | Onde | O que prova |
|---|---|---|
| unidade | `#[cfg(test)]` no domínio e nos módulos | conta, sessão, feature flag, controle e entrega |
| contrato | `tests/contrato/` | health, ready, serv00, status e métricas |
| integração | `tests/integracao/` | HTTP de controle, ECAP e peer em loopback |
| e2e de processo | `tests/e2e/` | composição, desligamento e login do binário real |
| sistema | `tests/sistema/` | dreno de entrega e sessão/personagem persistidos contra PostgreSQL migrado (feature `pg`) |
| stack | Compose | dois canais, portas, contas e portal consumindo métricas |

O login é provado nos dois canais por processos distintos (`tests/e2e/login_dois_canais.rs`, 2026-12-15): credencial correta recebe `CNFAccountLogin`; senha errada e conta inexistente recebem o mesmo `AlreadyPlaying` header-only com a conexão aberta; versão fora do gate, INITCODE errado, checksum adulterado, opcode estranho e `Size` abaixo do mínimo fecham a conexão sem resposta. O teste espera `event=start` no stdout e consome os endereços efetivamente vinculados (`bind=`, `metrics=`, `game=`, `login=`, `control=`), sem `sleep`; cada recusa tipada também tem teste unitário em `adaptador::entrada::cpsock::testes`. O e2e de instância única (`login_do_binario.rs`) continua cobrindo `WYD_E2E_CPSOCK_BIND`/`WYD_E2E_ANEXAR`.

A `R2` extraiu as regras puras para `src/dominio/` (20 testes unitários) e a guarda de contrato em `tests/contrato/dominio.rs` reprova `tokio`, `sqlx`, `std::env`, `std::net` e `std::fs` no domínio. A `R3` criou `src/aplicacao/` (14 testes unitários com dublês, sem socket nem banco) e `src/porta/` (5 contratos; hoje 20 testes e 7 contratos com `sessao_persistida`/`repositorio_sessao`, incluindo `prontidao`), ampliou a guarda para reprovar borda/adaptadores em `aplicacao/` e `sqlx`/socket/ambiente/token em `porta/`, e passou a alimentar `wyd_status_requests_total` por `PublicarStatus`. A `R4` criou `tests/contrato/adaptadores.rs` (módulos da árvore, `wyd-core` na composição e teto de 300 linhas), moveu os adaptadores e adicionou 1 e2e de processo que confirma `core_tick=1` no início; a revisão da `R4` removeu reexports e funções públicas sem uso, corrigiu a checagem de registro truncado no `wydcap` (4 testes de erro: versão, cabeçalho e registro truncados e CRC) e tornou o e2e de composição determinístico sem `sleep`. A `R5` adicionou 6 testes unitários em `bootstrap/contas` (hash argon2id, arquivo existente, arquivo vazio, credencial ausente, usuário inválido e flag de login: desligado não cria, ligado gera), 2 de parsing das sondas em `bootstrap/configuracao`, 1 de `--ready` em `adaptador/entrada/http/saude` e 1 de contrato em `tests/contrato/monitoramento.rs` para Compose/Dockerfile; o `docker compose up -d` foi observado com os cinco serviços healthy. A `R6` provou a stack real: o login CPSock real passou nos dois canais com credencial correta/errada e conta inexistente via `WYD_E2E_ANEXAR=1` em `127.0.0.1:8281` e `127.0.0.1:8282`; de dentro da rede (`docker exec wyd-portal-1 node`), `/health` e `/ready` dos dois canais responderam 200, `/metrics` dos dois respondeu 200 com `wyd_server_uptime_seconds` e `wyd_server_channels_published`, `POST /internal/v1/control` de kick e broadcast respondeu 200 `{"delivered_to":1}` nos dois canais, e `/admin/monitoramento/jogadores` respondeu 200 sem “Não medido” com métricas reais da fonte configurada (sessão temporária criada e revogada via gateway). Em `tests/e2e/login_dois_canais.rs` o e2e agora prova também health/ready/métricas, kick/broadcast 200 e 401 com token errado nos dois canais; `tests/contrato/monitoramento.rs` ganhou guarda da URL de métricas do portal e das URLs de controle dos dois canais (16 testes de contrato; 155 no crate: 113 lib, 0 main, 16 contrato, 8 e2e, 18 integração; `pg` desligado). `LCLI-03`, `LPRT-03` e `LPRT-06` seguem abertas: a prova usa os bytes medidos do legado, não o `WYD.exe` real.

Metas de cobertura: **85% de linha** e **80% de ramo** no `wyd-server`, com `cargo llvm-cov -p
wyd-server`; **100% das rotas e sondas** (health, ready, serv00, controle, métricas) com caso
200/erro; **100% dos dois canais** no e2e de login. O dreno PostgreSQL tem alvo de sistema próprio
e não entra na meta de linha do processo. O piso aplicado no CI, o recorte e o que fica fora da conta
estão em [`medicao-de-cobertura-dos-oito.md`](../../../medicao-de-cobertura-dos-oito.md) §2 e §3.

A `R7` fechou as guardas de arquitetura: `tests/contrato/importacao.rs` reprova imports de `crate::`
fora das camadas permitidas (inclui prova com árvore sintética inválida) e `tests/contrato/adaptadores.rs`
prova que a guarda de teto reprova pelo nome do módulo acima de 300 em árvore sintética, mantendo
`src/` inteiro dentro do teto. O `.env.example` revisado e as páginas atualizadas fecham a fila; os
checks da entrega (`cargo fmt --check`, `clippy --all-targets -- -D warnings`, `cargo test`,
`make doc-build`, `docker compose config --quiet`, `cargo doc --no-deps` e `git diff --check`) ficam
verdes, sem alteração de CI. O `cargo doc --no-deps` também revelou imports antigos de
`wyd_server::capture` na CLI `wyd-captura` (`wyd-client/tools`), corrigidos para
`wyd_server::adaptador::captura::ecap` com as reexportações mínimas do ECAP.

## 7. Variáveis de ambiente e contratos

**Variáveis de ambiente:** a tabela lista cada chave que o código lê, com uso, formato e onde ela
aparece. `Uso`, `Formato` e `Onde` são o contrato de comentário do `.env.example`.

| Variável | Uso | Formato | Onde é usada |
|---|---|---|---|
| `WYD_SERVER_GROUP_ID` | grupo da instalação | inteiro de 0 a 9 | `bootstrap`, log e Compose |
| `WYD_SERVER_CHANNEL` | canal do processo | inteiro; um por processo | `bootstrap` e Compose |
| `WYD_SERVER_HEALTH_BIND` | bind só das sondas HTTP (`/health`, `/ready`, `/serv00.htm`); o controle TLS vive em `WYD_SERVER_CONTROL_BIND` desde a `FATIA-002` | `IP:porta` | `bootstrap/configuracao` / `bootstrap/controle_tls` |
| `WYD_SERVER_METRICS_BIND` | bind de `/metrics` | `IP:porta` | `bootstrap/configuracao` |
| `WYD_SERVER_GAME_BIND` | bind da porta de jogo | `IP:porta` | `bootstrap/configuracao` |
| `WYD_SERVER_CPSOCK_BIND` | bind do login CPSock | `IP:porta` | `bootstrap/configuracao`, `adaptador/entrada/cpsock` |
| `WYD_SERVER_CONTROL_TOKEN` | Bearer do controle HTTP | texto aleatório; nunca em log | `adaptador/entrada/http/controle` e `aplicacao/executar_controle` |
| `WYD_SERVER_CONTROL_URLS` | URL de controle por canal | `grupo:canal=URL`, separado por vírgula | `docker-compose.yml` (admin) e `wyd-admin` |
| `WYD_SERVER_ACCOUNTS` | arquivo `login:senha_hash[:pin_hash]` | caminho no container | `bootstrap/configuracao` e `bootstrap/contas` |
| `WYD_SERVER_LOGIN_USER` | conta de dev criada no start | texto até 16 caracteres, sem `:` | `bootstrap/configuracao` (lido para `bootstrap/contas`) |
| `WYD_SERVER_LOGIN_PASSWORD` | senha de dev; só o hash fica | texto; trocar no ambiente local | `bootstrap/configuracao` (lido para `bootstrap/contas`) |
| `WYD_SERVER_FEATURES` | features ligadas | lista por vírgula; `-login` desliga | `dominio/canal` (lido em `bootstrap/configuracao`) |
| `WYD_SERVER_DELIVERY_INTERVAL_MS` | intervalo do dreno | inteiro em ms | `adaptador/saida/postgres` e `aplicacao/drenar_entrega` |
| `WYD_SERVER_DELIVERY_BATCH` | tamanho do lote do dreno | inteiro maior que 0 | `adaptador/saida/postgres` e `aplicacao/drenar_entrega` |
| `WYD_DB_URL_GAME` | DSN do estado de jogo e da sessão persistida | URL PostgreSQL; ausência é log (login sem persistência) | `adaptador/saida/postgres` e `bootstrap/servicos` |
| `WYD_CAPTURE_SEM_CLIENTE_SECS` | prazo do ECAP sem cliente | inteiro em segundos | `adaptador/captura/ecap/config` |
| `WYD_CAPTURE_OCIOSO_SECS` | prazo de ociosidade do ECAP | inteiro em segundos | `adaptador/captura/ecap/config` |
| `WYD_CAPTURE_MAX_SESSAO_SECS` | teto de sessão do ECAP | inteiro em segundos | `adaptador/captura/ecap/config` |

**Lacuna de documentação fechada (`V`, 2026-12-14):** o `.env.example` documentava as portas
publicadas, o grupo, as contas, as features, o token e as URLs, e **onze** chaves que o código lê não
tinham linha lá: `WYD_SERVER_CHANNEL`, `WYD_SERVER_HEALTH_BIND`, `WYD_SERVER_METRICS_BIND`,
`WYD_SERVER_GAME_BIND`, `WYD_SERVER_CPSOCK_BIND`, `WYD_SERVER_DELIVERY_INTERVAL_MS`,
`WYD_SERVER_DELIVERY_BATCH`, `WYD_DB_URL_GAME`, `WYD_CAPTURE_SEM_CLIENTE_SECS`,
`WYD_CAPTURE_OCIOSO_SECS` e `WYD_CAPTURE_MAX_SESSAO_SECS`. As 11 linhas foram escritas com `Uso`,
`Formato` e `Onde` na seção de binds e limites do servidor, e a §7 passa a ter 18 chaves com 18
linhas no arquivo. A `R7` revisou o `.env.example` em 2026-12-15 e mantém a exigência de linha comentada de cada chave nova antes do aceite.

Nenhuma variável nova nasce sem linha comentada no `.env.example`; segredo não entra em
documento, teste ou imagem. O `wyd-server` **não** é o `wyd-admin`: o admin tem token de serviço,
rotas administrativas e porta 7600; o server tem token de controle, canais e portas 7101/7102.

## 8. Riscos e decisões abertas (`H`/`P`)

| Risco/decisão | Efeito | Mitigação |
|---|---|---|
| mover login e mudar bytes | cliente não autentica | `R4` separa sem alterar wire; teste e2e real |
| dois canais no mesmo processo | sessão e porta colidem | um processo por canal; teste de stack |
| logar token/senha | vazamento | redigir e testar log |
| dreno sem banco | entrega perde item | ausência de DSN é warn; teste PostgreSQL |
| controle sem timeout | admin trava | mitigado em 2026-12-18: handshake de 5 s, atendimento HTTP de 2 s, cabeçalho de 16 KiB e corpo de 8 KiB (`lacunas.md` §27) |
| handshake sem captura completa | protocolo ainda é `H` | manter lacuna aberta; não promover fixture |

Decisões do dono: as 17 perguntas foram respondidas em 2026-12-14 — o registro está em
[`checklist-aceite-donos.md`](../../../checklist-aceite-donos.md) §3.1. A decisão de `config`/`auth` foi tomada pelo dono em 2026-12-14 e está na §8.1.

### 8.1 Decisão registrada — `config` e `auth`

- **Pergunta:** `config/mod.rs` e `auth/mod.rs` têm 1 linha cada. Eles viram contrato ou saem? A fase
  `R0` pede a decisão; o dono decidiu em 2026-12-14 pela opção A, registrada abaixo e aplicada na `R0`.
- **Opções:**

| Opção | O que muda | Custo e risco |
|---|---|---|
| A — remover os dois | configuração fica em `bootstrap/configuracao` e o token em `adaptador/entrada/http/controle`, onde o código já os lê | nenhum contrato novo; a `R7` revisou e mantém a exigência de linha de cada chave no `.env.example` |
| B — `config` tipado, remover `auth` | as 18 chaves ganham um tipo único; `auth` sai | cria um segundo lugar de configuração antes da `R3`; risco de divergir de `bootstrap` |
| C — manter os dois com contrato | as duas capacidades passam a existir | dois contratos sem consumidor medido; o `R0` vira trabalho sem uso |

- **Recomendada: A. Escolhida: A (2026-12-14).** Efeito: os dois arquivos saem do crate; a
  configuração fica em `bootstrap/configuracao` e o token em `adaptador/entrada/http/controle`. Custo aceito: `config` nasce em
  `bootstrap` em vez de um módulo com nome próprio, e a `R7` revisou e mantém a linha de cada chave no
  `.env.example`.

## 9. Alinhamento com o jogo

- `canais-e-cidadania.md` define servidor × canal; o processo carrega **um** canal.
- Login CPSock é a porta de entrada; autenticação e seleção de personagem são passo 0.
- Estado de personagem, item e quest vem do `wyd-db`; o server não inventa linha.
- Entrega de item usa fila do banco; não duplica recompensa.
- Administração (kick, broadcast, canal) chega pelo controle HTTP; o server valida e registra.
- Mapas, NPCs, mobs e combate pertencem ao `wyd-core`; o server compõe o processo.
- Classes, skills, quests, itens, economia, progressão e raça não são regra do server. Não há raça
  jogável; classe e linhagem vêm do personagem. O server carrega o estado do banco e delega a regra.
  Por decisão de 2026-12-17 (opção A, `lacunas.md` §19), `economy/repasse` fica fora do `wyd-server`;
  o passo 6 fecha com `movement/deslocamento`.

**Herança dos três pilotos:** camadas e fronteira (§3/§4), mapa de migração (§4.1) e citação de GAP
por seção e item (`Q13` = A) são exigência deste plano. A auditoria de organização de `wyd-db`,
`wyd-admin` e `wyd-portal` é referência de leitura, não cópia.

**GAPs do inventário aplicáveis (`GAP_INVENTORY`, lido em 2026-12-14):** o `GAP_INVENTORY` registra diretamente o item 5 dos “Próximos
passos medidos” — `wyd-server` no Compose, com três binários, dois processos de canal e login com
arquivo de contas. O plano fecha esse débito com `bootstrap/contas`, login ativo e dois canais. Também se aplicam `wyd-portal`,
“Próximos passos medidos” item 3 (cobertura de 85% e integração); `wyd-admin`, “Gaps / pendências”
5; `wyd-portal`, “Gaps / pendências” 5; e `wyd-db`, “Gaps / pendências” 10 (teto de 300). O servidor
continua **server**, não `admin`.

## 10. Definição de pronto e o que não entra

Pronto quando: cada área tem camada e dono, arquivos grandes foram divididos, login real funciona
nos dois canais, controle/métricas/health são provados na rede e o Compose sobe sem loop.

Não entra: reescrever protocolo, implementar mundo, substituir `wyd-db`, criar uma segunda cópia
de regra ou mudar o CI.
