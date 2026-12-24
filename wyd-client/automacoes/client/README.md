# Automacoes do cliente WYD 7662

> Plano de migracao incremental desta automacao para Python (aprovado em 2026-12-24):
> [`planejamento-0.1.0/wyd-client/docs/planos/migracao-automacao-python.md`](../../../planejamento-0.1.0/wyd-client/docs/planos/migracao-automacao-python.md).
> Ate a F5 os scripts `.ps1`/`executar.sh` eram a execucao oficial. Na F6 (2026-12-24) o
> `login/fluxo-login.ps1` passou a ser executado pelo Python por padrao via `executar.sh`; os
> demais fluxos continuam em `.ps1` (com modo sombra). Rollback: `WYD_AUTOMACAO_EXECUTOR=ps1`.

Automacao real do cliente WYD 7662 (Episode II) para abrir o launcher, entrar no
jogo, selecionar servidor, fazer login, ler e digitar o PIN, validar mensagens do
cliente e testar os botoes das telas. Os scripts foram escritos para acelerar o
trabalho do agente e evitar repetir comandos manuais.

## Escopo e regras

- Nada do cliente (screenshots, capturas, binarios, logs) e gravado no repositorio.
  Evidencias e sessoes ficam fora, em `%LOCALAPPDATA%\WYD\automacoes\`.
- Credenciais nunca sao impressas, gravadas em log, documentadas ou enviadas ao git.
  Os scripts leem `.env` (ou variaveis de ambiente) sem mostrar valores.
- O uso e restrito ao cliente instalado localmente, com autorizacao do dono do jogo,
  mantendo os creditos originais. Nao ha software ilegal, bypass de protecao ou
  alteracao permanente do cliente.
- O launcher mantem `unsafe_code = "forbid"`; nenhuma alteracao de codigo-fonte do
  cliente/jogo e feita por estes scripts.
- Alteracoes locais do repositorio sao preservadas; esta automacao nao faz commit,
  push, deploy nem CI.

## Estrutura

```
wyd-client/automacoes/client/
  executar.sh              wrapper WSL -> Windows: staging dos .ps1, executor ps1/python/sombra
  comum/wyd-comum.ps1      biblioteca compartilhada (cliente, OCR, captura, .env, recuperacao)
  comum/wyd-dois-clientes.ps1  helpers compartilhados de duas sessoes (Restart e visibilidade)
  comum/wyd-guarda.ps1     guarda que recupera a sessao se o PowerShell morrer
  comum/wyd-recuperar.ps1  recuperacao manual ou por sinal (single-client)
  login/fluxo-login.ps1    fluxo de login ponta a ponta (launcher -> personagens)
  login/testes-login.ps1   suite de testes reais (ui, recusas, pin, criacao)
  login/simular-demora-proxying.ps1  checagem focada do retry com demora simulada
  restart/validar-restart.ps1  validacao real de Restart/last_city pelo relay
  restart/relay_restart.py     relay dev-only do Restart (repassa ao canal real e injeta morte)
  restart/recuperar-restart.ps1  recuperacao por estado da execucao de Restart
  restart/README.md        roteiro, criterios e limites do Restart
  visibilidade/validar-dois-clientes.ps1   validacao assistida de visibilidade com dois clientes 7662
  visibilidade/recuperar-visibilidade.ps1  recuperacao das duas sessoes por estado fora do repo
  README.md                este arquivo
  login/README.md          plano, telas, coordenadas, testes e limites do login
  visibilidade/README.md   pre-requisitos, topologia, roteiro, criterios e limites da visibilidade
```

## Como executar

O PowerShell 5.1 do Windows nao le caminhos UNC do WSL (`\\wsl.localhost\...`).
Por isso os scripts oficiais ficam no repositorio WSL e sao executados via
`executar.sh`, que copia os `.ps1` para
`%LOCALAPPDATA%\WYD\automacoes\bin\` e chama `powershell.exe -File`.

No Git Bash (Windows), na raiz do repositorio:

```bash
# Fluxo de login completo (launcher -> servidor -> login -> PIN -> personagens)
MSYS_NO_PATHCONV=1 wsl.exe -e bash /home/lucas/repositorios/wyd/wyd-client/automacoes/client/executar.sh login/fluxo-login.ps1

# Fluxo parando em uma etapa: selecao-servidor | login | pin | personagens
MSYS_NO_PATHCONV=1 wsl.exe -e bash /home/lucas/repositorios/wyd/wyd-client/automacoes/client/executar.sh login/fluxo-login.ps1 -Ate pin

# Suite de testes (todos | ui | recusas | pin | criacao)
MSYS_NO_PATHCONV=1 wsl.exe -e bash /home/lucas/repositorios/wyd/wyd-client/automacoes/client/executar.sh login/testes-login.ps1 -Conjunto ui

