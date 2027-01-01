# Gap Inventory — estado e pendências

Data: 2027-01-01 (última revisão; medições de 2026-12-23/27 mantidas onde não remedidas). Fonte de medição e estado corrente do planejamento. Contagens de arquivos/linhas e totais de testes (`cargo test ... -- --list`, sem features salvo indicado) remedidos em 2026-12-23; a prova de execução verde de cada suíte está nas docs donas.

## Estado medido

| Fato | Estado atual |
|---|---|
| Série de migrations | 43 arquivos `.sql`, `0001`–`0043`, em `crates/wyd-db/migrations/` (`SCHEMA_VERSION = 43`, 111 tabelas) |
| Seeds | 7 arquivos em `crates/wyd-db/seeds/` |
| ADRs | 28 arquivos `adr-*.md` em `wyd-docs/docs/sistemas/` |
| Páginas publicadas | `wyd-docs/docs/`, validadas por `make doc-build` (Zensical `--strict`) |
| `wyd-client/tools/` | CLI `wyd-captura` restaurada em 2026-12-15 e membro do workspace (58 testes verdes em 2026-12-26, incluindo a guarda de 300 linhas; desde 2026-12-17 suporta duas sessões ECAP simultâneas em loopbacks distintos com `serverlist.bin` próprio por cliente; desde 2026-12-18 o adaptador gera o `serverlist.bin` misto com `--dois-canais` — canal 1 `127.0.0.1`, canal 2 `127.0.0.2` — e a guarda de `--client-dir` recusa diretório já adaptado ou compartilhado entre duas sessões abertas antes de gravar o backup); em 2026-12-18 o cliente TCP de controle (`src/controle.rs`) ganhou prazos de conexão (500 ms), escrita (500 ms), leitura (15 s) e total (16 s), teto de resposta de 64 KiB e `ErroControle` tipificado, com 12 testes novos (11 no módulo e 1 em `main.rs`); `wyd-client/files/` do cliente fica fora do git; as 34 sessões de 2026-12-20/21 foram perdidas na limpeza do disco e a execução recomeçou em 2026-12-30 em `D:\WYD\capture` (infra local reconstruída, 43 migrations + seeds, contas `teste01` e `admin1`..`admin5` do `.env`, `contas.seed`/`contas.dev` gerados): 9 sessões completas prontas para segunda leitura (`verify` exit 0, `complete=true`, `client_changed=false`, `restore` exit 0; A1, A2, F-login, F-personagem, F-login recusa, F-cena com `cena-carregada` e teleporte recusado por `rota_ausente`, F-movimento com 4 passos, F-habilidades e F-guilda como evidência negativa; índice em `D:\WYD\capture\LEIAME.md`), 0 aceitas; captura aceita/golden pendente de segunda leitura independente (`LCLI-03` fechada como decisão de escopo/registro em 2026-12-16) |
| `wyd-protocol` | `P0`–`P5` executadas (a `P3` em 2026-12-17: `codec/{ofuscacao,checksum,numero}.rs`, payloads por assunto em português e `selecao`/`estado_personagem`/`entrada_em_cena` ≤300 linhas; mesmos bytes de fixture e nenhum opcode alterado; `tests/contrato/pacotes.rs` = 11; a `P4` em 2026-12-17: `src/gerado/{opcodes,palavras}.rs` isolados, gerador histórico/versão/comando documentados em `gerado/mod.rs`, `tests/contrato/gerado.rs` = 5 (integridade, reprodução, diff zerado de `--verificar`, caso negativo e uso/entrada inválida) e roundtrip = 6; a `P5` em 2026-12-17: `tests/propriedade.rs` = 3 testes de tamanho/fuzz, `tests/qualidade/guardas.rs` + `guardas/regras.rs` = 8 testes de IO/dependências com dispensa restrita a `src/bin/gerar/`, teto de 300 com `src/gerado/` dispensado e nome `src/erro.rs` sem `error.rs`, roundtrip dos 28 layouts); o gerador versionado `LPRT-16` foi entregue em 2026-12-17 em `src/bin/gerar/` (`wyd-protocol-gerar`, 3 `.rs`, 605 linhas) com entrada `entrada/7662/{opcodes.tsv,palavras.txt}`, saída determinística e `--verificar`; 28 layouts portados (`CNFAccountLogin`, `CNFCharacterLogin`, `CharacterLoginFail` entraram em 2026-12-16 para seleção/entrada em cena), 42 `.rs` em `src/` (6.748 linhas; 39 da biblioteca e 3 do comando gerador), 49 funções públicas, 10 `.rs` de teste, 3 alvos e 116 testes verdes (73 lib, 34 contrato, 6 integração, 3 propriedade); 198 opcodes, 170 sem layout (`H`); `LPRT-03`/`LPRT-06` fechadas em 2026-12-16 como decisão de escopo/registro; capturas reais do `WYD.exe` executadas em 2026-12-20/21 (A1 completa em 2026-12-21; 34 sessões com bruto, 6 completas, 0 aceitas; `registro-do-cliente.md` §7.3), mas 0 de 5 famílias de golden aceitas; plano `P0`–`P5` concluído, sem fase `P6` definida; paridade real/golden depende da aceitação da captura A1 (segunda leitura independente e anonimização), sem dados inventados |
| `wyd-sim` | `S0`–`S5` concluídas em 2026-12-15/17 (`S3` fechou em 2026-12-17): 36 `.rs` em `src/` (1321 linhas; maior `dominio/progressao.rs`, 125; nenhum acima de 300), 29 funções públicas, 11 arquivos `.rs` de teste (1083 linhas), 4 alvos (`aplicacao`, `cenario`, `contrato`, `propriedade`) e 70 testes verdes (34 lib, 4 aplicação, 1 cenário, 30 contrato, 1 propriedade); `modelo/`, `dominio/`, `aplicacao` e `cenario/{entrada,execucao,relatorio}` puros, com `scenario` como fachada de compatibilidade; `tests/cenario/paridade.rs` fixa a fixture `tests/fixtures/cenario/cenario.json` (entrada, texto canônico, `vida_final`, hash `cf856b3680e44e50`) e prova repetição, versão e agregação; `S5` fechada com `tests/qualidade/guardas.rs` (7 testes) + `tests/qualidade/guardas/regras.rs`: varredura real de `src/` reprova IO/rede/processo/ambiente (22 termos) e dependência de produção (`Cargo.toml` sem `[dependencies]`, `serde_json` só em dev), guarda de teto varre `src/` e `tests/` e reprova pelo nome em ordem determinística (300 aceito; 301/302 reprovados), com `cargo doc --no-deps -p wyd-sim` verde; `S3` devolveu `economy` (`dominio/economia.rs::repasse`, `LSIM-08`, com `modelo/dinheiro.rs` e fixture `economy.json`, 7 vetores) e `movement` (`dominio/movimento.rs::deslocamento`, `LSIM-09` fechada com a expressão A adotada pelo dono em 2026-12-17, fixture `movement.json`, 8 vetores), fachadas `economy`/`movement` e casos de uso `aplicacao/{resolver_drop,calcular_progressao}.rs` provados em `tests/aplicacao.rs` (4 testes); plano de camadas concluído e sem item pendente executável no crate; em 2026-12-17 o passo 6 do `wyd-server` passou a consumir `movement/deslocamento` (`LSIM-09`, `FORMULA_VERSION = 1`) no fluxo `Action.speed` → `SessoesDoCanal` → `PresencaDoCanal` → `MotorDoCanal`; CI intacto (piso de 90% não alterado nesta fila) |
| `wyd-launcher` | `L0`, `L1`, `L2`, `L3`, `L4`, `L5` e `L6` executados em 2026-12-15 e `U1`–`U4` da UI executadas em 2026-12-16: 71 `.rs` em `src/` (7 em `api/`, 771 linhas; 5636 linhas no total; `adaptador/processo/{mod,apoio,testes}.rs` com 227, 217 e 183 linhas e `dominio/build_wyd.rs` com 68), 23 `.rs` de teste (3760 linhas), 171 testes verdes (77 lib, 11 unidade, 52 contrato, 31 integração; 2 de processo Linux em `tests/integracao/processo.rs`) + 66 da UI (13 em `tests/estado.rs` + 50 em `tests/comando.rs` + 3 em `tests/qualidade/guardas.rs`, sem inline; 3 arquivos de teste com 1830 linhas; 8 novos em 2026-12-19); `modelo/`, `dominio/` e `aplicacao/` puros sobre portas, fachadas preservam a API, `adaptador/` contém HTTP, arquivo, processo, relógio e formatos `serverlist`/`Config.bin`/`WYT`, `api/` é a fronteira fina da UI (`Api::com_portas`, `ErroApi`, `Progresso`/`PlanoAtualizacao` tipados) e a UI importa só `wyd_launcher::api`, sem `TrustStore`/`verify`/`patch::aplicar`; `contrato/modelo_dominio.rs`, `contrato/aplicacao.rs`, `contrato/adaptadores.rs`, `contrato/interface.rs` guardam o contrato puro, os casos de uso com dublês, as portas e a API fina; `qualidade/apoio.rs`, `qualidade/importacao.rs` e `qualidade/ui.rs` guardam pureza, importação/teto de 300 por nome, adaptadores e fronteira da UI (aceitando o crate irmão `wyd_launcher_ui`); a UI tem 13 `.rs` em `src/` (921 linhas; `main.rs` com 103, `estado.rs` 253 com `EstadoDaTela`/`TransicaoInvalida`, `erro.rs` 81, `comandos/` 298 em 6 arquivos e `adaptador/` 164 em 3 arquivos), todos ≤300; a página em `web/` tem 3 arquivos (478 linhas: `index.html` 111, `estilo.css` 136, `tela.js` 231), sem inline, com acessibilidade e 4 testes de página; `modelo/configuracao/`, `dominio/verificacao/` e `dominio/assinatura/` foram divididos em 14 módulos ≤300 (maior `dominio/canonizacao.rs`, 262); `L6`, `U1`–`U4` e `U6` concluídas; em 2026-12-18 a revisão de endurecimento limitou `FonteHttp` ao `size` declarado no manifesto (`lacunas.md` §5; 7 testes em `atualizacao.rs`); em 2026-12-19 a revisão de supervisão de processo (`lacunas.md` §6) desanexou `stdin`/`stdout`/`stderr` (`Stdio::null`) e recolhe o filho em thread de fundo com `wait` (kill+wait se a thread falhar), sem zumbi nem pipe preso, com 2 testes Linux que falhavam antes; `tests/qualidade/guardas.rs` fecha importação/borda Tauri/teto 300 por nome (árvore sintética 300/301); `U5` (smoke Windows/WebView) está bloqueado por Windows/MSVC/WebView2 e foi pulado, com limitação de CI Linux sem WebView registrada; `Q-LC-1`/`Q-LC-2` aguardam captura do cliente; `Q-LC-4` foi atualizada em 2026-12-29 (sync grava só `serverlist.bin` e `sn.bin`, sem `serverlist.cache.json`; o fluxo §5 existe em `crates/wyd-launcher/src/aplicacao/sincronizar_canais.rs` e o portal tem a rota pública `/api/canais`); `lista-de-canais.md` segue proposta de byte (`E1`–`E9`, `E5`/`E8` dependem da captura); `G-19` depende do texto do portal (`public/` sem termos) e de atalho Windows; `U5` e `LLCH-04` (NSIS/updater) seguem bloqueados por Windows/MSVC/WebView2/NSIS; `C6` do `wyd-core` concluída em 2026-12-16 e nenhum próximo item desbloqueado no `wyd-core` (`C5` bloqueada por `LPRT-03`/captura e catálogo/curadoria do `wyd-db`); instalador/updater não existem |
| `wyd-core` | `C0`–`C4`, `C6` e a opção A da `Q-CORE-5` (`LCORE-22`) aplicadas em 2026-12-15/17: 57 `.rs` em `src/` (2739 linhas; maior `aplicacao/sessao.rs`, 242; nenhum acima de 300), 75 `pub fn`, 8 arquivos de teste (2096 linhas) e 68 testes verdes (20 lib + 48 unidade em `tests/unidade.rs` com `classes`, `combate`, `guardas`, `portas`, `sessao`, `skills_quests`, `tick`; `tick.rs` 12, `portas.rs` 4, `guardas.rs` 6, `sessao.rs` 15); `modelo/` e `dominio/` por assunto (fachadas `entities`/`scene`/`combat`/`classes`/`skills`/`quests`/`ai`), portas/adaptadores em memória de eventos, persistência e relógio; `C3` moveu a orquestração para `aplicacao/tick.rs` (194 linhas) e os seis sistemas em `sistema/*.rs` (`mod` 160 + seis arquivos 112 linhas), `modelo/sorteio.rs` (41) e manteve `tick/mod.rs` (7) como fachada; `C4` (2026-12-16) criou `porta/relogio.rs` (11) e `adaptador/memoria/relogio.rs` (47), injetou as três portas por `Simulacao::com_portas` (com `nova` preservando a API do `wyd-server`), leu o relógio em `entrada`, publicou o evento `tick` em `saida` sem gravar persistência e deixou a gravação em `Simulacao::checkpoint` explícito no release (`LCORE-02`), com `FalhaDePersistencia` devolvendo todas as falhas em ordem sem parar as gravações seguintes, `PortaDePersistencia` restrita a `salvar` (`RepositorioEmMemoria::carregar` no adaptador de teste); testes com dublês provam relógio/eventos/checkpoint, múltiplas falhas e no-op vazio sem relógio real; o contrato C4 `CoreRepository`/`UnitOfWork` da §3.2 foi implementado em 2026-12-16 em `modelo/sessao.rs`, `porta/core_repository.rs` e `aplicacao/sessao.rs`, com `SaveCharacterPosition`/`salvar_posicao_personagem` e 11 testes de dublê; em 2026-12-17 a `Q-CORE-5` (opção A) acrescentou `OpenSessionWithHandoff`/`HandoffAlreadyConsumed`/`abrir_sessao_com_troca` e 4 testes (15 no total); `C6` (2026-12-16) adicionou `tests/qualidade/guardas.rs` (6 testes) com varredura real de `src/`/`Cargo.toml` e árvore/manifesto sintéticos provando 300 aceito/301 reprovado pelo nome de módulo, importação entre camadas/domínio, termos proibidos (drivers, I/O e SQL) e dependência de produção restrita a `wyd-sim`; plano de camadas concluído; `C5` bloqueada por `LPRT-03`/captura e catálogo/curadoria do `wyd-db`; não há próximo item desbloqueado no `wyd-core`; colisão de tiles segue `H` (`LCORE-15`) |
| `wyd-db` | `W0`–`W5` concluídas em 2026-12-11/13; adaptador PostgreSQL do contrato C4 (`CoreRepository`) implementado em 2026-12-16 em `adaptador/postgres/core_repository/` (leitura, commit transacional, idempotência e erros tipados; ponte síncrona multi-thread), com `SaveCharacterPosition`/`character_position_update` e, desde 2026-12-17, `OpenSessionWithHandoff` consumindo `game.channel_handoff` na mesma transação da abertura (`13` cenários em `tests/sistema/core_repository.rs`, incluindo replay, rollback e concorrência); métodos públicos `AdaptadorCore::conta_por_login` (login) e `listar_personagens` (seleção/entrada em cena, com consulta em `adaptador/postgres/personagem/lista.rs`) adicionados em 2026-12-16; 148 `.rs` em `src/` (17.075 linhas), `wyd-core` adicionado como dependência do crate; auditoria `B0` aceita em 2026-12-12 e `B1`/`B2`/`B3`/`B4` entregues (`B2` índice de custódia em `0034_custodia_listing_ref.sql`; `B3` série renumerada e seeds fora; `B4` sete seeds e `plano-seeds-dev` aceito em 2026-12-13); `B5` sem pendência executável no repositório (GRANTs na série, `make doc-build` verde; rotina operacional de expurgo é de `wyd-ops`); `A11` aguarda captura; `A20` tem implementação TOTP no portal e segue `EXT` até reclassificação do titular; `M21` tem 19 páginas/23 rotas e divergências mapeadas em `rotas-e-permissoes.md` §7, também `EXT` até o titular; em 2026-12-22/23 o seed do Aprendiz passou a `learned_skill_mask=0`/atalhos `255`/0 linhas de skill (164 em `character_skill`, 36 em `character_learned_skill` em banco novo) e `personagens.sql` converge banco antigo (`lacunas.md` §42) |
| `wyd-bots` | `B0`–`B6` aplicadas em 2026-12-15/16: `modelo/` e `dominio/` puros, portas de cliente HTTP/CPSock, relógio, ambiente e saída, `aplicacao/` com QA, carga, convivência, login e movimento isolados, `bootstrap/` com CLI fina (`qa`, `carga`, `convivencia`, `login`, `movimento`) e `adaptador/{cliente/{http,cpsock},ambiente/local,relatorio/{texto,json}}`; `reporting` guarda dados e aprovação; 37 `.rs` em `src/` (2719 linhas; maior `adaptador/cliente/cpsock.rs`, 281, nenhum >300), 6 `.rs` de teste (2153 linhas) e 79 testes verdes (33 lib, 11 contrato, 12 cpsock, 5 jogo, 18 sistema); em 2026-12-18 o cliente HTTP ganhou `ConfiguracaoHttp` (conexão 500 ms, recebimento 500 ms, total 1 s e corpo 64 KiB, configuráveis), leitura em streaming e `ErroHttp` tipificado, com 7 testes novos em `tests/sistema.rs` (incluindo cabeçalho incompleto e corpo menor que `Content-Length`, que viram `Leitura`) e 2 adicionais em `http/testes.rs` (4 no total); em 2026-12-18 o cliente CPSock ganhou prazo total único em `adaptador/cliente/cpsock/prazo.rs`, com 2 testes novos em `tests/cpsock.rs` (conta-gotas e atraso entre fases); em 2026-12-18 o gateway e os demais clientes HTTP do `wyd-portal` foram endurecidos (linha `wyd-portal`); em 2026-12-18 o cliente TCP de controle de `wyd-client/tools` (`responder`) também foi endurecido (linha `wyd-client/tools/`), sem próximo candidato registrado da revisão completa; `tests/cpsock.rs` prova login CPSock aceito e recusado, erros de protocolo (checksum, `Size`, `CNFAccountLogin`, opcode e `AlreadyPlaying` com corpo) e `mover` (seleção recusada, corpo inválido, `ClientTick` divergente, login recusado, opcodes inesperados e corpos inválidos de recusa/`CreateMob`/`Action`, além de prazo total em conta-gotas e atraso entre fases) contra o adaptador real de `wyd-server` em loopback, e `tests/jogo.rs` prova login e movimento (seleção + `Action`) com feliz, recusa e isolamento contra `atender`/`SessoesDoCanal` reais em loopback, sem `sleep`, além do caminho feliz da CLI `login`/`movimento`; relatórios texto de login/movimento não expõem conta/senha; `B5` cobre o contrato CPSock disponível e combate, skill, item, trade, quest, morte e canal ficam `H` em `LBOT-05`; `B6` (2026-12-16) fechou `tests/qualidade/guardas.rs` (4 testes; alvo `contrato` com 11) com varredura de `src/` (inclui `lib.rs`/`main.rs`), prova sintética de violação de importação/camada/dependência/termo (inclui `sqlx`) e teto de 300 reprovando pelo nome (`dominio/grande.rs (301 linhas)` em 300/301), além de `cargo doc --no-deps` verde e manual `modulos.md` atualizado; plano `B0`–`B6` concluído e sem próximo item desbloqueado no bots; `LBOT-05` segue bloqueada (`H` para combate, skill, item, trade, quest, morte e canal); CI intacto (piso de 80% não alterado nesta fila); `LBOT-03` bloqueada como medição de jogo e `LCLI-03`/`LPRT-03` fechadas como escopo/registro com captura operacional pendente |
| `wyd-server` | login CPSock real implementado e provado nos dois canais com recusa de credenciais/estado inválidos (`tests/e2e/login_dois_canais.rs`, 2026-12-15); R0/R1 removem as reservas `config`/`auth` e corrigem prontidão/controle; R2 extraiu o domínio puro (`dominio/{canal,sessao,login,controle,entrega}` sem `tokio`/`sqlx`/`std::env`); R3 criou `aplicacao/` e `porta/` com adaptadores injetados e guarda em `tests/qualidade/dominio.rs` (hoje 5 casos de uso e 6 contratos, com `sessao_persistida` e `repositorio_sessao` em 2026-12-16); R4 moveu adaptadores para `adaptador/` e separou `infra/` e `bootstrap/`, ligou `wyd-core` em `bootstrap/composicao` (`MotorDoCanal`, tick de boot e por conexão) e fechou todos os `.rs` em até 300 linhas com guarda em `tests/contrato/adaptadores.rs`; revisão da R4 removeu reexports/funções públicas sem uso e corrigiu o truncamento de registro do `wydcap` (4 testes de erro); R5 prepara contas no bootstrap, usa `--ready` no healthcheck e liga os canais no Compose a `db-init`/DSN `wyd_game`; R6 provou na stack real o login correto/errado nos dois canais, health/ready/métricas e controle kick/broadcast 200 de dentro da rede e o monitoramento do portal sem “Não medido”, com e2e dos dois canais e contrato do Compose ampliados; R7 fechou o teste de importação entre camadas e a guarda de 300 linhas reprovando pelo nome do módulo, revisou o `.env.example` e atualizou métricas, plano de testes e páginas; em 2026-12-16, `bootstrap/composicao` ligou `Simulacao::checkpoint` ao release de cada conexão e ao shutdown (mundo vazio é no-op no core, sem chamar a porta), com dublê de `PortaDePersistencia` em 3 testes (checkpoint grava; mundo vazio não grava; falha vira `Erro::Persistencia`), e a persistência real de sessão/personagem entrou no login CPSock via `RepositorioSessao`, `SessoesDoCanal` e `SessaoPostgres` (abre `game.session` antes do CNF, libera com motivo no fim, seleciona/carrega sessão e personagem), com o release do CPSock ligado ao checkpoint via `CheckpointDeSessao`/`CheckpointPostgres` sobre o adaptador C4 real (com `vincular` e `SaveCharacterPosition`; produção compartilha o mesmo `SessaoPostgres` entre sessão e checkpoint; sem DSN, adaptadores em memória; 13 testes com dublê na aplicação (8 em `testes.rs` e 5 em `testes_limpeza.rs`), 3 sem banco em `SessaoPostgres`, 7 sem banco em `CheckpointPostgres`, 6 no CPSock incluindo checkpoint no release e diagnóstico explícito de `CheckpointAusente`/`CheckpointSemPosicao`, `bootstrap::servicos::testes` provando o checkpoint real e o relatório por sessão no mesmo `SessaoPostgres` do CPSock, `tests/sistema/sessao_pg.rs` real em PostgreSQL 17 descartável sob `pg`, 5 verdes, incluindo 100 ticks com entidade vinculada sem alterar `game.character` antes do release, gravação pelo checkpoint explícito no release, release real de `SessoesDoCanal` com personagem selecionado gravando `pos_x`/`pos_y`/`version` e diagnóstico explícito sem posição da própria sessão mesmo com outra sessão no mundo, e `tests/sistema/sessao_processo_pg.rs` com 5 testes de processo real + cliente TCP + PostgreSQL 17 provando sessão viva, seleção, release `disconnect`, gravação recusada sem CNF, banco indisponível sem CNF, relogin que recupera a posição/versão do checkpoint e troca de canal `/srv` 1→2→1; `SessaoPostgres::abrir` usa pool preguiçoso para o listener aceitar TCP com banco fora e falhar o login com `Erro::Persistencia` sem CNF); o e2e `tests/e2e/login_com_dsn.rs` provou o login real nos dois canais em PostgreSQL 17 descartável e dois processos reais com DSN (sessão viva, personagem consultado pelo adaptador de produção e release `disconnect`, sem `sleep`); em 2026-12-16 o fluxo CPSock de **seleção de personagem e entrada em cena** foi implementado (`dominio/encodacao.rs` CP1252, `cpsock/resposta_selecao.rs`/`selecao.rs`, `CNFAccountLogin` 2008 B com lista da conta, `CharacterLogin` 20/36 B → `CNFCharacterLogin` 1832 B + `CreateMob` 232 B, `CharacterLoginFail` 12 B, `listar_personagens` no `wyd-db`/`RepositorioSessao`) e provado no mesmo e2e real: login, seleção de `Caçadora` slot 3, entrada em cena, `game.session.character_id` persistido na mesma linha viva e release `disconnect` contra PostgreSQL 17 descartável e dois processos reais, log `result=em_cena sessao=79 conta=1 personagem=1 slot=3 client_id=79`, sem `sleep`; em 2026-12-16 o vínculo de produção entre entidade e sessão/personagem foi ligado sem depender do fio (`porta::mundo::PresencaNoMundo` implementado por `bootstrap::presenca::PresencaDoCanal`, injetado em `SessoesDoCanal::com_mundo` por `bootstrap::servicos`; seleção cria entidade em `posicao_inicial()` e chama `vincular`, release faz despawn e `limpar_sessao`; `limpar_sessao` remove alvos e contagem sem reter ids de entidades, com teste unitário de não retenção e teste real de duas sessões liberadas em sequência em `tests/sistema/sessao_pg.rs`), e o CPSock trata `Action`/movimento (`MotorDoCanal::mover_para`, avanço de 1 tick com limite da cena 0×0 na época; superado em 2026-12-21, `lacunas.md` §39, resposta `Action` com `HEADER.ID=30000`, posição resultante e `ClientTick` ecoado; 2 testes em `testes_movimento.rs`, incluindo falhas sem resposta, e e2e real com passo tick 77 destino `(7,9)` respondendo `(0,0)` e release gravando posição/versão no checkpoint); 184 `.rs` em `src/` (28.057 linhas; maiores `adaptador/entrada/cpsock/testes_selecao.rs`, `testes_rede.rs` e `selecao.rs`, 300), 202 funções públicas, 28 arquivos de teste, 422 testes listados sem `pg` e 442 com `--features pg` (20 de sistema; 20 executados em PostgreSQL 17 descartável em 2026-12-23); troca de canal em jogo `/srv` implementada com token HMAC de uso único, consumo durável/atômico em `game.channel_handoff` (`0039`), validação de `game.server_channel`, release da origem com checkpoint e relogin no destino sem senha, com testes CPSock em memória e e2e reais entre dois processos/PostgreSQL cobrindo 1→2→1, replay no mesmo processo e após reinício do destino, canal desabilitado/manutenção/lotado e consumo/abertura atômicos via `Operacao::OpenSessionWithHandoff` com rollback em falha (opção A da Q-CORE-5 em 2026-12-17; compensação removida; validação em PostgreSQL 17 descartável passou 73/73 no alvo `sistema` do `wyd-db` (13/13 em `core_repository`) e 14/14 no alvo `sistema` do `wyd-server` em 2026-12-17; `lacunas.md` §21); R0–R7 aplicados; catálogo de mapas/cena jogável continua fora (o passo 6 passou a consumir o deslocamento `LSIM-09` em 2026-12-17, §19); em 2026-12-17 o CPSock fechou o consumo de controle (`kick`/`broadcast`): `dominio/controle.rs` lê o JSON real do admin (`scope` objeto `all`/`group_id`+`channel`) com `EscopoBroadcast` tipado, `porta/controle.rs` ganhou `aguardar`/`SessoesDeControle`, `aplicacao/consumir_controle.rs` aplica o lote, `cpsock/{controle,servidor,conexao}.rs` consome a fila enquanto o listener está no ar, entrega `MessagePanel` CP1252/128 B no escopo e encerra só o alvo do `kick` com `ReleaseReason::Admin` (idempotente com o admin), sem logar texto/token; 5 testes de domínio, 2 de aplicação, 1 unitário e 4 de fio (`testes_controle.rs`/`testes_controle/repo.rs`) novos; 184 `.rs`, 28.143 linhas, 202 `pub fn`, 28 arquivos de teste, 422 testes listados sem `pg` e 442 com `--features pg` (20 de sistema; 20 executados em PostgreSQL 17 descartável em 2026-12-23); em 2026-12-17 o CPSock também fechou a conversa de jogo completa de `G-05` via `_MSG_MessageChat` (`0x0333`): `dominio/conversa.rs` + `conversa/{linha,alcance,filtro,testes}.rs`, `porta/conversa.rs`, `aplicacao/sessao_persistida/{conversa,mundo}.rs`, `adaptador/entrada/cpsock/{chat,conversa}.rs` e `adaptador/saida/postgres/sessao.rs` sobre `atributos_de_chat` no `wyd-db` aplicam sete canais (local, global, party, guilda, sussurro, grito e GM), alcance por raio (local 18/grito 36, `H`), membros de party/guilda, par do sussurro, staff no GM, mute/filtro por sessão (`/mute`, `/unmute`, `/filtro on|off`), `MessagePanel` em recusa sem entrega, sessão preservada em linha vazia/comando ignorado/corpo inválido/comandos malformados e texto nunca em log, sem persistência (`testes_conversa.rs` + `testes_conversa/{repo,suporte,canais,erros}.rs`, 11 testes de fio; `dominio::conversa`, 7 testes unitários); a party em produção fica `None` até o subsistema de party e raios/termos/prefixo/limite seguem `H` até `F-chat`/C; em 2026-12-17 a §18 fechou o consumo de `kick`/`broadcast` pelo CPSock (`dominio/controle.rs`, `aplicacao/consumir_controle.rs`, `cpsock/controle.rs`; 5 testes unitários, 2 de aplicação e 4 de fio); em 2026-12-17 a §19 fechou o consumo de `movement/deslocamento` do `wyd-sim` no passo 6 (`Action.speed` → `SessoesDoCanal::mover_personagem_com_velocidade` → `PresencaDoCanal::mover_com_velocidade` → `MotorDoCanal::mover_para_com_velocidade`; `deslocamento(velocidade, 1, TERRENO_NEUTRO_BPS)`, `FORMULA_VERSION = 1`, cap por eixo, saturação segura, core limita à cena 0×0 e avança 1 tick; 7 testes unitários do motor, 6 da presença, `testes_movimento` checa velocidade 4 e contrato `composicao_liga_o_wyd_sim`); em 2026-12-18 a revisão da captura ECAP/peer A1 e do controle local (`lacunas.md` §28) deixou o primeiro frame do peer com prazo total e timeout ocioso sem `E_IO`, o ECAP com drenagem de 5 s/encerramento em `peer_eof` e `join` das bombas inclusive no erro, e o `--control` com linha de 4 KiB e atendimento concorrente, com 6 testes de integração novos e 3 unitários do peer movidos para `peer_a1.rs`; no estado de 2026-12-23 o crate tem 184 `.rs` em `src/` (28.057 linhas; maiores `adaptador/entrada/cpsock/testes_selecao.rs`, `testes_rede.rs` e `selecao.rs`, 300), 202 funções públicas, 28 arquivos em `tests/` e 422 testes listados sem `pg` e 442 com `--features pg` (20 de sistema; 20 executados em PostgreSQL 17 descartável em 2026-12-23); em 2026-12-21 a cena do canal passou a 4096×4096 (`LADO_DO_MAPA`) e o passo autoritativo foi medido no cliente 7662 (`lacunas.md` §39); a revisão da N3 do `wyd-net` fechou o recuo de aceite do listener CPSock (50 ms–1 s, logado e com recuperação testada) e a prova real de liberação de vaga/cota em `cpsock/testes_rede.rs` (10 testes); em 2026-12-17 a §22 fechou a sonda UDP do listener CPSock de produção (`status::servir_sonda_udp`, `8281/udp`/`8282/udp` no override do Compose, teste `listener_cpsock_ecoa_sonda_udp_na_mesma_porta_do_tcp` em `cpsock/testes_rede.rs`; `lacunas.md` §22) e a §23 fechou `/serv00.htm` na porta 80 e o alias `127.0.0.2:8281` TCP+UDP do canal 2 no override do Compose (`WYD_SERVER_STATUS_PORT=80` no `.env.example`, contrato `override_publica_status_na_porta_80_e_alias_do_cliente_7662` em `monitoramento.rs` e e2e `/serv00.htm`), sem fechar o `EPROD` completo nem o deploy/ingresso de produção; `economy/repasse` fica fora do server por decisão de 2026-12-17 (opção A, `lacunas.md` §19): o planejamento não define fluxo de imposto/loja no servidor e a §9 do plano de camadas diz que economia não é regra do server; o passo 6 fecha com o movimento `LSIM-09`; o ECAP/CLI ganharam suporte a duas sessões simultâneas em loopbacks distintos (`127.0.0.1:8281` e `127.0.0.2:8281`) em 2026-12-17 (`B5`/`E13`, `lacunas.md` §20); em 2026-12-18 o adaptador do cliente ganhou `--dois-canais` (canal 1 `127.0.0.1`, canal 2 `127.0.0.2`) e o `bootstrap/contas` passou a criar todas as contas declaradas em `WYD_SERVER_ACCOUNTS_SEED` quando o destino não existe; o procedimento operacional de dois clientes reais (`/srv`/`/w`) está em `planejamento-0.1.0/wyd-client/docs/planos/roteiro-manual-de-captura-a1.md` §12 (2026-12-18, não executado); o próximo item executável da fila do servidor é o catálogo de mapas/cena jogável, bloqueado por fonte/curadoria (`wyd-db` + arquitetura), e a captura real A1 (`WYD.exe`) segue bloqueada por operador/ambiente (cliente real com operador distinto e segunda leitura); `LCLI-03`, `LPRT-03` e `LPRT-06` fecharam em 2026-12-16 como decisão de escopo/registro, com captura real do `WYD.exe` como evidência operacional pendente; em 2026-12-22/23 a seleção passou a enviar a barra do Aprendiz vazia (`cnf.short_skill = [0xFF; 16]` e `COALESCE(..., 255)` no `wyd-db`), a visibilidade ganhou confirmação determinística, fila por sessão e separação de logs de construção × entrega, e o EOF em conta sem PIN passou a encerrar como aceite (`lacunas.md` §§29, 40.6, 42); em 2026-12-27 o CPSock ganhou 4 testes de injeção de queda depois de persistir e antes da resposta para baú e comércio (`testes_visibilidade/falha_bau_comercio.rs`), com ordem seguinte e reconexão consistentes; a revisão de 2026-12-27 removeu a trava redundante por sessão do CPSock (`wyd-server` lib 449, contrato 21) |
| `wyd-net` | 35 `.rs` em `src/` (2775 linhas; maior `adaptador/tokio/servidor.rs`, 273; nenhum >300), 89 `pub fn`, 78 testes verdes (29 lib, 17 `adaptador_tokio`, 1 carga, 5 `guardas`, 12 integração, 10 rede, 4 sessão; 6 alvos de teste + `tests/qualidade/guardas/regras.rs`); `N0`–`N5` aplicadas e revisão da `N4` (2026-12-18) corrigiu o prazo total do handshake, adicionou testes de handshake lento e de serialização de escritores concorrentes, ajustou o listener CPSock, aplicou o prazo ocioso medido à escrita do `EscritorTokio` e de `ConexaoDeRede::escrever` e cobriu EOF prematuro em `ler_exato`; a revisão da escrita (2026-12-18) eliminou a isenção das primitivas cruas: `Transporte::escrever_com_timeout(dados, prazo)` é a única escrita na porta; o primitivo único `escrever_na_metade_com_prazo` concentra timeout e `Shutdown::Both` para `ConexaoTokio::escrever(dados, prazo)` e `EscritorTokio`; `ConexaoTokio::escritor` passou a `pub(crate)` (escritor público só em `ConexaoDeRede` com o prazo ocioso do perfil); `EscritorTokio::escrever_com_limite` usa `min(prazo_ocioso, limite)`; e `SessaoDeRede::escrever` deriva o prazo restante da fase e traduz o estouro para `Erro::Recusa`, com testes reais de caminho bloqueado (prazo de 50 ms, falha em <1 s, cliente com espera máxima de 2 s) e testes de handshake; a revisão no workspace (2026-12-18) fechou a sonda em `Transporte::escrever_com_timeout`/`ler_com_timeout` com `timeout_handshake_ms`, criou `sondar_caminho` para `/ready` no `wyd-server`, removeu a escrita crua dos testes da sonda e de `tests/adaptador_tokio.rs` e confirmou `cargo check -p wyd-net -p wyd-server -p wyd-admin --all-targets` = 0; `LNET-02` (validação de versão) e `LNET-03` (sessão viva única) têm implementação verificada em 2026-12-17 (`V`) no `wyd-server` (`validar_versao`/`PROTOCOL_VERSION`; índice `ux_session_viva_por_conta` e `AlreadyPlaying`); `LNET-01` foi medida e fechada em 2026-12-17 em loopback no Compose — escada 1/10/25/50/100/200 × 60 s × 2, handshake 10,085 s, ocioso 120,769 s, taxa 486–493 req/s por conexão, saturação (1, 10) conexões em origem única, 0 recusas (`wyd-ops/docs/planos/medicoes-lnet-01-lbot-03.md` §4.6.2); `N3` fechada em 2026-12-17: `modelo/perfil.rs::PerfilDeRede::medido` congela o perfil (taxa 486, rajada 493, tetos 10/10, timeouts 10 s/120 s), `porta/{transporte,relogio,metricas}` e `aplicacao/{aceitar_conexao,manter_sessao,drenar_saida}`, `Erro::Recusa` + `MotivoDeRecusa`, métricas `wyd_net_rejections_by_reason_total{reason=...}` e listener CPSock do `wyd-server` (`RedeCpsock`, `listener.rs`) aplicando admissão, taxa e prazos (HTTP `/health` fora do teto para o job `bots_carga` de 64 conexões); provas: `tests/rede.rs` (7), `tests/adaptador_tokio.rs` (14 em sockets reais) e `cpsock/testes_rede.rs` (10; inclui a sonda UDP de produção da §22, o recuo de aceite e a liberação de vaga/cota na revisão da N3) para `TooManyPerIp`, `TooManyTotal`, `TimeoutHandshake`, `TimeoutIdle`, `RateLimited` e caminho feliz; a `N4` fechou em 2026-12-17 (`adaptador/mod.rs` + `adaptador/tokio/{mod,servidor,cliente,relogio,sonda,conexao}.rs`, `transport`/`probe` reexportando, listener CPSock consumindo `ListenerTokio`/`ConexaoDeRede` sem duplicar perfil); a `N5` fechou em 2026-12-17 com `tests/qualidade/guardas.rs` (5 testes) e `tests/qualidade/guardas/regras.rs` guardando importação/camadas, `tokio` de produção só em `adaptador/tokio` e teto de 300 em `src/` reprovado pelo caminho do módulo (300 aceito; 301/302 reprovados; varredura real de 35 `.rs` sem violação); `cargo test -p wyd-net` com 68 verdes na `N5` (78 no estado atual após a revisão da escrita), `wyd-server` 405 verdes sem `pg` (336 lib, 21 contrato, 6 `controle_tls`, 12 e2e, 30 integração) e `wyd-bots --test cpsock` 12 verdes, cobertura `llvm-cov` remedida em 2026-12-19 em 91,12% linhas/91,54% regiões/91,77% funções (contra 89,03% linhas/89,77% regiões em 2026-12-17) e verificação em loopback na §4.6.4 (`qa` 200/200, `carga` 32/32 P95 31 ms, `convivencia` 8/8 e 64/64, `login` 208 ms, 11ª conexão recusada com `TooManyTotal` em 0,001 s, handshake 10,003 s com `TimeoutHandshake`, sessão ociosa 120,012 s com `TimeoutIdle`, escada HTTP 1/10/25/50/100/200 sem erros); `N5` fechada em 2026-12-17 (68 testes na `N5` e 78 no estado atual após as revisões em 2026-12-18), plano `N0`–`N5` concluído e sem próximo item executável desbloqueado |
| `wyd-portal` | `P0`–`P7` concluídos em 2026-12-12/14 (`V`, 2026-12-18; revisão HTTP 2026-12-18): 129 arquivos em `src/`, 22 em `tests/` (13 de E2E), 19 páginas Next.js, 23 rotas de API, 163 arquivos versionados; 8 páginas publicadas em `wyd-docs/docs/sistemas/wyd-portal` e 10 em `planejamento-0.1.0/wyd-portal/docs`; em 2026-12-18 os clientes HTTP de saída (`gateway/{leitura,portal,sessoes}.ts`, `admin/cliente.ts` e `externalMetrics`) passaram a usar `src/adaptadores/saida/http/cliente.ts` com prazos de conexão 500 ms, recebimento 500 ms e total 2 s, corpo 1 MiB e cabeçalho 16 KiB configuráveis (`ConfiguracaoHttp`/`WYD_HTTP_*`), leitura em streaming e `ErroHttp` tipificado mapeado para `DomainError` 503 com `causa` (ou fallback “não medido” em leitura/métricas), com 13 testes em `tests/unidade/gateway-http.test.ts` e 7 em `gateway-sessoes.test.ts` com servidores locais (25 testes unitários em 3 arquivos, `typecheck`/`lint:ci`/`format:check` verdes); a revisão de olhos frescos incluiu o handshake TLS no prazo de conexão, iniciou o prazo de recebimento após o envio do corpo sem reiniciá-lo depois da resposta, descartou valores fracionários abaixo de 1, removeu o tipo sem uso `escrita`, fechou o socket em sucesso (inclusive com `keep-alive`) e em prazo, normalizou `error.code` de sessões ausente, não-string ou vazio para `gateway_indisponivel` com teste, codificou o id da armaria e cobriu o envio lento do corpo; `A20` (TOTP) tem implementação no portal e segue `EXT` até o titular; `M21` tem 19 páginas/23 rotas e divergências em `rotas-e-permissoes.md` §7, também `EXT` até o titular; `G-18` (cash shop) bloqueado por provedor externo/credenciais (`RF-POR-002`) e pelas tabelas `portal.shop_catalog`/`shop_order`/`premium_balance` ausentes; `P-POR-08` aguarda captura A1; `LAC-POR-09` (agendador de fechamento de leilão) é operação do `wyd-ops` |
| `wyd-admin` | `P0`–`P6` concluídos em 2026-12-12 (`V`, 2026-12-17; revisões de 2026-12-18 e 2026-12-19): 127 arquivos `.rs` em `src/` (13.756 linhas; maior 284), 30 arquivos `.rs` em `tests/` (6.988 linhas), 0 chamadas `sqlx::query*` em `src/`, `wyd-db` como dependência de caminho no `Cargo.toml`, nenhum módulo acima de 300 linhas; `ADR-ADM-0003` e migration `0033` documentadas; em 2026-12-18 o transporte HTTP passou a limitar cabeçalho a 16 KiB e corpo a 2 MiB (`413 ADM_PAYLOAD_TOO_LARGE`), aplicar prazo total de 5 s (`408 ADM_REQUEST_TIMEOUT` na leitura e `504 ADM_UPSTREAM_TIMEOUT` na ação) e limitar `Banco::pronto`/`Banco::consultar_acao` a 2 s; em 2026-12-19 a escrita da resposta passou a usar o restante do mesmo prazo total, sem novo prazo de 5 s, e a revisão de bordas passou a recusar `Content-Length` inválido/conflitante/overflow e cabeçalho ou corpo truncados com `400`/`413`, com 14 testes unitários em `servidor/testes.rs`; a revisão de fechamento adicionou teto de 32 conexões simultâneas (a excedente aguarda vaga na fila do sistema, sem nova tarefa), centralizou `PRAZO_CONTROLE_TOTAL` em 3,5 s (2 s de transação + 1,5 s de ack) e testou a correspondência dos prazos/limites documentados (5 s, 2 s, 1,5 s, 3,5 s, 30 s, 10 conexões de pool, 600 s, 1800 s, 16 KiB, 2 MiB e 32 conexões) em `servidor/testes/conexoes.rs` (2 testes; 16 no total), com `lacunas.md` §§Revisão de 2026-12-18, Revisão de 2026-12-19, Revisão de 2026-12-19 — bordas de leitura HTTP e Revisão de 2026-12-19 — teto de conexões, prazos e simplificação; em 2026-12-19 a guarda `tests/qualidade/guardas.rs::prazos_sql_do_wyd_db_batem_com_o_documentado` (4º teste de guarda) confere os 18 literais `SET LOCAL statement_timeout = '2s'`/`lock_timeout = '1500ms'` de `wyd-db` contra `PRAZO_TRANSACAO`/`PRAZO_CONTROLE` e `wyd_db::porta::conteudo::PRAZO`, e o alvo `sistema` com `--features pg` passou 97/97 em PostgreSQL 17 descartável (40 migrations + os sete seeds), sem tocar o banco de dev; o crate fecha com 178 testes em `--all-targets` (151 lib, 23 contrato, 4 guarda; 60 em `http`, 16 de transporte); 0 lacunas bloqueadas no registro; dependências externas (fora do crate): custódia real/carga de 10 mil anúncios (`LAC-POR-09`/`LAC-POR-10` no portal) e `G-18` (provedor externo) |
| `wyd-ops/` | só Dockerfiles e `scripts/`; não há CLI da ferramenta nem perfil de Compose de verificação documental |
| Hooks de sessão | configuração local do cliente Freebuff |
| MCP `freebuff-memory` | grafo ativo em 2026-12-15 com `projeto:WYD`, `revisao:2026-12-15` e sistemas; o servidor conectado é `freebuff-memory` |

