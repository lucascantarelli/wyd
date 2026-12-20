# Automacoes do cliente WYD 7662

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
  executar.sh              wrapper WSL -> PowerShell no Windows (faz staging dos .ps1)
  comum/wyd-comum.ps1      biblioteca compartilhada (cliente, OCR, captura, .env)
  comum/wyd-guarda.ps1     guarda que recupera a sessao se o PowerShell morrer
  comum/wyd-recuperar.ps1  recuperacao manual ou por sinal (timeout/Ctrl+C/kill)
  login/fluxo-login.ps1    fluxo de login ponta a ponta (launcher -> personagens)
  login/testes-login.ps1   suite de testes reais (ui, recusas, pin, criacao)
  README.md                este arquivo
  login/README.md          plano, telas, coordenadas, testes e limites do login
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
```

Tambem funciona dentro do WSL, na raiz do repositorio:

```bash
bash wyd-client/automacoes/client/executar.sh login/testes-login.ps1
```

### Interrupcao, restauracao e recuperacao

- Antes de adaptar o cliente, `Start-WydSessaoCaptura` copia `WYD.exe`,
  `serverlist.bin` e `sn.bin` originais para
  `%LOCALAPPDATA%\WYD\automacoes\originais\` (backup persistente fora do repositorio).
- Cada sessao sobe uma guarda em processo separado (`comum/wyd-guarda.ps1`). Se o
  PowerShell principal terminar sem parada limpa (timeout, `kill`, Ctrl+C sem
  `finally`), a guarda encerra WYD/WYDLauncher/ECAP/peer, repoe os tres arquivos
  com conferencia de `SHA-256` e move a sessao sem `ficha.md` para
  `%LOCALAPPDATA%\WYD\automacoes\sessoes-incompletas\`.
- O `executar.sh` trata `INT`/`TERM` chamando `comum/wyd-recuperar.ps1`. A mesma
  recuperacao roda automaticamente no inicio da sessao seguinte, antes da guarda
  de `--client-dir`, para que uma execucao interrompida nao bloqueie a proxima.
- Recuperacao manual:
  `MSYS_NO_PATHCONV=1 wsl.exe -e bash /home/lucas/repositorios/wyd/wyd-client/automacoes/client/executar.sh comum/wyd-recuperar.ps1`.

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

### Configuracao e dependencias

- Cliente em `D:\wyd-client\client` (override: `WYD_CLIENTE_DIR`).
- Binarios de captura em `%LOCALAPPDATA%\WYD\bin\captura-2026-12-20`
  (`wyd-captura.exe`, `wyd-capture-endpoint.exe`; override: `WYD_BIN_CAPTURA`).
- Servidor WYD local + docker compose (banco `game.character`) e servico de captura
  ECAP em `127.0.0.1:8281`, com `serverlist.bin`/`sn.bin` apontando para o ECAP.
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
  mundo (`MUNDO-01`, com captura e metricas da cena renderizada). A execucao
  mais recente do conjunto `pin` (2026-12-20 17:43:24) tem 19 resultados, todos
  PASS; a execucao completa `-Conjunto todos` de 19:25:27 tem 52 resultados:
  47 PASS, 0 FALHA, 4 LIMITE, 0 BLOQUEADO e 1 NAO_EXECUTADO.
- `login/README.md`: mapa de telas e coordenadas, mensagens literais, matriz de
  testes, limites e roadmap.

## Resultados medidos e pendencias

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
- **Ultima execucao completa (`-Conjunto todos`, 2026-12-20 19:25:27, scripts
  atuais)**, relatorio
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
- **Pendente**: restam os 4 LIMITE e 1 NAO_EXECUTADO documentados em
  `login/README.md` (site externo e limites do proprio cliente); a suite completa
  `todos` foi reexecutada em 19:25:27 com `EXIT=0`.
- **Troca de PIN pelo cliente 7662 medida fora da suite (2026-12-20)**: nas
  sondas reais (`pin-novo6-164733`, `pin-novo6-165821`, `pin-volta-165942`) o
  roteiro e `Alterar` com o PIN atual (`change_numeric=0`), `Alterar` na tela
  `Insira Nova Senha(2)` (abre `Repita Nova Senha(2)` sem frame), repetir a
  nova senha e `Alterar` (`change_numeric=1` com a nova senha). O CPSock gravou
  a troca (`event=pin result=ok ... mode=alterado change=1`) e o PIN original
  foi restaurado pelo mesmo fluxo; PIN-06 continua parando em `Insira Nova
  Senha(2)` para nao alterar a conta compartilhada.

Os limites reais (mensagem "Falha ao tentar conectar." nao reproduzida,
Confirmar do Novo ID nao clicado, falta de teste automatizado que altere e
restaure o PIN e duvida sobre o frame de 12 B tolerado antes do PIN) estao
documentados em `login/README.md`.

## Creditos

- Cliente WYD 7662 (Episode II): propriedade dos seus autores/detentores
  (HANBITSOFT e responsaveis pela distribuicao local). Este repositorio nao
  redistribui binarios nem arquivos do cliente; apenas automatiza o cliente
  instalado localmente, com autorizacao do dono do jogo e creditos mantidos.
- Captura ECAP, launcher e servidor local: componentes do proprio projeto.
- Automacao, testes e documentacao: criados para uso interno do projeto.