# Suite de PIN com troca e restauracao real opcional do PIN
MSYS_NO_PATHCONV=1 wsl.exe -e bash /home/lucas/repositorios/wyd/wyd-client/automacoes/client/executar.sh login/testes-login.ps1 -Conjunto pin -TrocaPin

# Checagem focada do retry com demora simulada de status/proxying
MSYS_NO_PATHCONV=1 wsl.exe -e bash /home/lucas/repositorios/wyd/wyd-client/automacoes/client/executar.sh login/simular-demora-proxying.ps1

# Validacao de visibilidade com dois clientes 7662 (exige operador, dois diretorios de cliente e o canal 2 real)
MSYS_NO_PATHCONV=1 wsl.exe -e bash /home/lucas/repositorios/wyd/wyd-client/automacoes/client/executar.sh visibilidade/validar-dois-clientes.ps1 -ClientDirA "D:\wyd-client\client" -ClientDirB "C:\WYD\cliente-b"

# Recuperacao manual das duas sessoes de visibilidade
MSYS_NO_PATHCONV=1 wsl.exe -e bash /home/lucas/repositorios/wyd/wyd-client/automacoes/client/executar.sh visibilidade/recuperar-visibilidade.ps1
```

Tambem funciona dentro do WSL, na raiz do repositorio:

```bash
bash wyd-client/automacoes/client/executar.sh login/testes-login.ps1
```

### Executor Python, rollback e sombra (F6)

- O wrapper le `WYD_AUTOMACAO_EXECUTOR` (`ps1`, `python` ou `sombra`). Sem a variavel,
  `login/fluxo-login.ps1` usa `python` (corte da F6) e os demais scripts usam `ps1`.
- `python`/`sombra` exigem `WYD_AUTOMACAO_PYTHON` com o caminho do `python.exe` do Windows que
  tenha o pacote `wyd-automacao` instalado com o extra `windows` (por exemplo, uma venv em
  `%TEMP%\wyd-f6-python\.venv\Scripts\python.exe`); o wrapper troca o diretorio para um caminho
  Windows valido antes de chamar o Python.
- No modo Python de `login/fluxo-login.ps1`, o wrapper traduz `-Ate`, `-SessionId`, `-Scenario`,
  `-CaptureRoot`, `-EvidenciasDir` e `-SemSalvarEvidencias` para `login fluxo`; `-CaptureRoot` e
  `-EvidenciasDir` aceitam caminho WSL e sao convertidos para Windows. Os nomes de parametro sao
  aceitos sem diferenciar caixa (como no PowerShell) e `-Ate` e normalizado para minusculas.
  `-Usuario`, `-Senha` e `-Pin` sao recusados nesse modo (as credenciais vem do ambiente ou do
  `.env`, lidas em memoria).
- Rollback: `WYD_AUTOMACAO_EXECUTOR=ps1` executa o `.ps1` legado como antes. No modo `ps1`/`sombra`
  os argumentos vao direto ao PowerShell; use caminhos Windows (ou omita `-CaptureRoot`/
  `-EvidenciasDir` para os padroes do legado), pois o PowerShell nao le `/mnt/...`.
- Modo `sombra`: roda o `.ps1` escolhido e, em paralelo, `sombra observar` (observador passivo que
  nao clica nem digita). O observador grava `eventos.jsonl`, PNGs da area do cliente quando a
  cena/PIN muda, OCR periodico e `resumo.json` (hashes/processos finais) em
  `%LOCALAPPDATA%\WYD\automacoes\evidencias\sombra-<carimbo>\`; o wrapper cria o arquivo `parar` no
  fim e imprime `SOMBRA <pasta>`.
- Validacao real em 2026-12-24 (V): `restart` em modo `sombra` passou `10/10` (observador
  `sombra-20261224-130129`, `ok=true`); `visibilidade` em modo `sombra` com cliente B (`admin1`),
  relay/canal 2 e `teleporte-dev` passou `PRE-01`/`VIS-01`..`VIS-04`/`CAP-01`/`ENC-01` nas 4
  execucoes, mas `VIS-05` falhou nas 4 (navegacao automatica fora da faixa
  `2116..2119 x 2100..2103` ou dialogo aberto sem `result=teleporte`), entao `VIS-06`..`VIS-08`
  nao rodaram; o operador continua necessario para posicionar/confirmar no portal. Relatorio
  consolidado fora do repo em
  `%LOCALAPPDATA%\WYD\automacoes\evidencias\gate-f6-sombra-restart-visibilidade-20261224-130132\relatorio.md`.
- O fluxo Python nao usa a guarda `comum/wyd-guarda.ps1`: `preparar_sessao` recusa WYD/
  WYDLauncher/ECAP ativos e restaura/garante backup antes de iniciar; o encerramento fica em
  `finally` (parada da captura, fechamento do cliente, restauracao, verify/restore e resumo).
  A recuperacao de sessao sem ficha (`Invoke-WydRecuperacaoSessao`, que move a sessao para
  `sessoes-incompletas`) nao foi portada e segue so no legado.

### Interrupcao, restauracao e recuperacao

- Antes de adaptar o cliente, `Start-WydSessaoCaptura` copia `WYD.exe`,
  `serverlist.bin` e `sn.bin` originais para
  `%LOCALAPPDATA%\WYD\automacoes\originais\` (backup persistente fora do repositorio).
- Cada sessao sobe uma guarda em processo separado (`comum/wyd-guarda.ps1`). Se o
  PowerShell principal terminar sem parada limpa (timeout, `kill`, Ctrl+C sem
  `finally`), a guarda encerra WYD/WYDLauncher/ECAP/peer, repoe os tres arquivos
  com conferencia de `SHA-256` e move a sessao sem `ficha.md` para
  `%LOCALAPPDATA%\WYD\automacoes\sessoes-incompletas\`.
- O `executar.sh` trata `INT`/`TERM` chamando a recuperacao especializada do
  script: `restart/recuperar-restart.ps1` para `restart/validar-restart.ps1`,
  `visibilidade/recuperar-visibilidade.ps1` para
  `visibilidade/validar-dois-clientes.ps1` e `comum/wyd-recuperar.ps1` para os
  demais. As duas primeiras sao camadas finas sobre
  `comum/wyd-comum.ps1::Invoke-WydRecuperacaoEstado`, que concentra encerrar
  processos, fechar capturas, restaurar originais e parar o relay. A mesma
  recuperacao geral roda automaticamente no inicio da sessao seguinte, antes da
  guarda de `--client-dir`, para que uma execucao interrompida nao bloqueie a
  proxima.
- `visibilidade/validar-dois-clientes.ps1` nao usa as guardas single-client:
  gerencia duas sessoes/ECAPs/diretorios (reutilizando `comum/wyd-dois-clientes.ps1`)
  e grava o estado em `%LOCALAPPDATA%\WYD\automacoes\logs\visibilidade-ativa.json`.
  `executar.sh` chama `visibilidade/recuperar-visibilidade.ps1` em `INT`/`TERM` e
  em saida diferente de zero, e o proprio `finally` do script tambem para as
  duas sessoes, fecha clientes/ECAPs e restaura os dois diretorios com conferencia
  de `SHA-256`; a recuperacao por estado fica para queda abrupta ou interrupcao
  forcada e so remove o estado quando os dois clientes e processos estao limpos.
- Recuperacao manual:
  `MSYS_NO_PATHCONV=1 wsl.exe -e bash /home/lucas/repositorios/wyd/wyd-client/automacoes/client/executar.sh comum/wyd-recuperar.ps1`
  (single-client) ou
  `MSYS_NO_PATHCONV=1 wsl.exe -e bash /home/lucas/repositorios/wyd/wyd-client/automacoes/client/executar.sh visibilidade/recuperar-visibilidade.ps1`
  (visibilidade).

Validacao de interrupcao real em 2026-12-23 (Restart com `SIGINT` e visibilidade com
`SIGTERM`, no meio de execucoes com estado ativo): os dois wrappers terminaram com
`130`/`143`, a recuperacao automatica removeu processos, estado, relay/pidfile e
devolveu os hashes originais dos clientes A e B; o container PostgreSQL descartavel e
os temporarios foram removidos. Evidencia em
`%LOCALAPPDATA%\WYD\automacoes\evidencias\recuperacao-interrupcao-20261223-204124`.
A revisao completa desta rodada esta em `automacao-analise.md` na raiz.

Validacao feita em 2026-12-20 com os scripts atuais: tres sessoes reais
interrompidas com o cliente aberto (screenshot `02-selecao-servidor.png` gerado)
por `timeout -s TERM` no wrapper (`rec-timeout3-20261220-180457`), `kill` do
PowerShell principal (`rec-kill-20261220-180710`) e Ctrl+C via terminal
(`rec-ctrlc-20261220-180820`). A guarda registrou
`recuperacao ok=True wyd=True serverlist=True sn=True processos=True` nos tres
casos, os hashes originais voltaram e nao restaram WYD/WYDLauncher/ECAP/captura.
`kill` e Ctrl+C moveram a sessao sem `ficha.md` para `sessoes-incompletas`; no
`timeout` a recuperacao fechou a captura (`ficha.md` com `Motivo=peer_eof`,
`Completa=false`, `sessao=fechada`) e a sessao ficou em `sessoes`. A execucao
seguinte (`fluxo-login.ps1 -Ate selecao-servidor`, `rec-next3-20261220-181049`)
terminou com `ok=True etapa=selecao-servidor`, captura incompleta esperada
(`verify=3`, exit 2), `restore=0 cliente_restaurado=True
arquivos_originais=True processos_limpos=True`; `comum/wyd-recuperar.ps1`
respondeu `RECUPERACAO sessoes=0 ok=True wyd=True serverlist=True sn=True`.

### Codigos de saida

- `fluxo-login.ps1`: `0` fluxo ok e captura completa valida; `1` fluxo falhou
  (mensagem `ERRO ...`); `2` fluxo ok mas captura/restauracao invalida.
- `testes-login.ps1`: `0` nenhum resultado `FALHA` (pode haver `LIMITE`,
  `BLOQUEADO`, `NAO_EXECUTADO` documentados); `1` pelo menos um `FALHA`.
- `visibilidade/validar-dois-clientes.ps1`: `0` validacoes, capturas e
  restauracao ok; `1` falha de etapa (`PRE`/`VIS`/`ERRO`); `2` etapas ok mas
  captura (`CAP`), restauracao (`ENC`) ou limpeza falhou.
- `visibilidade/recuperar-visibilidade.ps1`: `0` duas sessoes recuperadas e
  estado removido (ou estado ausente); `1` restauracao/limpeza incompleta, com
  estado preservado para nova tentativa.

### Configuracao e dependencias

- Cliente em `D:\wyd-client\client` (override: `WYD_CLIENTE_DIR`).
- Binarios de captura em `%LOCALAPPDATA%\WYD\bin\captura-2026-12-20`
  (`wyd-captura.exe`, `wyd-capture-endpoint.exe`; override: `WYD_BIN_CAPTURA`).
- Servidor WYD local + docker compose (banco `game.character`) e servico de captura
  ECAP em `127.0.0.1:8281`, com `serverlist.bin`/`sn.bin` apontando para o ECAP.
- Validacao de visibilidade: depende do operador e do cliente 7662 instalado em
  dois diretorios distintos (overrides `-ClientDirA`/`-ClientDirB`), de dois
  ECAPs (`127.0.0.1:8281` e `127.0.0.2:8281`) apontando para o mesmo canal real
  (padrao `-Peer 127.0.0.1:18282`, health `http://127.0.0.1:17102/ready`, log
  `/tmp/wyd-server-2.log`) e da feature `teleporte-dev` ligada no canal 2
  (`WYD_SERVER_FEATURES=login,game,metrics,teleporte-dev,-delivery,-control`).
  Evidencias em `%LOCALAPPDATA%\WYD\automacoes\evidencias\visibilidade-dois-clientes-<data-hora>`;
  sessoes em `%LOCALAPPDATA%\WYD\automacoes\sessoes`; nada gravado no repo.