## Pendências abertas

> **Atualização 2026-12-29:** equipe oficial de testes redesenhada em `seeds/personagens.sql`
> (5 contas `WYD_ADMIN_ACCOUNTS`, vaga 0 Mortal 400 e vaga 1 Arch 400 completos, vagas 2/3
> vazias, `teste01` sem personagens; `staff.sql` com `role = 'moderator'`). Comandos de GM de teste
> por sussurro `/gm <comando>` implementados com flag `WYD_SERVER_GM_COMMANDS=1`, papel
> `moderator`/`admin`, auditoria e persistência (`dominio/gm.rs`, `cpsock/gm.rs`,
> `core_repository/commit/gm.rs`); `seeds-aceite.sh` verde. Trade/party/guilda/EXP em equipe/
> quest em equipe/recompensas de level-up/Mortal→Arch/montaria seguem pendentes (`lacunas.md` §48).

A fila encerrou a `S3` do `wyd-sim` (70 testes verdes; `S0`–`S5` concluídas com `LSIM-08`/`LSIM-09` fechadas), o passo 6 do `wyd-server` quanto ao movimento (`movement/deslocamento` consumido em 2026-12-17; 422 testes listados sem `pg` e 442 com `--features pg` (20 de sistema; 20 executados em PostgreSQL 17 descartável em 2026-12-23), incluindo a prontidão de banco e tick do `/ready`, os timeouts/limites dos listeners HTTP e a revisão de ECAP/peer A1/controle local em 2026-12-18 (`lacunas.md` §§25, 27–28); a revisão da N3 deixou 10 testes no módulo `cpsock/testes_rede.rs`), a sonda UDP do listener CPSock de produção (2026-12-17; `status::servir_sonda_udp`, `8281/udp`/`8282/udp` no Compose e teste em `cpsock/testes_rede.rs`, `lacunas.md` §22) e o `/serv00.htm` na porta 80 e alias `127.0.0.2:8281` do canal 2 no Compose de dev (2026-12-17; `WYD_SERVER_STATUS_PORT`, contrato em `monitoramento.rs`, `lacunas.md` §23), e a `Q-CORE-5` (`LCORE-22`) foi decidida e implementada em 2026-12-17 (opção A: `OpenSessionWithHandoff`, consumo e abertura na mesma transação, compensação removida), a janela de medição `LNET-01` em loopback no Compose (escada 1–200 conexões × 60 s × 2; handshake 10,085 s, ocioso 120,769 s, taxa 486–493 req/s por conexão, saturação (1, 10) conexões em origem única, 0 recusas; evidência em `wyd-ops/docs/planos/medicoes-lnet-01-lbot-03.md` §4.6.2) a `N3` do `wyd-net` (portas/aplicação e perfil medido aplicado ao listener CPSock; 50 testes verdes; cobertura das unidades novas; verificação em loopback na §4.6.3) a `N4` do `wyd-net` (adaptador Tokio consumido pelo listener CPSock; 63 testes na `N4` e 78 no estado atual após a revisão da `N4` em 2026-12-18; cobertura `llvm-cov` remedida em 2026-12-18 em 91,12% linhas/91,54% regiões; verificação em loopback na §4.6.4) e a `N5` do `wyd-net` (guarda de importação/300 linhas e documentação; 68 testes na `N5` e 78 no estado atual; `tests/qualidade/guardas.rs` + `tests/qualidade/guardas/regras.rs`; cobertura remedida em 2026-12-18 em 91,12% linhas/91,54% regiões). O plano de camadas do `wyd-net` (`N0`–`N5`) está concluído; a `P3`, a `P4` e a `P5` do `wyd-protocol` foram executadas em 2026-12-17 e o estado atual soma 42 `.rs` em `src/`, 6.748 linhas, 10 `.rs` de teste, 3 alvos e 116 testes verdes (73 lib, 34 contrato, 6 integração, 3 propriedade); guardas de IO/dependências com dispensa restrita a `src/bin/gerar/` e de 300 linhas; plano `P0`–`P5` concluído) e o gerador versionado `LPRT-16` foi entregue em 2026-12-17 (`src/bin/gerar/`, `entrada/7662/`, `--verificar` e diff); a paridade A1/golden segue condicionada apenas à captura A1. A decisão sobre `economy/repasse` foi fechada em 2026-12-17 pela opção A: fica fora do `wyd-server` (economia não é regra do server no plano de camadas §9 e não há fluxo de imposto/loja definido), com o passo 6 fechado pelo movimento (`wyd-server/lacunas.md` §19). O suporte a dois clientes simultâneos no ECAP/CLI (`B5`/`E13`) foi implementado em 2026-12-17 (`lacunas.md` §20); a prova operacional com dois clientes reais segue pendente do operador. Todos os remanescentes estão abaixo com o bloqueio exato.

