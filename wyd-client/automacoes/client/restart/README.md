# Automacao real do cliente 7662 - Restart/last_city

Valida o fluxo real do cliente WYD 7662 para `Restart` (`0x0289`) e o spawn pela
ultima cidade (`last_city=4`, Noatum). A automacao usa um cliente real (A) atras
do relay dev-only `restart/relay_restart.py`, que repassa o ECAP para o canal
real e injeta a morte letal. Nada do cliente, capturas ou evidencias vai para o
repositorio.

## Pre-requisitos (fora do repositorio)

- Canal real do `wyd-server` ativo (padrao: `127.0.0.1:18282`, health
  `http://127.0.0.1:17102/ready`, log `/tmp/wyd-server-2.log`).
- Banco temporario de captura com o personagem de teste em `last_city=4`
  (Noatum). O script nao altera o banco; o seed e a restauracao ficam fora do
  repositorio. O primeiro passo precisa cair dentro de Noatum
  (`1036..1072 x 1700..1760`), senao `RST-02` falha.
- Cliente 7662 em `D:\wyd-client\client` com `WYDLauncher.exe`, `WYD.exe`,
  `serverlist.bin` e `sn.bin` originais.
- Relay dev-only em `127.0.0.1:18290 -> 127.0.0.1:18282` com controle HTTP em
  `127.0.0.1:18291`. O `executar.sh` sobe o relay automaticamente se o controle
  nao responder; se o relay ja estiver ativo, usa o existente.
- Nenhum `WYD`, `WYDLauncher`, `wyd-capture-endpoint` ou `wyd-captura` ativo.
- Credenciais lidas do `.env` (`WYD_SERVER_LOGIN_*`) e nunca impressas.

## Execucao

```bash
bash wyd-client/automacoes/client/executar.sh restart/validar-restart.ps1
```

Opcoes uteis:

```bash
bash wyd-client/automacoes/client/executar.sh restart/validar-restart.ps1 \
  -ClientDirA "D:\wyd-client\client" \
  -PeerRelay 127.0.0.1:18290 \
  -CtlUrl http://127.0.0.1:18291 \
  -HealthUrl http://127.0.0.1:17102/ready \
  -LogServidor /tmp/wyd-server-2.log \
  -LogRelay /tmp/relay-restart.log
```

O que a automacao faz:

1. Pre-voo (`PRE-01`): relay ativo, `ctl /status`, canal real pronto, cliente
   original, portas livres e logs presentes.
2. Sobe a sessao de captura A e faz launcher, selecao do canal 1, login, PIN e
   selecao do personagem (`slot 0`, modelo X 654).
3. `RST-01`: confirma relay conectado ao peer real e `result=em_cena` da sessao.
4. `RST-02`: clica para dar um passo e exige o primeiro `result=passo` dentro de
   Noatum, provando o seed `last_city=4`.
5. `RST-03`: chama `/kill?id=<client_id>&damage=999999` no controle do relay e
   confere `INJECT AttackOne-letal` e `INJECT RemoveMob-1` no log do relay.
6. `RST-04`: clica no corpo/campo, detecta o dialogo modal pelo botao Confirmar e
   confere por OCR o texto "Retornar para a cidade?". Salva `03-dialogo.png`.
7. `RST-05`: clica em Confirmar e exige `C2S_RESTART_FRAME`/`C2S_RESTART_PLAIN`
   header-only de 12 B (`0c00`, tipo `8902`, id do `client_id`).
8. `RST-06`: exige `result=restart` com origem e destino no spawn de Noatum
   (`1050,1706`) e sem `result=restart_recusado`.
9. `RST-07`: exige `S2C_ACTION` do relay com `effect=1` e origem/destino no spawn.
10. Encerra a captura com stop limpo (`CAP-01`), restaura os arquivos originais do
    cliente e confirma que nao sobrou processo (`ENC-01`).

## Evidencias e resultado

Tudo fica fora do repositorio:

- Evidencias: `%LOCALAPPDATA%\WYD\automacoes\evidencias\restart-last-city-<data-hora>`
  (`relatorio.md`, `resumo.json`, capturas `cliente-a\*.png`, `log-canal-restart.txt`,
  `log-relay-restart.txt`).
- Sessoes/capturas brutas: `%LOCALAPPDATA%\WYD\automacoes\sessoes`.
- Logs: `%LOCALAPPDATA%\WYD\automacoes\logs`.
- Estado da execucao ativa: `%LOCALAPPDATA%\WYD\automacoes\logs\restart-ativa.json`.
- Log do relay: `/tmp/relay-restart.log`; PID do relay: `/tmp/relay-restart.pid`.

Codigos de saida: `0` sucesso; `1` falha de fluxo (`PRE-*`, `RST-*` ou `ERRO`);
`2` falha apenas de captura/limpeza.

## Recuperacao

Em `INT`/`TERM` ou saida anormal, o `executar.sh` chama
`restart/recuperar-restart.ps1`. Para rodar manualmente:

```bash
bash wyd-client/automacoes/client/executar.sh restart/recuperar-restart.ps1
```

A recuperacao e uma camada fina sobre `comum/wyd-comum.ps1::Invoke-WydRecuperacaoEstado`
(compartilhada com a visibilidade): encerra WYD/launcher/ECAP, fecha a captura, restaura
`WYD.exe`/`serverlist.bin`/`sn.bin`, para o relay iniciado pelo wrapper
(`/tmp/relay-restart.pid`) e remove o estado quando fica tudo ok. Se a parada do relay
falhar, `ok=False` e o estado e preservado. Em 2026-12-23 o fluxo foi exercitado com
`SIGINT` no meio da execucao real: `wrapper_rc=130`, recuperacao automatica limpou
processos, estado, relay/pidfile e restaurou os tres hashes; a prova isolada com relay
ativo devolveu `RECUPERACAO_RESTART ok=True processos_restantes=0 relay_parado=True`.
Evidencia em `%LOCALAPPDATA%\WYD\automacoes\evidencias\recuperacao-interrupcao-20261223-204124`;
analise completa em `automacao-analise.md` na raiz.

## Limites

- O `Restart` validado e o do dialogo manual pos-morte; o gatilho automatico de
  180 s nao e capturado.
- O script nao faz seed nem le o banco: o estado pos-sessao (`last_city` e
  `pos_x`/`pos_y`) deve ser conferido no banco temporario fora do repositorio.
- A execucao real depende do cliente 7662 instalado e do canal real.