- `.env` do repositorio (lido via WSL; override do caminho Linux: `WYD_REPO_WSL`,
  padrao `/home/lucas/repositorios/wyd`).
- Chaves usadas (somente nomes): `WYD_SERVER_LOGIN_USER`,
  `WYD_SERVER_LOGIN_PASSWORD`, `WYD_SERVER_LOGIN_PIN`, `WYD_ADMIN_ACCOUNTS`,
  `WYD_ADMIN_ACCOUNTS_PASSWORD`, `WYD_ADMIN_ACCOUNTS_PIN`.
- PowerShell 5.1 no Windows e OCR WinRT (pt-BR). Texto dos `.ps1` em ASCII puro.

## O que foi entregue

- `comum/wyd-comum.ps1`: leitura de `.env` via WSL sem imprimir valores; foco,
  clique e teclado Win32 na area do cliente (800x600, origem 3,26); screenshots;
  OCR WinRT com comparacao fuzzy; leitores de PIN (glifos 2x5 ancorados na
  area atual da janela do cliente), mensagens, dialogos, lista de servidores,
  campo ID e contagem de asteriscos; inicio do launcher/jogo; selecao de
  servidor/login/PIN; sessao ECAP com marcas, parada graciosa, restauracao,
  verificacao de hashes e ficha; backup persistente dos originais, guarda de
  execucao e recuperacao de sessao interrompida.