| Item | Sistema | Estado e bloqueio exato | Dono / fonte |
|---|---|---|---|
| Captura A1 | `wyd-protocol` | `P5` concluída em 2026-12-17 (roundtrip dos 28 layouts, `tests/propriedade.rs` = 3, `tests/qualidade/guardas.rs` = 8, 116 testes verdes e `login_do_binario` verde; plano `P0`–`P5` concluído, sem fase `P6` definida; rename `error.rs` → `erro.rs` fechado em 2026-12-18) e gerador versionado `LPRT-16` entregue em 2026-12-17 (`src/bin/gerar/`, `entrada/7662/`, `--verificar` e diff em `tests/contrato/gerado.rs` = 5), sem pendência de regeneração; permanece condicionada a insumo externo apenas a captura A1 do `WYD.exe` 7662 com operador nomeado, data/hora UTC, SHA-256 do binário, `capture.wydcap`/`capture.sha256`, ficha e segunda leitura de Lucas Cantarelli (QA), evidência operacional pendente para a prova em golden (0 de 5 famílias aceitas), sem bloquear o caso `H`, sem dados inventados | `wyd-client` (operador) + `wyd-protocol` (segunda leitura) + QA (`lacunas.md` §1/§5/§7; plano §5) |
| `C5` | `wyd-core` | bloqueada pela captura A1 (`LPRT-03` fechada como escopo/registro) e pela colisão/curadoria de mapas do `wyd-db` (`LCORE-15`); a cena do canal passou a 4096×4096 e o passo autoritativo foi medido no cliente 7662 em 2026-12-21 (`lacunas.md` §39), e o recorte mínimo de `map_definition`/`teleport_route` entrou em 2026-12-22 (1 mapa `Armia`, 2 rotas `0→0`); a decisão do dono de 2026-12-27 devolve `G-01`–`G-17` ao loop da `0.1.0`, com frentes executáveis em `wyd-server/lacunas.md` §45; restam colisão, captura e payloads `H` | `wyd-core` + `wyd-db` + captura (`lacunas.md`; plano §5; `wyd-server/lacunas.md` §45) |
| `FATIA-002` (mTLS `admin → server`) | `wyd-ops` + `wyd-server` + `wyd-admin` | executada em 2026-12-18 pela opção B aprovada pelo dono (sem alterar CI): controle em TLS 1.3 próprio com certificado de cliente obrigatório, admin com `https://` + CA/identidade de cliente, script `wyd-ops/scripts/ca/gerar.sh`, Compose/`.env.example` e inventário `ADR-OPS-0011` atualizados; alvo `controle_tls` com CA efêmera (`rcgen`) prova positivo + 3 negativos, sondas HTTP separadas e 401/403 sobre TLS; `kick_broadcast.rs` reescrito para o `ClienteControle` real sobre HTTPS/mTLS com CA efêmera (`crates/wyd-admin/tests/comum/tls.rs`) e provado em PostgreSQL 17.12 descartável: filtro `kick_broadcast` 12/12 e alvo `sistema` 97/97 (`--features pg`, `--test-threads=1`); issue #443 reaberta para corrigir o estado. Remanescente: job de CI com CA efêmera (opção A, adiado por restrição de CI) | arquitetura + dono do produto / `wyd-ops` (`docs/planos/fatia-002-mtls-admin-server.md`; `ADR-OPS-0022`) |
| `G-01`–`G-15` | `wyd-core` e sistemas de jogo | specs aceitas em 2026-12-07; a decisão do dono de 2026-12-27 devolve `G-01`–`G-17` ao loop da `0.1.0` (frentes em `wyd-server/lacunas.md` §45): `G-05` (chat) já está no servidor desde 2026-12-17 (`H` de raio/termos/prefixo/limite até `F-chat`/C e party em produção); `G-08` (loja de NPC) é a primeira frente; `G-03` (PK/morte) acompanha o combate; `G-10` depende do catálogo de mapas/colisão e captura; os demais payloads/offsets ficam `H` até a captura A1, e o mapa de famílias `0.3.0`–`0.6.0` segue como referência de captura/golden, não como bloqueio de implementação | dono de escopo (`catalogo-funcional.md` §4.1; `escopo-da-0-1-0-nos-oito-planos.md` §3.1; `wyd-server/lacunas.md` §17/§45) |
| `G-16`, `G-17`, `G-20` | `wyd-sim` + `wyd-core` | specs aceitas em 2026-12-07, mas não são fases do plano de camadas (`escopo-da-0-1-0-nos-oito-planos.md` §4); `G-20` depende da captura da saída do `rand()` do cliente 7662 para as seeds escolhidas e da ordem de chamadas; `G-16`/`G-17` dependem de `G-20` e de conteúdo/payloads `H` até captura | `wyd-sim` + `wyd-client`/QA (`g-20-rng-de-paridade.md` §5; `lacunas.md` dos dois crates) |
| `G-18` | `wyd-portal` | ranking existe (`/rankings`); `portal.shop_catalog`, `portal.shop_order` e `portal.premium_balance` não existem nas 43 migrations e não há rota de loja nas 23 rotas de API; a compra premium depende de provedor externo escolhido e credenciais (`RF-POR-002`) | produto + `wyd-portal` + provedor externo (`lacunas.md` `LAC-POR-10`; `g-18-ranking-e-cash-shop.md`) |
| `G-19` | `wyd-launcher` | spec aceita; texto/versão do termo ainda não publicado no portal (`public/` só tem `.gitkeep`; 23 rotas de API sem `/termos/atual.json`) e atalho depende do shell Windows | produto/portal + Windows (`lacunas.md`; `g-19-aceite-de-termos-e-atalho.md`) |
| `Q-LC-1`, `Q-LC-2`, `Q-LC-4` / `RF-LCH-005` | `wyd-launcher` | `lista-de-canais.md` segue proposta de byte (`E1`–`E9` não aceitos); `Q-LC-1`/`Q-LC-2` esperam captura datada do cliente 7662; `Q-LC-4` foi atualizada em 2026-12-29: o sync consulta `/api/canais` na abertura/Jogar/Atualizar/`--sincronizar-canais` e grava só `serverlist.bin` e `sn.bin`, sem `serverlist.cache.json` nem TTL; o fluxo §5 existe em `crates/wyd-launcher/src/aplicacao/sincronizar_canais.rs`; ocultar canal fora do ar depende de `E5` | `wyd-client` (captura) + `wyd-launcher` (`lista-de-canais.md` §5/§6; `lacunas.md`; plano de testes §Canais) |
| `U5`, `LLCH-04` | `wyd-launcher` / UI | `U5` (smoke Windows/WebView) bloqueado por Windows/MSVC/WebView2; `LLCH-04` (instalador NSIS + updater Ed25519) sem código, bloqueado por Windows/NSIS e pelo fluxo de release do `wyd-ops` | `wyd-launcher` + `wyd-ops` (`lacunas.md`; planos do launcher/UI) |
| `LBOT-05`, `LBOT-03` | `wyd-bots` | `LBOT-05`: combate, skill, item, trade, quest, morte e canal não têm contrato CPSock no `wyd-server`; `LBOT-03` (escada de jogo) pendente da captura A1/EPROD (`LPRT-03` fechada como escopo/registro); o piso de 80% no CI segue pendente porque alteração de CI está fora da restrição desta passada | `wyd-server` + QA; `wyd-bots` + `wyd-ops` (`lacunas.md` §2; plano §8) |
| `LBOT-06`–`LBOT-09` | `wyd-bots` / `wyd-server` / `wyd-net` / `wyd-protocol` | plano de população de bots e IA aceito pelo operador em 2027-01-01 (`planejamento-0.1.0/wyd-bots/docs/planos/populacao-de-bots-e-ia.md` §2): população híbrida com 29 contas (`admin1` no cliente real, `admin2`..`admin30` em bots CPSock), override de dev/teste para 10 conexões/IP e 10/shard (`LBOT-06`), contratos de fio de party/trade/guilda/loja pessoal/crafting/guerras no `wyd-server` (`LBOT-07`), cliente CPSock de sessão completa com PIN/eventos/ações (`LBOT-08`), FSM + LLM opcional `qwen3:0.6b` via Ollama em compose dev/teste (`LBOT-09`); execução pendente nas fases `B7`–`B12` do `wyd-bots` e `S-BOT-0`/`S-BOT-1` do `wyd-server`/`wyd-net`/`wyd-protocol`; nenhum código escrito nesta rodada e CI intacto | `wyd-bots` + `wyd-server` + `wyd-net` + `wyd-protocol` (`wyd-bots/lacunas.md` §2; `populacao-de-bots-e-ia.md` §8) |
| Spawn pela última cidade | `wyd-server` + `wyd-db` | aprovado pelo dono (`D1=A, D2=A, D3=A, D4=A, D5=T1`) e implementado em 2026-12-23: `last_city` na migration `0040_character_last_city.sql` (`SCHEMA_VERSION=40`, `CHECK` 0–4/NULL), cidades fixas em `dominio/cidade.rs` (sem jitter), `Restart` (`0x0289`) com payload de 12 B, handler e `Action Effect=1`, `last_city` atualizada em passo/teleporte aceito e persistida no release; o `Restart` automático de 180 s foi implementado em 2026-12-28 como requisito do dono com relógio injetável (`H` de captura), restando `ChangeCity` só como log | produto + `wyd-db` + arquitetura (`wyd-server/lacunas.md` §43; `wyd-db/lacunas.md` §11; `decisoes-spawn-ultima-cidade.md` §9; `ameacas.md` `B6`) |
| `F-chat`/C, catálogo de mapas, party | `wyd-server` | o recorte mínimo do catálogo de mapas/rotas entrou em conteúdo em 2026-12-22 (1 mapa `Armia`, 2 rotas `0→0`; `wyd-db/lacunas.md` §10.6), a cena do canal passou a 4096×4096 e o passo autoritativo foi medido no cliente 7662 em 2026-12-21 (`lacunas.md` §39); o catálogo completo e a colisão por tile seguem fora; o passo 6 consome o deslocamento puro do `wyd-sim` desde 2026-12-17 (`LSIM-09`, `lacunas.md` §19); party em produção depende do subsistema de party do `wyd-core`; captura A1 bloqueada por operador/ambiente; raios, termos do filtro, prefixo/formato e limite do chat seguem `H` até `F-chat`/C; não há fase `R0`–`R7` pendente | `wyd-server` + `wyd-db`/`wyd-core`/`wyd-client` (`lacunas.md` §17/§18/§19/§23; plano §5) |
| `A11`, `A20`, `M21`, `P-POR-08` | `wyd-db` / `wyd-portal` | `A11` aguarda captura do charset do `GameLogin`; `A20` tem implementação TOTP no portal (`totp.ts`, `staff.ts`, `/admin/seguranca`, migration `0025`, testes) e segue `EXT` até reclassificação do titular; `M21` tem 19 páginas/23 rotas com divergências em `rotas-e-permissoes.md` §7 e segue `EXT` até o titular; `P-POR-08` aguarda captura A1 de dano/alcance | `wyd-db` + `wyd-portal` + `wyd-client`/QA (`lacunas.md`; `rotas-e-permissoes.md` §7) |
| `B5` / retenção | `wyd-db` / `wyd-ops` | `B0` aceito em 2026-12-12; `B1` medido em 2026-12-11; `B2` entregou `ix_market_escrow_listing_retido` em `0034_custodia_listing_ref.sql`; `B3` renumerou a série e tirou os seeds; `B4` entregou os sete seeds e o `plano-seeds-dev` foi aceito em 2026-12-13; `B5` não tem pendência executável no `wyd-db` (GRANTs na série, docs verdes); a rotina operacional de expurgo é do `wyd-ops` e `E1`–`E3` têm padrões que não bloqueiam | `wyd-db` + `wyd-ops` (`proposta-auditoria-do-banco.md` §13/§14; `proposta-retencao-pendente.md`) |
| `LAC-POR-09` | `wyd-portal` / `wyd-ops` | decisão fechada; agendador e alerta do fechamento de leilão são operação do `wyd-ops` e não existem no repositório | `wyd-ops` (`wyd-portal/lacunas.md`; `armaria-e-mercado.md`) |
| Revisão completa — cliente TCP de controle | `wyd-client/tools` | feito em 2026-12-18: `responder` passou a usar o cliente de `src/controle.rs` com `ConfiguracaoControle` (conexão 500 ms, escrita 500 ms, leitura 15 s e total 16 s configuráveis), teto de resposta de 64 KiB, leitura em blocos e `ErroControle` tipificado (`Endereco`, `Conexao`, `PrazoConexao`, `Escrita`, `PrazoEscrita`, `Leitura`, `PrazoLeitura`, `PrazoTotal`, `RespostaGrande`, `RespostaInvalida`); 11 testes no módulo e 1 em `main.rs` (56 testes no CLI); sem próximo candidato registrado da revisão completa | `wyd-client` (revisão completa; `wyd-portal/lacunas.md` §Revisão de 2026-12-18) |
| Planos de camadas | `wyd-admin`, `wyd-portal`, `wyd-net`, `wyd-protocol` | `P0`–`P6` do `wyd-admin`, `P0`–`P7` do `wyd-portal`, `N0`–`N5` do `wyd-net` e `P0`–`P5` do `wyd-protocol` concluídos; o último pendente de nome do protocolo (`error.rs` → `erro.rs`) foi fechado em 2026-12-18 com a guarda `modulo_de_erro_usa_nome_em_portugues` (116 testes verdes) e nenhum item de camadas segue pendente nesses projetos (não há fase `P6` do protocolo no planejamento atual); `0` lacunas bloqueadas nos registros (`G-18` é a pendência externa do portal; `LNET-02`/`LNET-03` têm implementação verificada em 2026-12-17 no servidor); os demais planos (`wyd-core` C0–C4/C6, `wyd-sim` S0–S5, `wyd-server` R0–R7, `wyd-launcher` L0–L6 + U1–U4/U6, `wyd-db` W0–W5 + B0–B4, `wyd-bots` B0–B6) também estão concluídos; nenhum item de camadas pendente em projeto algum | donos dos planos (`lacunas.md`; planos de camadas) |

A evidência operacional pendente da captura A1 não é lacuna aberta: `LPRT-03`, `LPRT-06` e `LCLI-03` fecharam em 2026-12-16 como decisão de escopo/registro, com a seleção e a entrada em cena pelo fio CPSock implementadas e provadas no e2e com PostgreSQL real; as capturas reais foram executadas em 2026-12-20/21 (34 sessões com bruto, 6 completas, 0 aceitas; `registro-do-cliente.md` §7.3) e o catálogo segue com 0 de 5 famílias golden (falta segunda leitura independente e anonimização). A decisão de 2026-12-14 sobre `G-03` (opção B, `0.4.0`) ficou superada em 2026-12-27: o dono moveu `G-01`–`G-17` para o loop da `0.1.0`, em frentes ordenadas (`wyd-server/lacunas.md` §45). O piso de cobertura do CI (90% do sim, 80% dos bots, ramo etc.) não foi alterado nesta fila por restrição explícita; o arquivo `planejamento-0.1.0/wyd-ops/proximos-passos.md` foi atualizado em 2026-12-17 com a `N4`, a `N5`, a `P3`, a `P4` e a `P5` do `wyd-protocol` fechadas; o plano `P0`–`P5` do protocolo está concluído (não há fase `P6` definida no planejamento atual), e os demais itens seguem bloqueados conforme a tabela; o gerador versionado `LPRT-16` foi entregue em 2026-12-17; a captura A1 completa foi obtida em 2026-12-21 (`a1-7662-2026-12-21-01`), e a aceitação do golden segue condicionada à segunda leitura independente e à anonimização.

As decisões de aceite e o estado dos oito planos estão em [`checklist-aceite-donos.md`](checklist-aceite-donos.md). O estado detalhado de cada sistema está em `<sistema>/lacunas.md` §1.

## Revisão de 2026-12-23

- **E2E com PIN (`V`):** `cargo test -p wyd-server --features pg --test e2e login_com_dsn` passou com a conta semeada que tem PIN (`teste01`) sem zerar `pin_hash` no banco descartável: `1 passed, 0 failed`, logs `event=pin result=ok account=teste01 mode=conferido change=0` nos dois canais; banco depois com `pin_hash_configurado=true`, `sessões_restantes=0`, `auditoria_pin=33`. Evidência em `C:\Users\Canta\AppData\Local\WYD\automacoes\evidencias\e2e-login-pin-20261223-200208`.
- **Interrupção e recuperação (`V`):** Restart interrompido com `SIGINT` (`wrapper_rc=130`) e visibilidade com `SIGTERM` (`wrapper_rc=143`) no meio de execuções reais; a recuperação automática encerrou processos/capturas, restaurou os hashes originais de A e B, removeu estados e relay/pidfile e o container PostgreSQL temporário. Evidência em `C:\Users\Canta\AppData\Local\WYD\automacoes\evidencias\recuperacao-interrupcao-20261223-204124`. Dois defeitos de automação foram corrigidos (caminho Windows testado no WSL em `executar.sh`; quoting/redirecionamento do PowerShell na parada do relay) e a parada do relay foi provada isoladamente (`relay_parado=True`, pidfile e estado removidos, relay morto, hashes preservados).
- **Análise entregue:** [`testes-analise.md`](../testes-analise.md) na raiz (inclui a seção de automação do cliente, §5; o antigo `automacao-analise.md` saiu do repositório em 2026-12-27); `README.md` e `wyd-server/docs/planos/plano-de-testes.md` atualizados; `wyd-server/lacunas.md` §44 registra a rodada; `estrategia-de-testes.md` atualizada com os alvos reais de `wyd-launcher-ui` e os e2e `login_com_dsn`/`pin_sem_log`.
- **Contagem medida (`V`, 2026-12-23):** `cargo test -- --list` (default) listou **1.513** testes com `RC=0`; `wyd-protocol` aparece com **117** (74 lib + 34 contrato + 6 integração + 3 propriedade) contra 116 citados no texto anterior desta página; `wyd-launcher-ui` tem 66 testes Windows-only. A divergência de contagem do protocolo é de documentação. Em 2026-12-26, após o split de `wyd-captura` e os 4 testes novos de `wyd-launcher` (`tests/unidade/api_publica.rs`), a lista default passou a **1.527** testes (protocolo segue com 117; launcher 175).
- **Lacuna de infraestrutura neste branch (`V` worktree; `H` impacto em CI):** o HEAD `e27a27a5` não contém `wyd-ops/pyproject.toml`, `wyd-ops/tests/node/`, `wyd-ops/scripts/ci/{shellcheck,db-prepare,apply-series}.sh`, `wyd-ops/deny.toml` nem `wyd-ops/scripts/dr/drill-backup-restore.sh` (removidos no commit local `6f0c0e4b`), mas `ci.yml`, `docs-check` e o `Makefile` ainda os chamam. Os jobs `scripts`, `gate-docs`, `audit e deny`, `dr`, `pg` e `portal` não são reproduzíveis neste HEAD. Não alterei CI/`wyd-ops` (restrição da revisão); decisão do dono registrar em `testes-analise.md` §7 e §9 (T-5). **Atualizado em 2027-01-01:** o dono decidiu remover o gate de domínios do `wyd-ops`; o action `docs-check` agora roda só o build estrito do Zensical em `wyd-docs/` e o step `Prova do domínio testes` saiu do `ci.yml`. A pendência do gate está encerrada por remoção; o bloqueio `T-5` continua só para os demais arquivos de `wyd-ops` ausentes neste branch.
- **Outras lacunas de teste abertas:** `wyd-protocol` e `wyd-launcher-ui` sem entrada de cobertura no CI (`Q7`/`Q8` = A mas execução pendente); `D1`/`D2` de piso do sim/bots, `D5` de ramo e `D6` de `tests/` no denominador sem correção; portal sem job de cobertura no CI (os testes `tests/integracao`/`tests/acessibilidade` existem e passam); `Makefile` alinhado em 2026-12-27 ao CI (`cargo test`/`cargo llvm-cov`, sem `nextest`) e `py-cov` tem alvo e roda; a falha `REC-01ERRO` da suíte de login de 2026-12-21 recebeu retry em `Open-WydJogo`, mas não foi reexecutada no cliente real. Nenhum destes itens bloquearam as provas desta rodada; os detalhes e recomendações estão em `testes-analise.md`.