- `login/fluxo-login.ps1`: fluxo de login real; o fluxo completo ate a selecao
  de personagem foi medido com captura completa (`complete=true`, `motivo=stop`,
  marca `handshake_end`, `verify=0`, `restore=0`, cliente restaurado, processos
  limpos), inclusive depois dos ajustes de recuperacao e OCR/timing.
- `login/testes-login.ps1`: suite de casos cobrindo botoes de selecao de
  servidor, login, validacoes de ID/senha, recusas do servidor, PIN (digitos,
  Confirmar vazio, Voltar, Alterar, Cancelar, PIN errado), selecao de personagem
  (painel, Voltar, Conectar/em_cena), criacao de personagem e validacao real
  do PIN no CPSock (aceite com `AccountSecure`, recusa com
  `AccountSecureFail`, Alterar, Cancelar e PIN reaberto) e entrada visual no
  mundo (`MUNDO-01`, com captura e metricas da cena renderizada). O caso
  opcional `-TrocaPin` (com `pin` ou `todos`) altera o PIN de teste pelo fluxo
  real (`Alterar` nas tres telas) e restaura o PIN original em `finally`,
  inclusive em falha. A execucao padrao do conjunto `pin` (2026-12-20 17:43:24)
  tem 19 resultados, todos PASS; com `-TrocaPin` (2026-12-20 20:41:44) tem 23
  resultados, todos PASS. A execucao completa mais recente `-Conjunto todos`
  (2026-12-21 00:08:43) teve 49 resultados: 44 PASS, 1 FALHA, 3 LIMITE,
  0 BLOQUEADO e 1 NAO_EXECUTADO, `EXIT=1`; a de 2026-12-20 21:13:36 teve 52
  resultados (47 PASS, 0 FALHA, 4 LIMITE, 1 NAO_EXECUTADO, `EXIT=0`); a de
  20:55:18 teve 49 resultados (43 PASS, 1 FALHA, 4 LIMITE, 1 NAO_EXECUTADO,
  `EXIT=1`).