## Revisão de 2026-12-24

- **Decisões do dono (2026-12-23):** fixture central **A domínio + B padrão**, E2E **Playwright no portal + Rust nos demais**, propriedade **A primeiro depois B** registradas em `wyd-ops/docs/planos/estrategia-de-testes.md` §11; divergência `wyd-ops` × workflows **só registrada como bloqueio** (T-5); `REC-01ERRO` investigado; `Action.speed` analisado contra as referências; migração Python da automação **planejada e aprovada** (PY-1..PY-12, 2026-12-24).
- **`REC-01ERRO` (`V` artefatos; correção estática):** sessão `recusa-conta-001025` abriu ECAP (`ready`/`adapted`), mas o clique único no launcher não abriu `WYD` em 25 s; `Open-WydJogo` passou a refazer foco/clique a cada ~7 s dentro do mesmo teto, mantendo a mensagem de erro. Retry não reexecutado no cliente real porque o canal 1 não estava ativo. Detalhe em [`automacao-analise.md`](../automacao-analise.md) §9.
- **`Action.speed` (`V` referência/unidade; `H` impacto):** a referência OpenWYD `7404db3` (`Basedef.cpp:1250-1262,3197-3206`, `_MSG_Action.cpp:147-155`, `GetFunc.cpp:1365-1381`) clampa 1..6/`AttackRun & 0xF` e reserva `Speed=6` para correção/summon; o código anterior usava `action.speed` cru. A opção B foi aprovada (PY-12) e implementada em 2026-12-24: novo `dominio/velocidade.rs`, `SessoesDoCanal::attack_run_da_sessao`, log de divergência, passo e resposta com speed efetivo; `cargo test -p wyd-server --lib` = 356/356. Restam e2e/sistema `--features pg` e a medição real §41.4. Registro em `wyd-server/lacunas.md` §41.5.
- **Plano Python da automação aprovado e F1 executada (2026-12-24):** [`wyd-client/docs/planos/migracao-automacao-python.md`](wyd-client/docs/planos/migracao-automacao-python.md) (decisões PY-1..PY-12 aceitas). Criados `wyd-client/automacoes/{pyproject.toml,uv.lock,.python-version,README.md,src/wyd_automacao/,tests/}`, alvos `py-*` no `Makefile`, linha na estrutura §2.4; `ruff`, `mypy`, `pytest` (15 verdes) e `coverage` (95%) verdes. O legado `client/` continua oficial até F6; nenhum adaptador Windows foi testado.
- **VS Code:** removida a task de PostgreSQL que chamava `wyd-ops/scripts/ci/db-schema-local.sh` (ausente neste branch); `settings.json` deixou de afirmar `make py-cov` existente; detalhes de tasks corrigidos. Sem alteração de CI.

## Revisão de 2026-12-27 — retomada das implementações

**Decisões do dono (questions de 2026-12-27):** escopo do loop jogável completo na `0.1.0`; primeira frente
= cidade viva (NPCs + lojas); onde não houver captura 7662, portar do OpenWYD e marcar `H`; "todas as raças" =
4 classes + 12 linhagens + transformações (Arch/Celestial/Subcelestial/God2); `content` como fonte única de
NPCs/lojas, conferida contra o OpenWYD/7662; aceite da primeira etapa = cliente 7662 completa o Campo de
Treinamento; working tree sem commit (a revisão anterior segue sem commit).

**Mapa das frentes (ordem de dependência):**

| Ordem | Frente | Entrega mínima | Depende de | Critério de saída |
|---:|---|---|---|---|
| 1 | **Cidade viva: NPCs + lojas** | spawn de NPC de `content.npc_definition`/`npc_template` (mapa, posição, `enabled`, `merchant`), `CreateMob` de NPC, `REQShopList`/`ShopList`, `Buy`/`Sell` com `content.npc_shop_item` + preço-base/override, diálogo; regra de `merchant` (1 compra/vende, 19 tipo 3 só exibição, 2 baú; treinadores 36/40/41 e chefe 100 são diálogo/quest da frente 5) | templates 816 B (recuperados), `map_definition` (Armia), `content` carregado | NPCs de loja lidos do `content` e conferidos contra o OpenWYD; testes de spawn/loja no servidor; compra/venda em teste com saldo e concorrência |
| 2 | **Combate e progressão** | `Attack`/`AttackOne`/`AttackTwo`, alcance/cooldown, dano/acerto/defesa/absorção/crítico, morte/respawn, `MobKilled`, EXP/level-up/ouro, drops; `G-03` (PK/morte) com o combate; gasto de pontos (`ApplyBonus`) | frente 1 (NPCs/mobs) e fórmulas do `wyd-sim`/`wyd-core` | personagem sobe de nível lutando contra mob do Campo de Treinamento; EXP/ouro/level persistidos; testes de fórmula e e2e |
| 3 | **Personagem completo** | inventário (`GetItem`/`UseItem`/`UpdateItem`/`DropItem`/`DeleteItem`), equipar/remover, atributos derivados do equipamento, velocidade de ataque, skills (aprender, maestria, barra/atalhos), `level_item` idempotente | frente 2 (progressão) e `wyd-core` (`C5`) | ficha do personagem bate com o `BaseMob` + equipamento + skills; `ApplyBonus` e skillmaster testados no fio |
| 4 | **Classes, linhagens e transformações** | as 4 classes (TransKnight, Foema, BeastMaster, Huntress), 12 linhagens, Arch/Celestial/Subcelestial/God2; validação das 4 classes em criação, kit e combate | frente 3 e conteúdo de skills/fama/`level_item` | matriz de classes/linhagens testada; cada classe cria, entra, luta e progride |
| 5 | **Quest Campo de Treinamento (aceite do marco)** | 4 treinadores (`merchant` 36/40/41) e chefe (`merchant` 100), 3 chaves, emblema orc, recompensas; `_MSG_Quest`/diálogo deles; persistência de `NewbieQuest` | frentes 1–4 | cliente 7662 completo do início ao fim no Campo de Treinamento (evidência real; testes automatizados provam cada peça) |

**Regras de execução:** portar semântica/layout do OpenWYD (`/tmp/w2pp_openwyd`, commit `7404db3`) e do
`Basedef.h` quando a captura 7662 não existir, marcando `H` no `lacunas.md` do dono e validando no cliente quando
houver sessão; `content` é a fonte de NPCs/lojas e o diff contra o OpenWYD/7662 entra por migração/seed; sem alterar
CI; sem commit/push; testes com dado factory, sem `sleep` e sem mock de regra.

**Gap bloqueante resolvido nesta rodada:** os blobs de 816 B dos NPCs estavam fora do repositório (só o
`sha256`/`source_size` em `content.npc_template`; "nenhum consumidor da 0.1.0 lê o binário"). Foram recuperados do
histórico (`4a53d027:internal/migrations/seed_npc_template.up.sql`, objeto `764c01a5`, 1.991 linhas) e gravados em
`crates/wyd-server/assets/npc/templates.bin` + `templates.tsv` (`template_name`, `file_name`, `offset`, `length`,
`sha256`): **1.983 blobs de 816 B** (1.618.128 B), um por linha de `content.npc_template`, SHA-256 conferido contra
a seed em 1.983/1.983; os 8 aliases de blob fora da tabela ficam de fora. O binário fica em asset do servidor
(como `crates/wyd-server/assets/basemob/`), com a identidade/metadados em `content.npc_template` — sem mudar o
schema nesta rodada; o servidor deve carregar o asset e validar o `sha256` contra o `content`.

**Gaps bloqueantes restantes (com caminho definido):**

| Gap | Efeito | Caminho decidido / dono |
|---|---|---|
| Texto de diálogo dos NPCs não está no `content` nem no repositório | diálogo da loja/quest precisa de string | extrair a fonte do OpenWYD/cliente 7662: diálogo de loja na frente 1, treinadores (`merchant` 36/40/41) e chefe (`merchant` 100) na frente 5; `G-08` §5 marca `H` até a captura |
| Preço de compra/venda sem captura 7662 | compra/venda `H` | portar a regra OpenWYD (`base_price`/override; venda `price/4`, `/2` se `>10000`, `2/3` se `>5000`; `EF_VOLATILE` não vendável) e marcar `H`; `wyd-db/lacunas.md` §9 |
| `game.item_price` com PK composta `(item_index, npc_id)` | diverge da fonte única global | migração `0041_item_price_global` já planejada em `wyd-db/lacunas.md` §9.1; não semear antes |
| Catálogo de mapas/colisão só tem 1 mapa (Armia) | NPCs/mobs de outros mapas e colisão por tile | `LCORE-15`/`wyd-db`: medir o catálogo no cliente 7662; a frente 1 só precisa de Armia (Campo de Treinamento) |
| Captura A1/golden (0 de 5 famílias) | prova de paridade do fio | operador + QA (segunda leitura/anonimização); não bloqueia implementar pelo OpenWYD com `H` |
| `npc_definition` tem 6.109 linhas (inclui os 2 NPCs custom do Arch, 6312–6313); 545 NPCs com loja e vários `merchant` sem handler | spawn filtra `enabled`/`map_id` (itens 1–2 entregues em 2026-12-27; `generator_index` preservado no modelo para gerador/respawn, não filtrado) e classifica `merchant` | frente 1: `merchant` 1/19 com `REQShopList`/`ShopList` e `Buy`/`Sell` entregues em 2026-12-27; `merchant` 2 (baú) entregue em 2026-12-27 pela abertura do baú da conta (`UpdateCargoCoin` + `SendItem`); os treinadores do Campo de Treinamento (`merchant` 36/40/41) e o chefe (`merchant` 100) têm diálogo/quest na frente 5; os demais (`64`, `96`, ...) ficam sem interação até a frente correspondente |

**Estado de verificação desta rodada:** asset gerado por script temporário (fora do repo) e conferido por SHA-256
em 1.983/1.983 linhas; documentação atualizada em `GAP_INVENTORY.md`, `escopo-da-0-1-0-nos-oito-planos.md`,
`catalogo-funcional.md` §4.1, `wyd-core/lacunas.md`, `reorganizacao-em-camadas.md`, `checklist-aceite-donos.md`,
`wyd-0.1.0.md`, `wyd-db/lacunas.md` §9, `g-08-loja-de-npc.md`, `wyd-server/lacunas.md` §45 e no dicionário de
`npc_template`; `git diff --check` e `make doc-build` verdes. Sem commit/push, sem alteração de CI, sem código de
produção nesta rodada.

**Entrega dos itens 1–2 da frente 1 (2026-12-27):** leitura de `content.npc_definition` habilitado do mapa 0 e dos
hashes de `content.npc_template` no servidor, validação SHA-256 contra `assets/npc/templates.{tsv,bin}` com erro
tipado/fail-closed no boot com DSN, e `CreateMob`/`RemoveMob` de NPC em Armia pela cena CPSock; testes de domínio,
aplicação, boot e loopback verdes (`wyd-server` lib 370 + contrato 21; `wyd-db` lib 122 + guarda 3). Sem
commit/push e sem alteração de CI; plano atualizado em `wyd-server/lacunas.md` §45.

**Entrega dos itens 3–4 da frente 1 (2026-12-27):** leitura de `content.npc_shop_item` pelo `wyd-db`/
`porta::npc`/`dominio::npc::loja`; handler `REQShopList` (`0x027B`) → fala mínima do NPC (asset
`assets/npc/loja_dialogo.tsv`) + `ShopList` (`0x017C`, `ShopType` 1/3, `Tax` 0) no CPSock, `MessagePanel`
para `merchant=0` e silêncio para alvo fora da faixa/vista e merchants de quest; testes de domínio,
aplicação e loopback verdes (`wyd-server` lib 378 + contrato 21; `wyd-db` lib 122 + guarda 3). `Buy`/`Sell`
e `merchant=2` seguem pendentes do item 3; `H` em quantidade (`EF_AMOUNT`), slot posicional e texto/fala do
diálogo até a captura 7662. Sem commit/push e sem alteração de CI; `wyd-server/lacunas.md` §45 e
`g-08-loja-de-npc.md` atualizados.

**Entrega de `Buy`/`Sell` da frente 1 (2026-12-27):** handlers CPSock de compra/venda a partir de
`content.npc_shop_item`, preço-base `content.item_catalog.base_price` ou override global provisório de
`game.item_price` (linha mais recente por `item_index` até a migração `0041`), respostas eco `Buy`/`Sell`,
`SendItem`, `UpdateEtc` (48 B) e `CloseShop`, e persistência atômica com CAS de moeda/item via
`Operacao::SaveCharacterTrade`/`salvar_comercio_personagem` no `wyd-core` e transação com rollback no
`wyd-db`. Testes de domínio, core e CPSock em loopback verdes (`wyd-server` lib 398 + contrato 21;
`wyd-core` sessão 17; `wyd-protocol` lib 75; `wyd-db` lib 122 + guarda 3); o teste PostgreSQL da UoW
`comercio_grava_moeda_e_slot_com_cas_e_desfaz_em_falha` passou 1/1 em PostgreSQL 17 descartável (40
migrations como `wyd_migrator`), sem divergência.
`merchant=2` (baú) segue pendente; `H` até a captura 7662 em layout/ordem de `UpdateEtc`, preço/override de
venda, slot posicional, `EF_VOLATILE` por slug, `UpdateEquip` para equipar peça `< 8`, `cargo` e exceção
Huntress. Sem commit/push e sem alteração de CI; `wyd-server/lacunas.md` §45, `g-08-loja-de-npc.md` e
`wyd-db/lacunas.md` §9 atualizados.

**Entrega de `merchant=2` (baú) da frente 1 (2026-12-27):** `REQShopList` de NPC com `merchant=2` na
vista lê `game.account_wallet.coin` e `game.vault_item` (slots 0..127) pelo novo
`AdaptadorCore::bau_da_conta`/`SessoesDoCanal::carregar_bau` (uma consulta SQL com `LEFT JOIN` sobre
`game.account_wallet` e `game.vault_item`) e responde `UpdateCargoCoin` (57 B,
`Coin@12`, `HEADER.ID` do cliente) seguido de `SendItem` (`inv_type=2`, `ITEM_PLACE_CARGO`) por slot
ocupado em ordem ascendente; baú vazio envia só a moeda e falha de persistência/fora da vista não
responde. Layout, offsets, `inv_type` e `HEADER.ID` ficam `H` até a captura 7662 (referência OpenWYD
`openCargo`). Testes de domínio, loopback (`loja_bordas`) e PostgreSQL (`npc_bau_pg`, com o adaptador
real como `wyd_game`, comparado a consulta direta e a baú vazio/carteira ausente) adicionados; o teste
PG foi compilado (`cargo check -p wyd-server --tests --features pg`) e permanece no caminho de skip sem
PostgreSQL. Suíte verde: `wyd-server` lib 404 + contrato 21, `wyd-protocol` lib 76 + contrato 34,
`wyd-core` unidade 50, `wyd-db` lib 122 + guarda 3. Sem commit/push e sem alteração de CI;
`wyd-server/lacunas.md` §45, `g-08-loja-de-npc.md` e `wyd-db/lacunas.md` §9 atualizados.

**Movimentação do baú da conta (2026-12-27):** `TradingItem` (`0x0376`), `Deposit` (`0x0388`) e
`Withdraw` (`0x0387`, ambos 16 B, `StandardParm`, `coin@12`) movem itens entre equip (0..15), mochila
(0..59) e baú (0..127) e moeda entre personagem e baú, com regras em `dominio::bau`, avisos do asset
(`loja_dialogo.tsv`, 9 chaves), recusa de cargo por `CloseCargo` (`0x019C`, header-only 12 B, `H`), respostas
ecô + `UpdateCargoCoin` + `UpdateEtc` ou ecô + `SendItem` origem/destino e persistência atômica com CAS via
`SaveCargoCoin`/`SaveCargoItem` no `wyd-core`/`wyd-db` (`game.character`, `game.account_wallet`,
`game.character_item`, `game.vault_item`; carteira ausente criada; `VersionConflict` sem gravar; falha
silencia). Testes de domínio, loopback (`bau` 4 + `bau_item` 6) e PostgreSQL (`bau_movimento_pg`, 3) verdes;
`wyd-server` lib 417 + contrato 21, `wyd-protocol` lib 77 + contrato 34, `wyd-core` unidade 50, `wyd-db`
lib 122 + guarda 3. Contra PostgreSQL 17 descartável (40 migrations), o filtro `bau` de
`tests/sistema` passou 4/4 (`npc_bau_pg` + `bau_movimento_pg`). Tudo `H` até a captura 7662 (layout/ordem,
textos, requisitos de equipamento e fusão de pilhas). Sem commit/push e sem alteração de CI;
`wyd-server/lacunas.md` §45, `g-08-loja-de-npc.md` e `wyd-db/lacunas.md` §9 atualizados.

**Bordas de `ShopList` e `npc_loja_pg` contra PostgreSQL real (2026-12-27):**
`testes_visibilidade/loja_bordas.rs` ganhou 3 testes de borda de `ShopList` em loopback — loja sem
itens com os 27 slots zerados, `quantity > 1` com os três pares de efeito ocupados sem acrescentar
`EF_AMOUNT` e `item_index=256` serializado em dois bytes (`00 01`) —, somados aos 3 testes de abertura do
baú (6 no arquivo; 7 após o teste de `Buy`/`Sell` com `merchant=2` abaixo). O módulo `tests/sistema/npc_loja_pg.rs` (`--features pg`, 2 testes) foi executado contra
PostgreSQL 17.12 descartável (container `postgres:17`, 40 migrations como `wyd_migrator` e os sete
seeds): 2/2 verdes, com 6.704 linhas em `content.npc_shop_item` e acesso de `wyd_game` confirmado, sem
divergência; antes ficava só compilado/no caminho de skip sem DSN. O teste PostgreSQL da UoW de comércio
em `wyd-db/tests/sistema/core_repository.rs` passou 1/1 e `tests/sistema/npc_bau_pg.rs` passou 1/1 em
PostgreSQL 17 descartável (40 migrations como `wyd_migrator`), sem divergência. Sem commit/push e sem
alteração de CI;
`wyd-server/lacunas.md` §45 e `g-08-loja-de-npc.md` atualizados.

**Quest do Campo de Treinamento — frente 5 (2026-12-27):** diálogo/quest dos treinadores (`merchant`
36/40/41) e do chefe (`merchant` 100 com `grade=16`, fallback `TrainerChief`) entregues em `dominio::quest`
e no CPSock `Opcode::Quest` (`0x028B`), com as 4 etapas, chaves 451–453, emblema 524, recompensas
481/652/682 e persistência atômica em `game.character_quest` + `game.character_item` (`SaveCharacterQuest`
com CAS; sem migração nova). `SessaoPostgres::estado_da_quest` exige a forma gravada (`step` 1–4 com
`progress = 1` e `completed_at` só no passo 4; linha ausente vira 0) e `CharacterQuestSave` tem teste
unitário de validação. Testes: domínio 9, loopback 5, PostgreSQL `tests/sistema/quest_pg.rs` 2/2;
`wyd-server` lib 435 + contrato 21, `wyd-core` 21 lib + 50 unidade, `wyd-db` lib 122 + guarda 3. `H` até a
captura 7662: textos/fala, bônus de equipamento das etapas 2–3 (só o refino `+3` da etapa 3 é gravado),
`SendScore`/`SendAffect`/`UpdateCarry`, limite de 60 slots e ordem dos quadros. Aceite no cliente 7662 e
frentes 2–4 seguem pendentes.

**Preservação de `flags` em itens (2026-12-27):** `ItemResumo` passou a carregar `flags: i32` (metadado de
persistência, fora do fio); leitura em `game.character_item`/`game.vault_item` (`personagem/lista.rs`,
`character_item_lock`, `vault_item_lock`, `item_do_bau`, `bau_da_conta`), CAS e inserts de
`character_item`/`vault_item` passam a gravar o valor do item em vez de zero. `salvar_item` incrementa
`character.version` via `character_touch_version` (0→1→2 no teste; conflito mantém 2), igual a moeda; o
contrato de `wyd-core` e `porta/bau.rs` declara `version` e `flags` no CAS/persistência. O teste
`bau_movimento_pg` confere todos os campos do item (`qty`, `refine`, `ancient`, `gem_effect`, `gem_value`
e `flags` 7/9) na troca mochila-baú, no retorno e nos conflitos de CAS na origem, no destino do
personagem com origem válida, no baú com `flags` divergente e no destino do baú, além do conflito de
moeda no saldo do baú e da versão (3/3); `quest_pg`
(2/2) e `npc_bau_pg` (1/1) também passam em PostgreSQL 17 descartável. Depósito/saque e `TradingItem`
validam antes do baú (`validar_moeda`/`validar_movimento`); depósito/saque usam
`carregar_moeda_do_bau` (só `game.account_wallet`, sem `game.vault_item`), `TradingItem` usa
`carregar_item_do_bau` (só o slot envolvido de `game.vault_item`, sem moeda) e a abertura usa
`carregar_bau`/`bau_da_conta` numa única consulta SQL (`LEFT JOIN`, mesmo snapshot); o loopback conta
leituras separadas (`leituras_do_bau`), leituras combinadas (`leituras_bau_completas`) e slots lidos
(`slots_do_bau_lidos`), e `npc_bau_pg` cobre a leitura combinada e por slot (filtro `bau` 4/4). Sem
migração nova e sem commit/push.

**Teste de `Buy`/`Sell` com `merchant=2` (2026-12-27):**
`testes_visibilidade/loja_bordas.rs::buy_e_sell_com_merchant_2_recusam_com_painel_sem_persistir`
cobre `Buy` e `Sell` apontando para NPC `merchant=2`: compra responde painel "Pode comprar itens
apenas do mercador." e venda responde painel "Possível vender somente para comerciantes.", sem
persistir (`comercio.registros()` vazio) e sem quadros extras; `loja_bordas.rs` fica com 7 testes
(3 bordas de `ShopList`, 3 de abertura do baú e 1 de `Buy`/`Sell` com `merchant=2`). Suíte verde
atual: `wyd-server` lib 434 + contrato 21, `wyd-protocol` lib 77 + contrato 34, `wyd-core` 20 lib + 50
unidade, `wyd-db` lib 122 + guarda 3. Sem commit/push e sem alteração de CI;
`wyd-server/lacunas.md` §45, `g-08-loja-de-npc.md` e `wyd-db/lacunas.md` §9 atualizados.

**Corrida de linha ausente no baú (2026-12-27):** `travar_sessao_e_personagem` (`commit/bau.rs`) agora
serializa pela conta com `SELECT id FROM game.account WHERE id = $1 FOR NO KEY UPDATE` antes de travar
personagem e carteira/slots, sem bloquear o `FOR KEY SHARE` das FKs, mantendo rollback em erro/conflito.
O novo teste PostgreSQL
`bau_movimento_pg::operacoes_do_bau_com_linha_ausente_esperam_o_lock_da_conta` segura `FOR NO KEY
UPDATE` em outra transação com `lock_timeout=200ms`, confirma `StoreError::Unavailable { retryable:
true }` sem escrita nem mudança de `version` para carteira e slot ausentes e repete com sucesso após
rollback. Filtro `bau` em PostgreSQL 17 descartável (40 migrations como `wyd_migrator`): 4/4
(`npc_bau_pg` 1 + `bau_movimento_pg` 3), sem divergência; sem migração nova e sem commit/push.

**Forma da linha de quest validada na leitura (2026-12-27):** `SessaoPostgres::estado_da_quest` passou a
exigir `progress = 1` e `completed_at` só no passo 4 para linhas existentes (`step` 1–4); linha ausente
continua `0`; forma divergente devolve `InvariantViolation::Other`. `quest_valida` usa `checked_add` na
etapa e tem teste unitário de `CharacterQuestSave`; `quest_pg` ganhou teste de linha existente, forma
inválida e conflito de etapa (2/2). Sem migração nova e sem commit/push.

**Revisão da frente 5 (2026-12-27):** a etapa 4 da quest conclui com `sem_espaco = false`: o emblema
consumido libera o próprio slot e a recompensa sempre cabe (teste de domínio cobre mochila cheia).
`sem_espaco` foi removido de `quest_dialogo.tsv` (16 chaves) e virou `Aviso::SemEspaco` em
`loja_dialogo.tsv` (10 chaves), com `quest::texto_sem_espaco` removido; o carregador de diálogo foi
centralizado em `dominio/dialogo.rs` e reutilizado por `quest/dialogo.rs` e `npc/dialogo.rs`. Testes
verdes: `wyd-server` lib `quest` 14 e `npc` 22, lib 435 + contrato 21. Sem migração nova e sem commit/push.

**Leitura consistente e por slot do baú (2026-12-27):** `AdaptadorCore::bau_da_conta` passou a ler
`game.account_wallet.coin` e `game.vault_item` em uma única consulta SQL com `LEFT JOIN` (snapshot da
instrução; carteira ausente vira `0`, itens sem carteira continuam visíveis e baú vazio devolve
`BauDeConta::default()`), e `SessoesDoCanal::carregar_bau` chama `RepositorioSessao::carregar_bau` uma
vez. `carregar_itens_do_bau`/`itens_do_bau` foram removidos; `TradingItem` valida antes e consulta só os
slots `LugarDoItem::Bau` de origem/destino por `carregar_item_do_bau` → `AdaptadorCore::item_do_bau`
(consulta por slot, sem moeda nem outros slots). O protocolo (`TradingItem`, `UpdateCargoCoin`,
`SendItem`, `CloseCargo`) ficou inalterado. Testes: loopback `bau_item` (7, incluindo bau↔bau lendo só
`[7, 9]`), `loja_bordas` (abertura com uma leitura combinada e zero leituras separadas) e PostgreSQL
`npc_bau_pg` (combinada, por slot presente/ausente, carteira sem itens, itens sem carteira e vazio).
Suíte verde: `wyd-server` lib 435 + contrato 21, `wyd-protocol` lib 77 + contrato 34, `wyd-core` 20 lib
+ 50 unidade, `wyd-db` lib 122 + guarda 3; PostgreSQL 17 descartável (40 migrations) filtro `bau` 4/4
(`npc_bau_pg` + 3 de `bau_movimento_pg`). Sem migração nova, sem commit/push e sem alteração de CI;
`wyd-server/lacunas.md` §45, `g-08-loja-de-npc.md` e `wyd-db/lacunas.md` §9 atualizados.

**Revisão de `flags`/`ItemResumo` (2026-12-27):** leitura, inserts de `game.character_item`/
`game.vault_item` e update de `game.character_item` centralizados em `personagem/item.rs`
(`item_de_linha`, `inserir_item_personagem`, `inserir_item_bau`, `atualizar_item_personagem`), sempre
com `flags`; removidos os mapeadores e SQL duplicados em `personagem/{bau,comercio,quest,lista}.rs` e
`core_repository/{bau,commit/bau,commit/comercio,commit/quest}.rs`. O teste de domínio
`movimento_troca_slots_entre_mochila_e_bau` confere `flags` 7/9 na origem e no destino. Verdes:
`wyd-db` lib 122, `wyd-server` lib `bau` 18 e `quest` 14, contrato 21, guarda 3; PostgreSQL 17
descartável (40 migrations) `bau` 4/4 e `quest_pg` 2/2. Sem migração nova, mudança de protocolo,
commit ou push.

**Revisão de `character_item_insert` (2026-12-27):** `character_item_insert` passou a usar
`INSERT ... ON CONFLICT DO NOTHING` e devolve `bool`; a concessão de item tenta até 80 slots livres
até gravar, sem sobrescrever slot ocupado nem perder seus metadados (`flags`, refino, Ancient e gema).
O teste PostgreSQL concorrente
`grant_de_item_nao_sobrescreve_slot_ocupado_e_usa_o_proximo_livre` segura o slot 0 em outra transação
e prova que o grant espera, preserva os metadados do slot existente e grava o novo item no slot 1;
filtro `grant` em PostgreSQL 17 descartável 6/6. Sem migração nova, mudança de protocolo, commit ou
push.

**Baú e comércio: repetição e concorrência (2026-12-27):** depois de `VersionConflict` ou
`StoreError::Unavailable { retryable: true }`, `selecao/resync.rs::recarregar_apos_conflito` relê o
personagem com `SessoesDoCanal::recarregar_personagem` e `CentralDeCena::sincronizar_inventario`
substitui moeda, equipamento e mochila na cena; falha de recarga é registrada sem trocar a cena nem
mascarar o erro original. Aplicado em `bau/item.rs`, `bau/moeda.rs`, `comercio/compra.rs` e
`comercio/venda.rs`. Loopback cobre repetição natural (`Buy` no mesmo slot reenvia `SendItem` sem novo
débito, `Sell` e `TradingItem` para slot vazio silenciam sem segundo efeito) e ressincronização
depois de conflito em moeda, item, compra e venda (`testes_visibilidade/{bau,bau_replay,comercio,comercio_venda}.rs`).
PostgreSQL 17 descartável (40 migrations como `wyd_migrator`) passou nos testes concorrentes de compra
(`compras_concorrentes_com_o_mesmo_saldo_so_uma_persiste`), compras em slots diferentes
(`compras_em_slots_diferentes_concorrentes_com_o_mesmo_saldo_so_uma_persiste`), compra contra venda
(`compra_contra_venda_concorrentes_no_mesmo_saldo_so_uma_persiste`), depósito, saque contra depósito e
movimento do baú (`depositos_concorrentes_com_o_mesmo_saldo_so_um_persiste`,
`saque_contra_deposito_concorrentes_no_mesmo_saldo_so_um_persiste`,
`movimentos_de_item_concorrentes_so_aplicam_uma_troca`,
`movimentos_inversos_entre_mochila_e_bau_so_um_persiste`): um vence, o outro recebe `VersionConflict`,
saldo/item e `character.version` refletem só uma gravação, e nos pares de sentidos opostos o estado
final é exatamente o de uma das duas operações. Decisão registrada (2026-12-27): manter o CAS como
única proteção, sem heurística de deduplicação no CPSock. `Deposit`/`Withdraw` levam só `coin` e
`TradingItem` só slots e `warp_id`; não há request id nem ACK. Repetição sequencial de comando válido
(depósitos iguais ou swap de ida e volta) é indistinguível de reenvio; deduplicar com segurança exige
mudar o protocolo, fora desta frente. Análise em `g-08-loja-de-npc.md` §6. O CPSock atende cada
conexão em uma thread e processa um frame por vez em `selecao::manter`, sem trava extra por
`SessionId`; a revisão de 2026-12-27 removeu `ComandosDaSessao` por ser redundante (`wyd-server` lib
462, contrato 21). Para acompanhar o CAS, `MetricasDeOperacoes` (`infra/metricas_operacoes.rs`) é
compartilhada entre `RedeCpsock` e `ServiceMetrics` e publica `wyd_server_cas_conflicts_total`,
`wyd_server_cas_resync_failures_total` e `wyd_server_cas_retries_total{operacao=...}`; logs
`result=operacao_version_conflict` e `result=operacao_retentativa` com `sessao`, `personagem` e
`operacao`, retry pendente por sessão e operação, e logs de resync com `motivo`, `personagem` e
`operacao` (`wyd-server` lib 449, contrato 21). O painel Grafana provisionado `wyd-cas-operacoes`
(`wyd-ops/scripts/monitoring/grafana/provisioning/dashboards/wyd-cas-operacoes.json`) mostra as taxas
por `operacao` dos três contadores em janela de 5 min; o contrato `monitoramento` valida as consultas.
`wyd-ops/scripts/monitoring/prometheus/alerts.yml` alerta `WydCasResyncFalhasSustentadas`
(`sum by (operacao) (rate(wyd_server_cas_resync_failures_total[5m])) > 0`, `for: 15m`) e
`WydCasPicoDeConflitos` (`sum by (operacao) (rate(wyd_server_cas_conflicts_total[5m])) > 0.1`,
`for: 5m`), com `severity: warning` e `operacao` nas labels; o mesmo contrato confere as expressões. `tests/sistema/bau_propriedade_pg.rs` gera sequências aleatórias
de moeda/item/compra/venda com expectativas obsoletas e prova conservação de moeda e itens, `version`
igual à inicial mais operações aceitas e estado intacto em `VersionConflict` (`bau_propriedade_pg`
2/2 em PostgreSQL 17 descartável). Sem migração nova, mudança de protocolo, commit ou push.

## Revisão de olhos frescos (2026-12-27)

- **Baú:** `Deposit`/`Withdraw` passaram a exigir HT ou NPC `merchant=2` na vista (antes só
  `TradingItem` exigia); sem acesso respondem `CloseCargo` sem ler nem persistir (`V`, teste
  `deposito_e_saque_exigem_guarda_na_vista_ou_skill_ht`; `wyd-server` lib 449, contrato 21).
- **Makefile/configs:** `rust-test-*` e `rust-cov*` alinhados ao CI (`cargo test`/`cargo llvm-cov`,
  sem `nextest`); comentários de skills no `Makefile` e referências obsoletas em `.pre-commit-config.yaml`,
  `.vscode/{settings,launch,tasks}.json`, `README.md`, skills comuns e `testes-analise.md` corrigidos.
- **Verificação:** `pre-commit run --all-files` 12/12 verdes (inclui fmt, clippy `-D warnings`, build
  Rust e Next), `cargo test -p wyd-server --lib` 449, `--test contrato` 21, `make doc-build` verde;
  sem commit/push e sem alteração de CI. Scripts de automação `Restart`/`visibilidade`/`comum`/`executar.sh`
  não estão presentes nesta árvore (`V` busca por `*.ps1`/`*.sh`); revisão deles segue fora deste checkout.