- `login/simular-demora-proxying.ps1`: checagem focada do retry de
  `Enviar-Credenciais` com demora simulada de `status`/`proxying` (carrega a
  funcao real de `testes-login.ps1`; mark real via `Invoke-WydMarca` e
  `wyd-captura.exe mark` contra canal de controle local simulado; login/foco/
  clique como stubs contados).
- `login/README.md`: mapa de telas e coordenadas, mensagens literais, matriz de
  testes, limites e roadmap.
- `visibilidade/validar-dois-clientes.ps1`: automacao assistida com dois clientes
  reais 7662 (A no canal 1 com ECAP `127.0.0.1:8281` e B no canal 2 com ECAP
  `127.0.0.2:8281`, ambos no mesmo canal 2 real), validando selecao/entrada
  bilateral (`VIS-01`), passo (`VIS-02`), travessia de vista ida/volta
  (`VIS-03`/`VIS-04`), teleporte Armia<->Noatum (`VIS-05`/`VIS-06`), logout de A
  com B em cena (`VIS-07`), falhas de entrega/construcao (`VIS-08`), capturas A/B
  (`CAP-01`/`CAP-02`) e restauracao/limpeza (`ENC-01`). A execucao real nao foi
  executada nesta entrega; depende do operador e do ambiente 7662 com
  `teleporte-dev` ligado. Detalhes em `visibilidade/README.md`.
- `visibilidade/recuperar-visibilidade.ps1`: recuperacao idempotente por estado
  fora do repo para as duas sessoes/diretorios da visibilidade, acionada pelo
  `executar.sh` em `INT`/`TERM`/saida nao-zero do script de visibilidade ou
  manualmente.

## Resultados medidos e pendencias

- **Checagem focada da demora de `status`/`proxying` medida em 2026-12-21
  07:19:23** (`login/simular-demora-proxying.ps1`), relatorio
  `%LOCALAPPDATA%\WYD\automacoes\evidencias\retry-login-sim-20261221-071923\relatorio.md`:
  `EXIT=0`, 2 cenarios `PASS`. `atraso` (3000 ms): marcas `credencial-enviada`
  (57 ms) e `login-clique-repetido` (2251 ms), 1 envio de credenciais
  (`Send-WydLogin`, 177 ms), 1 clique de retry em (357,330) (2352 ms) e
  `status`/`proxying` depois das duas marcas; total 3299 ms. `controle`
  (300 ms): so `credencial-enviada` (2 ms), 1 envio (75 ms), 0 cliques de retry
  e total 440 ms. A funcao `Enviar-Credenciais` e o `Invoke-WydMarca` /
  `wyd-captura.exe mark` sao reais; controlador ECAP, eventos e evento atrasado
  sao simulados; login/foco/clique sao stubs que contam chamadas. Nao mede o
  cliente real nem o ECAP real.