- **Frente 2:** `wyd-sim::dominio::combate` concentra as fórmulas legadas (`BASE_GetDamage`/
  `BASE_GetSkillDamage`/`SkillBaseDamage`, crítico duplo MSVC, aparo, resistência elemental, mana,
  Perfuração PvP, forçar/reflexo e proc Lâmina Aérea); `wyd-core::dominio::combate` decide alcance,
  morte e converte `PersonagemResumo`; o catálogo de `content.skill_catalog` é carregado no boot
  (`CatalogoDeHabilidades` fail-closed) e `SessoesDoCanal::definir_habilidades` o entrega à cena. O
  handler CPSock `selecao::ataque` liga `Attack`/`AttackOne`/`AttackTwo` (`dam=-1` = skill) e a
  resposta devolve `Progress`, `DoubleCritical` e `ReqMp`; skills 22/30/79/97 e 96+ (Sephira) seguem a
  referência, enquanto buffs/cura/revive são recusados (`skill_sem_dano`); a morte emite
  `RemoveMob::DEATH` ao atacante e aos observadores com o alvo na vista e remove o alvo da cena. O
  HP alterado do alvo é persistido por `SaveCharacterHp` (`salvar_hp_personagem`/
  `RepositorioSessao::salvar_hp`). Mobs combatentes de cena vêm de `NpcPronto::eh_mob_combatente`
  (`merchant == 0`, `Exp > 0` ou `Coin > 0`; `Coin@28`/`Exp@32`/`Carry[64]` do template) e aceitam
  `Attack` pelo `mob_id >= 1000`; ao morrer saem de `CreateMob`/delta e emitem `RemoveMob::DEATH`.
  A recompensa (EXP/level-up/ouro/drops) usa `GetExpApply`/solo Mortal/portão `UNKGOLD`/
  `divisor_base` em `wyd-sim`, a curva `g_pNextLevel` embutida (`assets/exp/g_pnextlevel.tsv`) e é
  persistida atomicamente por `SaveCharacterReward` (CAS de EXP/nível/ouro e slots `16+slot`), com
  `UpdateScore`, `Motion(14,3)` e `CreateMob` normal no level-up (antes do `UpdateEtc`),
  `UpdateEtc`/`SendItem` no handler; sem level-up não há `UpdateScore`, `Motion` nem `CreateMob`.
  O MP alterado por skill persiste por `SaveCharacterMp`
  (`salvar_mp_personagem`/`RepositorioSessao::salvar_mp`), e o ouro continua persistido por
  `SaveCharacterReward` (abate), `SaveCharacterTrade` (compra/venda) e `SaveCargoCoin` (baú).
  20 testes de loopback (`testes_visibilidade::combate`/`combate_skill`/`combate_morte`), incluindo
  o ciclo skill→MP/ouro→relogin, + 4 diretos de cena (`combate_cena`), 10 puros de combate + 6 de
  recompensa/drop/progressão + 2 da curva + 1 do template no `wyd-sim`/`wyd-server` e 6 no
  `wyd-core`;   `wyd-core` unidade 52, `wyd-server` lib 506, contrato 21. `Motion(14,3)`, `CreateMob` normal
  e multicast do `CreateMob` do level-up aos observadores na vista foram entregues em 2026-12-28
  (`V`); `MobKilled` completo, eventos da recompensa e o restante de `G-03` seguem pendentes;
  `WeaponDamage`/`Parry`/`Rsv`/affects, gate do item 746 no chão, clima, ordem de `Resist` e
  cooldown/alcance no cliente 7662 ficam `H`.
- **Ataque e cena (revisão 2026-12-28, `V`):** `selecao::ataque::tratar_corpo` separa erro de
  decode de erro de resposta/persistência (o `CommitUncertain` da recompensa fecha a conexão sem
  responder o ataque), `alvo_mob_valido` empresta o mob sem clonar `Carry[64]` e `AbateDeMob` deixa
  de duplicar a posição; `registrar_atingido` grava um único HP final para alvo repetido no pacote,
  enquanto mob repetido morto recebe zero e gera uma única recompensa/remoção. `combate_cena` cobre
  cooldown (recusa em 799 ms, aceita em 800 ms, recusa não desloca a janela), alvo repetido/morto e
  mob repetido; `combate_morte` cobre a falha incerta. **MP e ouro (revisão 2026-12-28, `V`):** skill
  que altera MP persiste por `SaveCharacterMp` e o HP do conjurador (skill 30) por `SaveCharacterHp`;
  o ouro do abate continua em `SaveCharacterReward`; o loopback
  `skill_que_abate_mob_persiste_mp_e_ouro_e_o_relogin_le_os_dois` cobre o ciclo com relogin lendo
  MP/ouro/EXP/nível persistidos. `wyd-server` lib 476, contrato 21.
- **Respawn (revisão 2026-12-28, `V`):** a morte em cena envia `RemoveMob::DEATH` também ao
  próprio morto (`client_id`) e guarda o corpo em `CentralDeCena::mortos` (descartado no release);
  o `_MSG_Restart` de personagem morto restaura HP=2 (`dominio::renascimento`, referência OpenWYD,
  `H` até a captura 7662), persiste por `SaveCharacterHp` (`CommitUncertain` fecha a conexão),
  reposiciona no spawn da última cidade, reinsere na cena (`registrar`) e responde `UpdateScore`
  (`0x0336`, 152 B, novo `payload/estado_score.rs`), `SetHpMp` (`0x0181`, 28 B, novo
  `payload/estado_hpmp.rs`; layout `V` em `Basedef.h:2024-2034`/`SendFunc.cpp:1722-1752`/Go
  `protocol/score.go:103-116`, `H` no 7662), `Action Effect=1` e `UpdateEtc`; personagem vivo
  mantém só `Action`. Loopback
  `morte_e_restart_renasce_no_spawn_com_hp_restaurado_e_pacotes_do_cliente` cobre morte→`Restart`→
  HP/posição/relogin. Validação da captura preparada em
  `crates/wyd-server/tests/integracao/captura_restart.rs`: com `WYD_CAPTURE_RESTART` apontando para
  um `capture.wydcap` real fora do repositório exige captura completa, `C2S Restart`, `UpdateScore`
  152 B com HP=2, `SetHpMp` 28 B seguinte com mesmo ID/HP=2/MP igual e pisos de `ReqHp`/`ReqMp`,
  `Action Effect=1` e `UpdateEtc` 48 B; sem a variável retorna sem rodar, sem bytes inventados.
  **Revisão de olhos frescos (2026-12-28, `V`):** o ack `RemoveMob::DEATH` do próprio morto só sai
  depois de `SaveCharacterHp(0)` (a fila antiga fica em `CentralDeCena::mortos` até o handler
  acionar), sem corrida com `Restart` imediato; `registrar` limpa corpo antigo da sessão e
  `registrar_descarta_corpo_antigo_e_restart_posterior_nao_o_revive` prova que o `Restart`
  posterior não revive o corpo descartado (só `Action`, sem `UpdateScore`/`SetHpMp`/`UpdateEtc`
  nem gravação de HP 2); personagem carregado com HP <= 0 na seleção é revivido por
  `hp_de_renascimento` (HP=2, `H` no
  7662) e persistido (como `ProcessDBMessage.cpp:765-766`), coberto por
  `morto_que_desconecta_sem_restart_volta_com_hp_restaurado_no_proximo_login`; ordem mantida com
  `PKInfo` próprio de `registrar` antes do `Action`. `tests/sistema/restart_pg.rs` (feature `pg`)
  cobre em PostgreSQL descartável (18.7 local, migrations como `wyd_migrator`) o caminho SQL real
  do `SaveCharacterHp` no respawn com processo e dois clientes TCP: HP 0/versão 1 após o ataque e
  HP 2/versão 2 após o `Restart`, e o caso `CommitUncertain` com gatilho diferido que falha o
  `COMMIT`, fecha a conexão sem quadros, mantém HP 0 e registra uma única tentativa de gravação
  (sem reenvio). O terceiro teste, `restart_carrega_cp_do_character_chaos_no_postgres_real_e_aplica_penalidade`,
  insere `cp = -55` só no alvo: o atacante sem linha em `character_chaos` recebe `PKPoint` 75 pelo
  `LEFT JOIN` e o alvo 20 no `MobName[12]` do `CNFCharacterLogin`; no campo, nível 36 com EXP 200.000
  perde 397 (`UpdateEtc.exp` e `game.character.exp` = 199.603) e mantém `cp = -55`. `--test sistema` 36 com `--features pg`; `wyd-server` lib 501, `--test integracao`
  31, `wyd-protocol` 43 layouts (lib 80, contrato 34, integração 6, propriedade 3), contrato 21.
  `H` restantes: valor 2 do HP, layout/ordem de `UpdateScore`/`SetHpMp`/`UpdateEtc` no 7662
  (captura real com o handler novo ainda não executada). **Morte/EXP/item/chaos do G-03 pela
  referência (2026-12-28, `V` referência, `H` 7662):** o OpenWYD mantém `PKDrop` desligado (sem
  drop de item), calcula EXP por nível (`mobDeathExpLoss`/`pvpExpLoss`, divisores por faixa, tetos
  150.000/30.000, ×3 para `10 < PKPoint <= 25` e ×5 nos demais, `/6` no PvP de campo, `FREEEXP`
  Mortal `level <= 35` 1-based, sem perda no PvP em cidade/arena) e usa `PKPoint` `1..150` a partir de
  `character_chaos.cp + 75`; `dominio::renascimento` substituiu `RegrasDeRespawn`/faixas/percentual/
  chance por essas funções, `PersonagemResumo` carrega `cp` (`LEFT JOIN character_chaos`) e
  `MobName[12]` usa o `PKPoint`; `restart::renascer` persiste a EXP sem item de `Carry` e sem
  `SendItem`. `save_de_penalidade` persiste a EXP (`items` vazio), preservando nível e moeda, e o
  item de morte 753/1726, que é `Equip[13]` (carga de `EF_SANC` em `refine`), não `Carry`:
  `dominio::renascimento::item_de_morte` decrementa a carga, limpa o slot ao zerar e a mudança vai
  em `CharacterRewardSave.equip` (`EquipItemChange`), gravada no mesmo `SaveCharacterReward` do
  respawn (slot 13 de `game.character_item`). Testes puros
  `item_de_morte_753_1726_em_equip_13_decrementa_e_limpa_ao_zerar` e
  `save_de_penalidade_persiste_item_de_morte_mesmo_sem_perda_de_exp` e loopbacks
  `restart::item_morte::{restart_decrementa_carga_do_item_de_morte_753_em_equip_13_e_persiste, restart_limpa_item_de_morte_1726_ao_zerar_carga_e_persiste}`
  cobrem decremento, limpeza, persistência e relogin (`EF_SANC` 43 no fio); `SendItem` imediato e
  captura 7662 seguem `H`.
  A revisão de olhos frescos cortou o caminho especulativo de itens de `Carry` da penalidade
  (`itens_da_penalidade` e mudanças de item em `save_de_penalidade`), o ramo `SameClan`/`CurKill`
  sem dados no resumo e manteve `cp_de_pk_point` porque o chaos PvP o usa. Loopback
  `restart_aplica_penalidade_de_exp_da_referencia_sem_dropar_item_e_volta_com_hp_dois`
  (200.000 → 199.603 no nível 36/PKPoint 20) e os testes puros de `dominio::renascimento::testes`
  provam a regra (CP/PKPoint, `FREEEXP` 35/36, PvE/PvP, ×3/×5, /6, tetos, arena, save sem item e
  respawn). O **respawn automático** é regra de produto do dono (2026-12-28), não valor da
  referência nem do cliente 7662 (o build de referência só tem `Restart` C2S): `RESPAWN_AUTOMATICO_SEGUNDOS`
  e `respawn_automatico_vencido` fixam 180 s após a morte para todos os personagens, sem prazo por
  faixa; `Morto` guarda `morto_em`, `RelogioDeParede` é injetado em `CentralDeCena` e a varredura
  do CPSock chama `processar_respawn_automatico` → `restart::renascer_automatico`; o loopback
  `morto_renasce_sozinho_aos_180_segundos_do_relogio_injetado` desliga a varredura de fundo e
  controla relógio e tick (179 s sem quadro, 180 s renasce) sem espera real. O timeout ocioso não
  desconecta mais o morto: `selecao::manter` detecta `TimeoutIdle` com `esta_morto`, renova a
  ociosidade via `ConexaoDeRede::renovar_ociosidade` e continua o loop; sessões vivas mantêm o prazo.
  O loopback `restart::timeout::morto_nao_e_desconectado_pelo_timeout_ocioso_e_renasce_depois`
  (perfil curto de 300 ms) prova renovação, ausência de EOF, respawn e fechamento posterior da sessão
  viva; `restart::automatico::morto_sobrevive_ao_timeout_ocioso_e_renasce_sozinho_aos_180_segundos`
  combina o perfil curto com o relógio fixo e prova o respawn automático aos 180 s sem `Restart`
  manual. A disputa watchdog × `Restart` manual é serializada pelo marcador `renascendo` em
  `retirar_morto`, coberta por `restart::concorrencia::watchdog_e_restart_manual_disputam_o_morto_e_so_um_renasce`;
  a corrida de HP entre ataques usa `persistir_hp_do_alvo` (trava e releitura do HP da cena), coberta
  por `combate_concorrencia::gravacao_atrasada_de_hp_nao_sobrescreve_o_valor_mais_novo`; e o loopback
  `restart::commit_incerto::commit_incerto_no_primeiro_alvo_ainda_entrega_ack_e_respawn_do_segundo`
  prova o ack de morte e o respawn do segundo alvo com `CommitUncertain` no primeiro.
  **Chaos da morte PvP (2026-12-28, `V` referência, `H` 7662):** `dominio::renascimento::chaos`
  porta a transferência de CP do assassino (`clamp(3*PKPoint/-25,-9,0)` no campo,
  `clamp(3*PKPoint/-20,-9,0)` em cidade/arena), a recuperação `+1` de `PKPoint` da vítima só no
  campo abaixo de 75, `CurKill` (até 200) e `TotKill` (até 32767) do assassino, `CurKill` da vítima
  zerado e `TotKill` preservado. `character_chaos` ganha `cur_kill`/`tot_kill` na migration
  `0041_character_kill_streaks.sql` (`SCHEMA_VERSION=41`); `PersonagemResumo` os carrega e
  `MobName[13]`/`[14..15]` (LE) os enviam. `CharacterRewardSave.chaos: Option<ChaosSave>` grava o
  CAS de CP/streaks junto da recompensa/morte em `SaveCharacterReward`; o chaos do assassino vai na
  recompensa do ataque e o da vítima é gravado antes do ack de morte; a penalidade de EXP do
  `Restart` usa o `cp` anterior à recuperação. Coberto por testes puros de `dominio::renascimento`,
  teste de `SaveCharacterReward` só de chaos no core, loopback
  `restart::chaos::morte_pvp_no_campo_persiste_cp_e_streaks_junto_da_morte` e pelo teste PostgreSQL
  real `restart_carrega_cp_do_character_chaos_no_postgres_real_e_aplica_penalidade` ampliado.
  O caminho especulativo de itens de `Carry` da penalidade foi cortado na revisão: `PKDrop` está
  desligado, `save_de_penalidade` grava EXP (`items` vazio) e o item 753/1726 (`Equip[13]`, carga de
  `EF_SANC`, não `Carry`) é modelado com decremento, limpeza ao zerar e persistência junto do
  respawn (`EquipItemChange`). `SameClan` real, `Guilty`, guerra, capa 548/549 ×3, três faixas de
  chaos da RF-PVP-002 e captura 7662 (incluindo `SendItem`) seguem `H`/pendentes de `G-03` completo. A suíte do servidor com
  `--features pg` passou em PostgreSQL 17 descartável recriado com as 41 migrations e os sete seeds
  (506 na lib, contrato 21, `sistema` 36 com os três casos de `restart_pg`, e2e e integração); a
  revisão de olhos frescos manteve `renascendo` + espera do HP 0 e a trava de HP com releitura, e
  cortou o caminho de itens de `Carry` da penalidade.