- **Execucao completa medida em 2026-12-21 00:08:43 (`-Conjunto todos`, com a marca
  `login-clique-repetido` em `Enviar-Credenciais`)**, relatorio
  `%LOCALAPPDATA%\WYD\automacoes\evidencias\testes-login-20261221-000843\relatorio.md`:
  `total=49 PASS=44 FALHA=1 LIMITE=3 BLOQUEADO=0 NAO_EXECUTADO=1`, `EXIT=1`.
  Retry: as 7 sessoes com `credencial-enviada` (`recusa-senha-001058`,
  `pin-principal-001207`, `pin-selecao-001253`, `pin-alterar-001345`,
  `pin-cancelar-001418`, `pin-voltar-confirmar-001509`, `criacao-admin-001545`)
  registraram `status`/`proxying` e 0 registraram `login-clique-repetido`; nenhum
  segundo clique de Login foi acionado. Falha: `REC-01ERRO` (`Caso recusa-conta`,
  `processo nao apareceu: WYD`); a sessao `recusa-conta-001025` tem 0/0 bytes,
  `Completa=false`, `Motivo=stop`, marcas so `capture_start, capture_stop` e
  arquivos originais restaurados; `REC-01A`, `REC-01S`, `REC-01B` e `REC-01TEC`
  nao foram registrados. Limites: `LOG-08` (ID muito longo nao atingivel; campo
  trunca em 12), `LOG-12` (Senha muito longa nao atingivel; campo trunca em 10)
  e `REC-03B` (`Falha ao tentar conectar.` sem mensagem apos `peer_eof` nem em
  novo clique com ECAP encerrado). `-TrocaPin` nao foi usado.
- **Retry de clique de Login instrumentado e medido em 2026-12-20 21:40:10
  (`-Conjunto pin`)**, relatorio
  `%LOCALAPPDATA%\WYD\automacoes\evidencias\testes-login-20261220-214010\relatorio.md`:
  `total=19 PASS=19 FALHA=0 LIMITE=0 BLOQUEADO=0 NAO_EXECUTADO=0`, `EXIT=0`.
  Nas 5 sessoes com `credencial-enviada` (`pin-principal-214010`,
  `pin-selecao-214107`, `pin-alterar-214158`, `pin-cancelar-214231`,
  `pin-voltar-confirmar-214321`), 0 registraram a marca
  `login-clique-repetido` e todas registraram `status`/`proxying`; nenhum
  segundo clique de Login foi acionado nesta execucao. `-TrocaPin` nao foi
  usado.
- **Execucao completa medida em 2026-12-20 21:13:36 (`-Conjunto todos`, scripts
  atuais com o ajuste aplicado em `Enviar-Credenciais`)**, relatorio
  `%LOCALAPPDATA%\WYD\automacoes\evidencias\testes-login-20261220-211336\relatorio.md`:
  `total=52 PASS=47 FALHA=0 LIMITE=4 BLOQUEADO=0 NAO_EXECUTADO=1`, `EXIT=0`.
  `ui` 19, `recusas` 8, `pin` 19 e `criacao` 6; `PIN-07`, `PIN-07B`, `CHAR-04`
  e `PIN-CANC-TEC` PASS. A sessao `pin-cancelar-211947` registrou
  `{"event":"status","state":"proxying"}`, `Bytes cliente->servidor=164`,
  `Bytes servidor->cliente=2020` e marcas `capture_start, credencial-enviada,
  client_connected, peer_connected, handshake_end, resposta, client_eof,
  peer_eof` (a falha anterior `pin-cancelar-210042` tinha `0/0` e sem
  `proxying`). `MUNDO-01 PASS` (`em_cena=True slot=0 tilemap_falha=False
  visual=True dif=0.906 mean=327.5 cores=147 escuro=0.028`); CRI-04/CRI-05 PASS
  (`AutoTeste` criado, excluido com soft-delete e ausente da tela) e
  sessoes/arquivos restaurados. `-TrocaPin` nao foi usado; o numero de
  repeticoes do clique de Login nao foi instrumentado.
- **Execucao completa medida em 2026-12-20 20:55:18 (`-Conjunto todos`, scripts
  atuais)**, relatorio
  `%LOCALAPPDATA%\WYD\automacoes\evidencias\testes-login-20261220-205518\relatorio.md`:
  `total=49 PASS=43 FALHA=1 LIMITE=4 BLOQUEADO=0 NAO_EXECUTADO=1`, `EXIT=1`.
  `ui` 19, `recusas` 8, `pin` 16 e `criacao` 6; `criacao` passou (`CRI-01..05`
  e `CRI-TEC PASS`), sem recorrencia de `CRI-ERRO`. Falha `PIN-CANC-ERRO`
  (`PIN nao abriu`) na sessao `pin-cancelar-210042`: `Bytes cliente->servidor=0`,
  `Bytes servidor->cliente=0`, marcas so `capture_start, credencial-enviada,
  capture_stop`, sem `status state=proxying`; sessao restaurada (`restore=0`,
  `cliente_restaurado=True`, `arquivos_originais=True`, `processos_limpos=True`).
  `PIN-07`, `PIN-07B`, `CHAR-04` e `PIN-CANC-TEC` nao foram registrados;
  `-TrocaPin` nao foi usado.