- **Respawn (revisão de olhos frescos, 2026-12-28, `V`):** corpo do morto guardado em
  `CentralDeCena::mortos` sob o lock da cena antes do `RemoveMob::DEATH` (ordem `sessoes`→`mortos`),
  sem `personagem_morto`/`renascer`/`guardar_corpos`; falha sem commit de `SaveCharacterHp` no
  respawn devolve o corpo e não responde (`CommitUncertain` fecha a conexão); handler de ataque
  mantém a política de persistência existente e persiste o HP do alvo morto antes de responder. O
  loopback de MP/ouro deixou de depender do portão `UNKGOLD` abrir. **Alvo repetido sem skill
  (2026-12-28, `V`):** paridade legada confirmada em `_MSG_Attack.cpp:297-331,1535-1624` e no porte
  Go (`combat.go`): sem deduplicação, o mesmo alvo em dois slots leva dois golpes no mesmo
  pacote/cooldown, com um único HP final persistido e uma morte; loopback
  `alvo_repetido_sem_skill_em_dois_slots_leva_dois_golpes_no_mesmo_cooldown` trava a regra,
  protocolo inalterado. **`SetHpMp`/captura do respawn (2026-12-28, `V` referência, `P` captura):**
  `SetHpMp` 28 B portado e enviado entre `UpdateScore` e `Action`; `ReqHp`/`ReqMp` no piso atual
  (`H` para alvo de poção pendente); teste de integração `captura_do_restart_confirma_ordem_layout_e_hp_2`
  lê `WYD_CAPTURE_RESTART` e não roda sem a captura real.   **Corrida HP 0/HP 2 (2026-12-28, `V`):**
  `retirar_morto` espera a gravação de HP 0 do ataque antes de liberar o respawn (a espera, não
  uma trava por personagem, garante a ordem; o `SaveCharacterHp` do PostgreSQL serializa pela
  linha de `game.session` com `FOR UPDATE`); loopback determinístico
  `respawn_espera_hp_zero_do_ataque_e_grava_hp_dois_depois` prova que HP 2 só grava depois e
  prevalece. **`UpdateScore` no level-up (2026-12-28, `V`):** `resposta_score::responder_update_score`
  reutiliza o payload de 152 B do `Restart` (`HEADER.ID=client_id`, nível 0-based no fio) e a
  montagem `score_corrente`/`nivel_para_wire` da seleção (merchant da classe, HP/MP correntes); o handler
  de ataque envia `UpdateScore` antes do `UpdateEtc` quando `SaveCharacterReward` sobe o nível, e
  não envia sem level-up. Loopbacks atualizados (`abate_de_mob`, alvo repetido e skill) e
  `combate_morte::levelup::abate_sem_level_up_nao_envia_update_score` cobrem a ordem e o campo
  `level`; `Motion(14,3)`, `CreateMob` normal e multicast do `CreateMob` do level-up aos
  observadores foram entregues em 2026-12-28 (`V`); os bônus de EXP da referência (`ExpBonus`/fada,
  RvR, novato +25% para nível <100, `DOUBLEMODE`, `KefraLive` e +15%/-15%) foram implementados na
  fórmula com teste puro da ordem; o bônus de EXP da fada em `Equip[13]` entrou como `ExpBonus`
  em `mobs.rs::exp_base` (2026-12-31, `V`), junto com `+2` por item de grau 7 e `+2` por item com
  gema Coral (`gem_effect == 3`), mas a origem dos eventos no servidor e
  `SetItemBonus`/captura 7662 seguem `H`, assim como `MobKilled` completo e o restante de `G-03`.
    `wyd-server` lib 506, contrato 21, `wyd-protocol` 43 layouts. **`Motion(14,3)` no level-up (2026-12-28,
  `V`):** `payload/motion.rs` porta `_MSG_Motion` (`0x036a`, 20 B: `Motion@12`/`Parm@14`/`NotUsed@16`,
  referência OpenWYD, `H` no 7662) e o handler envia `UpdateScore` → `Motion(14,3)` → `UpdateEtc`
  quando há level-up, sem `Motion` sem level-up; loopback determinístico
  `level_up_envia_motion_14_3_entre_update_score_e_update_etc` e os demais loopbacks de abate
  cobrem a ordem e os campos. `wyd-protocol` 43 layouts (lib 80, contrato 34, integração 6,
  propriedade 3), `wyd-server` lib 506; o multicast do `CreateMob` aos observadores na vista foi
  entregue (`multicast_create_mob_level_up`, loopback
  `level_up_multicast_create_mob_aos_observadores_na_vista`), e `MobKilled` completo, a origem dos
  eventos da recompensa e o restante de `G-03` seguem pendentes.
- **PvP em cidade e Arena_PvP de Armia (2026-12-28, `V` referência/cliente; `H` 7662):** a
  referência OpenWYD confirmou que não há bloqueio geral de PvP na cidade (`PvPZone = Arena ||
  Village`; `_MSG_Attack.cpp` "PK - War - Miss" só fora de cidade/guerra; gate `0x40` exige alvo com
  PK/`Guilty`; cidade/arena sem perda de EXP), e o cliente 7662 localiza `Arena_PvP` em
  `(2123,2144)` com bit `0x40` em `x=2124..2147, y=2140..2155`, dentro do `CityLimit` de Armia.
  `Campo_(Armia)` e `Zona_de_Teleporte(Campo_Armia)` não têm `0x40`; não há prova de campo PvP fora
  da cidade. O servidor Rust ainda usa `pvp_permitido(true)` constante e libera PvP em qualquer
  posição; o gate de cidade/`0x40` e o comportamento real 7662 seguem `H`, sem alteração de código.
  Registro em `planejamento-0.1.0/wyd-core/docs/specs/funcionalidades/g-03-pk-chaos-e-morte.md`,
  `planejamento-0.1.0/wyd-db/lacunas.md` §10.3 e `planejamento-0.1.0/wyd-server/lacunas.md` §46.
- **Regeneração, poções e familiares (2026-12-28, `V` unidade/loopback; `H` 7662):** regen HP/MP
  natural (tick de 1 s, crescimento `Level+30` a cada 10 ticks, teto 2000/tick, morto não regenera,
  dano/skill em `ReqHp`/`ReqMp`, `UpdateScore` na vista e `SetHpMp` só MP) e poções 400–409
  (`PotionDelay=100ms`, soma no alvo limitada ao máximo, consumo persistido por
  `CharacterRewardSave.items`) implementadas em `dominio::vida` + `visibilidade/vida*.rs` +
  `selecao/item.rs`; Nyerds 769 salva do golpe mortal com carga em `Equip[13]`, mantém a vítima em
  cena e envia `SendItem`/`UpdateScore` (sem `Emotion`/`SendEquip` no protocolo). Imp 753/Griupan 1726
  seguem no respawn. **Lacunas:** refino (incluindo 769 cap +9 da referência) não implementado;
  macro/auto-ataque não existe no servidor nem na referência (cliente inicia o ataque); captura 7662
  e E2E único portal → launcher → cliente real pendentes. Registro em `wyd-server/lacunas.md` §47,
  `g-14-fadas-e-familiares.md` §7 e `testes-analise.md` §14.
- **Pendências externas mantidas:** captura A1/golden (operador/QA), `G-18` (provedor externo),
  `LAC-POR-09` (agendador de fechamento), `A11`/`A20`/`M21`/`P-POR-08` (externas/arquitetura),
  `U5`/`LLCH-04` (Windows/NSIS) e `LBOT-05`/`LBOT-03` (contratos futuros). Frentes 2–5 do loop `0.1.0`
  (`wyd-server/lacunas.md` §45.3) seguem abertas; o aceite no cliente 7662 não foi executado.

## Revisão de 2026-12-31 (olhos frescos)

- **Código (`V`):** `visibilidade/gm.rs` atualiza `base_score.special` junto de `current_score.special`
  (o recálculo por `dominio::score::recalcular` parte de `base_score`), com teste em
  `visibilidade/gm/testes.rs`; `resposta_selecao::score_corrente` deixou de reatribuir
  `max_hp`/`max_mp`/`hp`/`mp` já vindos de `score_para_wire`; `mobs/drop.rs` usa `fadas::SLOT_FAMILIAR`;
  `dominio/drop.rs::divisor_efetivo` perdeu `.max(0)` redundante e ganhou comentário do piso; docstring
  duplicada de `mobs.rs::conceder_com_exp` e docstring de `adicionais.rs::EF_RUNSPEED` corrigidas;
  comentário do `db-init.sh` corrigido. Testes focados: `cargo test -p wyd-server --lib
  visibilidade::gm` 1/1, `visibilidade::mobs` 13/13, `cargo test -p wyd-sim --lib dominio::drop` 6/6.
- **Decisão revista (`V`):** `LSIM-10` passa a registrar a matemática oficial do 7662 no `sim`
  (`dominio/drop.rs`, `MobKilled.cpp:2758-2887`), alinhando `lacunas.md`, `wyd-sim-0.1.0.md`, planos,
  questionário, checklist e páginas publicadas do sim.
- **Contagens (`V`, 2026-12-31):** 43 migrations (`0001`–`0043`, `SCHEMA_VERSION = 43`, 111 tabelas;
  a `0042` cria `game.level_item_claim`) e 23 rotas de API no portal (inclui `/api/health`), atualizadas
  em `README.md`, `AGENTS.md`, `wyd-0.1.0.md`, panorama do portal, `plano-migrations.md`,
  `migrations-checklist.md`, `matriz-donos.md`, `ddl-confirmado.md`, specs do `wyd-db` e páginas
  publicadas; a página `0041_character_kill_streaks.md` corrigiu "41 de 41" para "41 de 43".
- **Configuração de IDE (`V`):** `.vscode/settings.json` ganhou a seção Python/pytest/Ruff apontando
  para o venv de `wyd-client/automacoes`.
- **Referências:** links para o antigo `automacao-analise.md` (removido do repositório em 2026-12-27)
  foram apontados para `testes-analise.md` §5/§7/§14, que absorveu a análise.
- **Validação (`V`):** `make doc-build` verde (`No issues found`); `pre-commit run --all-files` com os
  12 hooks `Passed` (inclui `rust-fmt`, `rust-lint`, `rust-build`, `next-fmt`, `next-lint`,
  `next-typecheck` e `next-build`).
- **Fase 3 `_MSG_ApplyBonus` (`V`/`P`, 2026-12-31):** tipos 0 (atributos) e 1 (maestria) entregues
  em `dominio/apply_bonus.rs`, `selecao/{despacho,bonus}.rs`, `AlteracaoDeBonus` e
  `commit/bonus.rs`; respostas `UpdateEtc`/`UpdateScore` na ordem da referência, multicast de
  `UpdateScore` aos observadores com `HEADER.ID` do sujeito, recusa sem texto (`H`) e transação
  atômica com CAS, `character_scores`, `character_special` e `character_status.hp_max/mp_max`
  quando INT/CON mudam o máximo; 6 unitários, 3 loopbacks e 1 teste PostgreSQL real (`bonus_pg`)
  verdes. Tipo 2/SOUL ficam para a Fase 5 (`fase-5-skillmaster-soul.md`); schema e rotas
  inalterados (43 migrations, 111 tabelas, 23 rotas). Detalhes em `wyd-server/lacunas.md` §51.
  **Validação final (2026-12-31, após `Box<PlanoDeBonus>` em `DecisaoDeBonus`):** `cargo fmt --all`
  sem pendências; testes focados 6 unitários + 3 loopbacks + 1 PostgreSQL (`bonus_pg`) e contrato
  21/21 verdes; `pre-commit run --all-files` com os 12 hooks `Passed` (RC=0, incluindo `rust-lint`
  com clippy `-D warnings` e `rust-build`).
  **Revisão de aderência (2026-12-31):** removidos de `AlteracaoDeBonus`, do CAS/transação, do
  dublê, do log e dos testes os campos não usados pelos tipos 0/1 (`skill_bonus`,
  `learned_skill_mask`, `coin`) e o ramo de moeda reservada; `anunciar_score_aos_observadores`
  deixou de devolver booleano descartado. Reexecutados `cargo fmt --all`, 6 unitários, 3 loopbacks,
  1 PostgreSQL (`bonus_pg`) e contrato 21/21, todos verdes; `pre-commit run --all-files` com os 12
  hooks `Passed` (RC=0). Sem commit/push.
  **Revisão com olhos frescos (2026-12-31):** removido o gate duplicado de morte do handler
  (o domínio devolve `Recusar("morto")`), removido `PlanoDeBonus.tipo` (o handler usa o
  `bonus_type` do pedido) e adicionada checagem de `rows_affected == 1` em `commit/bonus.rs`
  (`character_scores`, `character_status` e `character_touch_version`); 6 unitários, 3 loopbacks,
  1 PostgreSQL (`bonus_pg`) e contrato 21/21 verdes; `pre-commit run --all-files` com os 12 hooks
  `Passed` (RC=0).
- **Fase 3.1 Bônus de nível do Mortal (`V`/`H`/`P`, 2026-12-31):** `Tier` no resumo e leitura de
  `game.character.tier`, regra Mortal em `dominio/nivel.rs` (`score_bonus` por
  `BASE_GetBonusScorePoint`, `special_bonus` +2, `skill_bonus` +3/+4, AC +1 por nível), aplicação
  no abate, `BonusDeNivel` no `CharacterRewardSave`, CAS/rollback em `commit/recompensa.rs` e
  provas unitárias (5), loopback de level-up (3), PostgreSQL real `bonus_nivel_pg` (1) e contrato
  (21); Arch/Celestial, cura cheia/status e captura 7662 continuam `H`. Detalhes em
  `wyd-server/lacunas.md` §52 e no plano `wyd-server/docs/planos/bonus-de-nivel.md`.
- **Fase 5 `ApplyBonus` tipo 2 e gate SOUL (`V`/`H`/`P`, 2026-12-31):** fonte fail-closed em
  `content.item_catalog` 5000..5095 + `content.skill_catalog` (leitura `dados_de_skill_master`),
  regra pura em `dominio/skill_master.rs` (classe, pontos, 8º/16º/24º slot com 50.000.000 de ouro,
  nível, `Special[1..3]`, gate `Limite_da_Alma` 102 só Mortal), handler
  `selecao/bonus_skill.rs` com `UpdateScore`+`UpdateEtc` e recusa logada
  (`motivo=soul_somente_mortal`), `AlteracaoDeSkill` com CAS em `commit/skill.rs` (máscara,
  pontos, ouro, `character_scores`, `character_skill` com maestria mínima 300); 6 unitários,
  3 loopbacks, PostgreSQL real `bonus_skill_pg` (1) e contrato 21/21 verdes. Textos/UI, origem das
  Sephira e `ClassMaster` continuam `H`. Detalhes em `wyd-server/lacunas.md` §53 e no plano
  `wyd-server/docs/planos/fase-5-skillmaster-soul.md`.
- **Derivação de `skill_bonus` (`V`/`H`, 2026-12-31):** `BASE_GetBonusSkillPoint` em
  `dominio/skill_bonus.rs` (Mortal/Arch, nível 0-based, custo de `game.character_skill` +
  `content.skill_catalog.skill_point`, `PilulaOrc` por parâmetro) e aplicação/sincronização na
  leitura do `SessaoPostgres` (`listar/criar/excluir`): derivado divergente é gravado
  condicionalmente em `game.character.skill_bonus` para o CAS de `ApplyBonus` e level-up; 5
  unitários, PostgreSQL real `skill_bonus_pg` (3, inclui catálogo ausente), lib 590 e contrato 21
  verdes; `PilulaOrc` e
  `Tier::Outro`/`ClassMaster` continuam `H`. Detalhes em `wyd-server/lacunas.md` §54 e no plano
  `wyd-server/docs/planos/skill-bonus-derivado.md`.

## Revisão de 2027-01-01 (olhos frescos)

- **Respawn automático incerto (`V`):** `listener::processar_respawn_automatico` libera o morto e
  encerra o socket quando `renascer_automatico` devolve erro (`CommitUncertain` do
  `SaveCharacterHp`/`SaveCharacterReward`), igual ao `Restart` manual incerto; o loopback
  `restart::automatico::respawn_automatico_com_commit_incerto_fecha_a_conexao_e_libera_o_morto`
  prova o EOF e a liberação (`cargo test -p wyd-server --lib respawn_automatico_com_commit_incerto`,
  1/1).
- **G-03 com redação única (`V`):** `g-03-pk-chaos-e-morte.md` §1 fixa a regra vigente (`PKDrop`
  desligado, sem drop da mochila, item de morte 753/1726 em `Equip[13]`) e as RFs/§3/§5 deixam de
  afirmar drop/chance por faixa como regra atual; `lacunas.md` §45.3 tirou o item 753/1726 das
  pendências. Detalhes em `wyd-server/lacunas.md` §45.4.
- **Suíte `--features pg` em PostgreSQL 18.7 descartável (`V`):** recriado do zero com migrations e
  os sete seeds, `RUST_TEST_THREADS=1`: `lib` 595/595, `contrato` 12/12, `controle_tls` 6/6,
  `sistema` 61/61 (inclui `restart_pg` 3/3) e `integracao` 31/31. Fixtures corrigidas para
  acompanhar mudanças já em HEAD: rosto do Arch `face + 5 = 36` em `arch_pg`; `skill_bonus` sem a
  skill 5 em `restart_pg`; `peek` em `trocar_frame_e_manter` e `ler_entrada_em_cena` para o login
  com token auto-selecionado. Nessa rodada o `e2e` ficou 10/12 porque
  `login_dois_canais::cliente_completa_login_nos_dois_canais_e_recusa_invalidos` e
  `pin_sem_log::pin_nao_aparece_em_log_resposta_nem_rotulo` só semeavam o arquivo de contas, e o
  login lê conta e PIN de `game.account` (`ContasPostgres`). `pre-commit run --all-files`: 12/12
  hooks `Passed` (`RC=0`).
- **Fixtures de login no banco e `e2e` 12/12 (`V`, 2027-01-01):** `login_dois_canais` e
  `pin_sem_log` passaram a semear `portal.person`/`game.account`/`game.account_wallet` com
  `preparar_conta_no_banco` (senha/PIN argon2id), passar `WYD_DB_URL_GAME` ao servidor filho e
  limpar as linhas ao fim; `login_dois_canais` usa `teste01` e `teste02` (um por canal) e
  `pin_sem_log` confere a persistência do PIN novo no banco. Contra banco `wyd_e2e_local` recriado
  do zero (migrations e sete seeds) no PostgreSQL 17.12 do Compose e removido ao fim:
  `cargo test -p wyd-server --features pg --test e2e -- --test-threads=1` = 12/12 verdes `RC=0`.
- **Complexidade do respawn (`V`, decisão do operador em 2027-01-01):** manter o desenho atual
  (travas curtas da cena `sessoes`→`mortos`, espera determinística HP 0→2, marcador de morto e
  `save_de_penalidade` com item 753/1726 em `Equip[13]`), sem corte nem simplificação.