- **Troca e restauracao de PIN pelo fluxo real (`-Conjunto pin -TrocaPin`,
  2026-12-20 20:41:44)**, relatorio
  `%LOCALAPPDATA%\WYD\automacoes\evidencias\testes-login-20261220-204144\relatorio.md`:
  `total=23 PASS=23 FALHA=0 LIMITE=0 BLOQUEADO=0 NAO_EXECUTADO=0`, `EXIT=0`.
  `PIN-09 PASS` alterou o PIN de teste pelo fluxo real (`Alterar` nas tres
  telas; logs `change=0`, sem frame na nova senha e `mode=alterado change=1` na
  repeticao, com selecao aberta) e `PIN-10 PASS` restaurou o PIN original pelo
  mesmo fluxo; sessoes `pin-troca`/`pin-restaurar` com `completa=True
  motivo=stop verify=0 restore=0` e arquivos/processos restaurados. O caso so
  roda com `-TrocaPin` (exige `-Conjunto pin` ou `todos`); a restauracao fica em
  `finally`, e a medicao cobriu o caminho normal, sem simular falha.
- **Mundo revalidado (`-Conjunto pin`, 2026-12-20 17:43:24)**, relatorio
  `%LOCALAPPDATA%\WYD\automacoes\evidencias\testes-login-20261220-174324\relatorio.md`:
  `total=19 PASS=19 FALHA=0 LIMITE=0 BLOQUEADO=0 NAO_EXECUTADO=0`, `EXIT=0`,
  `MUNDO-01 PASS` (`em_cena=True slot=0 tilemap_falha=False visual=True
  dif=0.78 mean=245.3 cores=74 escuro=0.028`): a cena do mundo abriu com mapa
  `Field1616.trn`, personagem e HUD, sem `Fail to Load TileMap` no `WYD.log`;
  arquivos/processos restaurados. O personagem legado sem posicao usa
  2096/2096 (`2096 >> 7 = 16`) e o release persiste `pos_x/pos_y=2096`.
- **Criacao/exclusao revalidada com o servidor novo (`-Conjunto criacao`,
  2026-12-20 14:55:49)**, relatorio
  `%LOCALAPPDATA%\WYD\automacoes\evidencias\testes-login-20261220-145549\relatorio.md`:
  `total=6 PASS=6 FALHA=0 LIMITE=0 BLOQUEADO=0 NAO_EXECUTADO=0`, `EXIT=0`,
  CRI-04/CRI-05 PASS com o `BaseMob` integral, o inventario inicial completo e a
  posicao/recall 2096/2096 persistidos; arquivos/processos restaurados.
- **Execucao completa anterior (`-Conjunto todos`, 2026-12-20 19:25:27,
  scripts atuais)**, relatorio
  `%LOCALAPPDATA%\WYD\automacoes\evidencias\testes-login-20261220-192527\relatorio.md`:
  `total=52 PASS=47 FALHA=0 LIMITE=4 BLOQUEADO=0 NAO_EXECUTADO=1`, `EXIT=0`.
  Por conjunto: `ui` 19 (16 PASS, 2 LIMITE, 1 NAO_EXECUTADO), `recusas` 8
  (6 PASS, 2 LIMITE), `pin` 19 PASS e `criacao` 6 PASS. `MUNDO-01 PASS`
  (`em_cena=True slot=0 tilemap_falha=False visual=True dif=0.773 mean=246.2
  cores=71 escuro=0.026`); CRI-04/CRI-05 PASS (`AutoTeste` criado, excluido com
  soft-delete e ausente da tela) e arquivos/processos restaurados. Tentativa
  anterior de 19:14:09 terminou `EXIT=1` com `CRI-ERRO` (`PIN nao abriu`: cliente
  ficou na tela de Login preenchida, sem bytes no ECAP); a repeticao passou.
  Matriz e limites ficam em `login/README.md`.
- **PIN-07B revalidado com o servidor que valida `AccountSecure` (`-Conjunto pin`,
  2026-12-20 13:04:50)**, relatorio
  `%LOCALAPPDATA%\WYD\automacoes\evidencias\testes-login-20261220-130450\relatorio.md`:
  `total=19 PASS=18 FALHA=0 LIMITE=0 BLOQUEADO=1 NAO_EXECUTADO=0`, `EXIT=0`, com
  `PIN-07B PASS`. O fluxo visual e o mesmo do servidor sem validacao, mas o
  0x0FDE do PIN reaberto agora e validado (`event=pin result=ok ... mode=conferido
  change=0`) e nao aparece `tolerado camada=selecao size=32`; detalhe em
  `login/README.md`.
- **Medido em 2026-12-20 com os scripts atuais**: recuperacao validada em tres
  interrupcoes reais com o cliente aberto (`timeout -s TERM`
  `rec-timeout3-20261220-180457`, `kill` do PowerShell principal
  `rec-kill-20261220-180710` e Ctrl+C via terminal
  `rec-ctrlc-20261220-180820`), todas com
  `recuperacao ok=True wyd=True serverlist=True sn=True processos=True`, hashes
  originais restaurados e processos limpos; a execucao seguinte
  `fluxo-login.ps1 -Ate selecao-servidor` (`rec-next3-20261220-181049`) terminou
  com `ok=True`, `restore=0`, `cliente_restaurado=True`,
  `arquivos_originais=True`, `processos_limpos=True` e `comum/wyd-recuperar.ps1`
  respondeu `sessoes=0 ok=True`. O fluxo completo `-Ate personagens` seguinte
  (`rec-next2-20261220-180909`) tambem nao travou: chegou a selecao de
  personagem com captura completa (`verify=0`, `restore=0`, 42.6s, `personagens=True`,
  `servidor_aceito=True`), mas o resumo marcou `ok=False` porque a checagem ainda
  esperava `tolerado camada=selecao size=32`, log do servidor antigo sem handler de
  PIN. A checagem foi corrigida para `event=pin result=ok ... mode=(conferido|cadastrado)`
  e medida em 2026-12-20 18:54:32 (`fix-accountsecure-20261220-185432`, evidencia
  `fluxo-login-20261220-185434`): `ok=True`, `servidor_accountsecure=True`,
  `captura_completa=True`, `verify=0`, `restore=0`, `EXIT=0`, 40.1s; detalhe em
  `login/README.md`.
- **Medido em 2026-12-20 19:25:27** (`-Conjunto todos`, scripts atuais),
  relatorio
  `%LOCALAPPDATA%\WYD\automacoes\evidencias\testes-login-20261220-192527\relatorio.md`:
  `total=52 PASS=47 FALHA=0 LIMITE=4 BLOQUEADO=0 NAO_EXECUTADO=1`, `EXIT=0`,
  com CRI-04/CRI-05 PASS (criacao e exclusao de `AutoTeste` pelo cliente real,
  persistencia e soft-delete no banco) e arquivos/processos restaurados.
- **Revalidacao da falha intermitente de 19:14:09 medida em 2026-12-20
  (V):** 8 execucoes validas de `-Conjunto criacao` passaram (`6 PASS / 0
  FALHA`, `EXIT=0`) e 20 ciclos de login `admin1` ate o PIN passaram sem
  repetir `CRI-ERRO` (`PIN nao abriu`); uma tentativa extra parou antes da
  interface por chave ausente do `.env`. Detalhe e evidencias em
  `login/README.md` e em
  `%LOCALAPPDATA%\WYD\automacoes\evidencias\revalidacao-cri-erro-20261220\`.
- **Pendente**: restam 3 LIMITE e 1 NAO_EXECUTADO nesta execucao (`LOG-08`,
  `LOG-12`, `REC-03B` e `LOG-04`); a execucao completa `todos` de 2026-12-21
  00:08:43 terminou com `FALHA=1` (`REC-01ERRO`, `processo nao apareceu: WYD`)
  e `EXIT=1`. A de 21:13:36 passou com `FALHA=0` e `EXIT=0`, sem
  `PIN-CANC-ERRO`; a de 20:55:18 terminou com `PIN-CANC-ERRO` (`PIN nao abriu`,
  `EXIT=1`), sem recorrencia de `CRI-ERRO`. O retry de `Enviar-Credenciais` foi
  medido em checagem focada com demora simulada (entrada de 07:19:23); a suite
  real ainda nao registrou `login-clique-repetido`. Limites e bloqueios
  documentados em `login/README.md`.
- **Troca de PIN pelo cliente 7662 na suite (`-TrocaPin`, medido em 2026-12-20
  20:41:44)**: `PIN-09 PASS` e `PIN-10 PASS` com `Alterar` nas tres telas e PIN
  original restaurado pelo mesmo fluxo, sem imprimir PINs; detalhe e relatorio
  acima. As sondas reais (`pin-novo6-164733`, `pin-novo6-165821`,
  `pin-volta-165942`) permanecem como historico do roteiro; PIN-06 continua
  parando em `Insira Nova Senha(2)` para nao alterar a conta compartilhada.

Os limites reais (mensagem "Falha ao tentar conectar." nao reproduzida,
Confirmar do Novo ID nao clicado e duvida sobre o frame de 12 B tolerado antes
do PIN) estao documentados em `login/README.md`; a repeticao divergente da troca
de PIN segue no roadmap de `login/README.md`.

## Creditos

- Cliente WYD 7662 (Episode II): propriedade dos seus autores/detentores
  (HANBITSOFT e responsaveis pela distribuicao local). Este repositorio nao
  redistribui binarios nem arquivos do cliente; apenas automatiza o cliente
  instalado localmente, com autorizacao do dono do jogo e creditos mantidos.
- Captura ECAP, launcher e servidor local: componentes do proprio projeto.
- Automacao, testes e documentacao: criados para uso interno do projeto.
