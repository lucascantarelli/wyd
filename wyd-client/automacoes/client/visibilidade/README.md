# Validacao de visibilidade com dois clientes reais

Automacao assistida para validar os deltas de visibilidade do `wyd-server` com
dois clientes WYD 7662 reais, dois ECAPs e um canal real do servidor. A execucao
depende do operador e do cliente 7662 instalado localmente; o script abre e faz
login nos dois clientes, mas os movimentos no mundo, a ida aos portais e o
logout podem exigir acao do operador. Nada do cliente, capturas ou evidencias e
gravado no repositorio.

## O que e validado

| Id | Etapa | O que prova no log do canal 2 |
|---|---|---|
| `VIS-01` | Selecao/entrada | B entra depois de A e o canal registra `result=visibilidade_entrada` e `result=visibilidade_presentes` de B com `criacoes>=1` e `falhas_construcao=0` (`CreateMob` bilateral). |
| `VIS-02` | Passo na vista | A gera `result=passo` e `result=visibilidade` de A com `acoes>=1`, `remocoes=0`, `criacoes=0` (B recebe `Action`). |
| `VIS-03` | Travessia de vista (saida) | A sai da janela Chebyshev de raio 16 e o log traz `result=visibilidade` de A com `remocoes>=1` e `result=visibilidade_mover` de A com `remocoes>=1` (B recebe `RemoveMob`). |
| `VIS-04` | Travessia de vista (retorno) | A volta para a vista de B e o log traz `result=visibilidade` e `result=visibilidade_mover` de A com `criacoes>=1`, `remocoes=0` (B recebe `CreateMob`). |
| `VIS-05` | Teleporte Armia->Noatum | `result=teleporte` de A em `x=2116..2119, y=2100..2103 -> 1044,1724` e delta de A com `acoes>=1`, `remocoes>=1`, `criacoes=0` (B recebe `Action Effect=1` + `RemoveMob`). |
| `VIS-06` | Teleporte Noatum->Armia | `result=teleporte` de A em `x=1044..1047, y=1724..1727 -> 2116,2100` e delta de A com `acoes>=1`, `remocoes=0`, `criacoes>=1` (B recebe `CreateMob` + `Action`). |
| `VIS-07` | Logout de A | A e encerrado com `stop` limpo enquanto B fica em cena; o canal registra `result=visibilidade_saida` de A com `remocoes>=1` (B recebe `RemoveMob LOGOUT`). |
| `VIS-08` | Falhas de entrega/construcao | Nenhuma linha `result=visibilidade_entrega_falhou`, `result=visibilidade_construcao_falhou` ou `falhas_construcao>0` nas linhas novas do canal durante a execucao. |
| `CAP-01`/`CAP-02` | Capturas A e B | As duas sessoes fecham com `completa=true`, `motivo=stop`, `verify=0`, `restore=0`, `client_changed=false`, arquivos originais e ECAP/cliente encerrados. |
| `ENC-01` | Restauracao | Os dois diretorios de cliente voltam aos hashes originais, nao restam `WYD`, `WYDLauncher`, `wyd-capture-endpoint` nem `wyd-captura` e as sessoes iniciadas foram encerradas. |

`VIS-01` a `VIS-08` conferem o log do canal; a ordem exata dos quadros no bruto
(`CreateMob -> Action -> RemoveMob`) e a segunda leitura/golden continuam sendo
passos separados do processo de captura. Esta automacao nao substitui a A1 nem a
segunda leitura independente.

## Pre-requisitos

- Cliente WYD 7662 em dois diretorios **fora do repositorio**, com copias
  completas e distintas (por exemplo `D:\wyd-client\client` e `C:\WYD\cliente-b`).
  Cada diretorio precisa de `WYD.exe`, `WYDLauncher.exe`, `serverlist.bin` e
  `sn.bin` originais; o script recusa diretorios iguais, arquivos ausentes ou
  hashes diferentes do original. O launcher e necessario para o cliente 7662
  renderizar a tela de selecao.
- O canal real 2 do `wyd-server` rodando no mesmo banco e com a mesma
  `WYD_SERVER_CROSSOVER_KEY`; por padrao `127.0.0.1:18282`, health em
  `http://127.0.0.1:17102/ready` e log em `/tmp/wyd-server-2.log`. O canal precisa
  estar com a feature dev-only `teleporte-dev` ligada (por exemplo
  `WYD_SERVER_FEATURES=login,game,metrics,teleporte-dev,-delivery,-control`).
  Sem essa flag o teleporte responde `result=teleporte_recusado ... motivo=rota_ausente`
  e `VIS-05` falha.
- O log do canal 2 precisa existir e receber as linhas `result=visibilidade...`,
  `result=passo`, `result=teleporte` e `result=em_cena`. O caminho padrao e WSL
  (`/tmp/wyd-server-2.log`); aceita-se caminho Windows via `-LogServidor`.
  Redirecione o servidor real para esse arquivo antes de executar (por exemplo
  `Tee-Object` na janela do canal 2), pois as janelas sem redirecionamento nao
  gravam log em arquivo.
- Contas do `.env` (lidas via WSL, nunca impressas): A =
  `WYD_SERVER_LOGIN_USER`/`WYD_SERVER_LOGIN_PASSWORD`/`WYD_SERVER_LOGIN_PIN`
  (personagem slot 0, Aprendiz); B = primeira conta da lista JSON de
  `WYD_ADMIN_ACCOUNTS` (por exemplo `["admin1","admin2"]`; o script aceita
  tambem lista separada por virgula/espaco) com
  `WYD_ADMIN_ACCOUNTS_PASSWORD`/`WYD_ADMIN_ACCOUNTS_PIN` (personagem slot 1,
  Guardiao; modelo em `485,404` pelo layout de 3 slots da selecao). Use contas
  diferentes e com PIN valido nos arquivos `contas.dev` do CPSock.
- Portas livres antes de comecar: `8281` em `127.0.0.1` e `127.0.0.2`, porta
  `80` em `127.0.0.1` e `127.0.0.2`, e nenhum `WYD`, `WYDLauncher`,
  `wyd-capture-endpoint` ou `wyd-captura` ativo.
- Operador presente na maquina, com o terminal interativo e os dois clientes
  visiveis (a automacao traz cada janela para frente antes de clicar/ler; elas
  podem ficar sobrepostas, use Alt+Tab ou organize as janelas).

## Topologia usada

| Cliente | Servidor escolhido no 7662 | ECAP | Peer (servidor real) |
|---|---|---|---|
| A | grupo 1 / canal 1 | `127.0.0.1:8281` | `127.0.0.1:18282` (canal 2) |
| B | grupo 1 / canal 2 | `127.0.0.2:8281` | `127.0.0.1:18282` (canal 2) |

Os dois ECAPs usam `--adapter serverlist-7662 --dois-canais` e o mesmo peer real
(por padrao o canal 2), para que A e B fiquem no mesmo processo de canal e se
vejam. Cada cliente usa seu proprio diretorio/backup; os dois `serverlist.bin`
mistos sao gerados pelo adaptador e restaurados no fim. Nao aponte A e B para
processos de canal diferentes: eles nao compartilham cena.

## Como executar

Via `executar.sh` (na raiz do repo):

```bash
MSYS_NO_PATHCONV=1 wsl.exe -e bash /home/lucas/repositorios/wyd/wyd-client/automacoes/client/executar.sh visibilidade/validar-dois-clientes.ps1 -ClientDirA "D:\wyd-client\client" -ClientDirB "C:\WYD\cliente-b"
```

Dentro do WSL:

```bash
bash wyd-client/automacoes/client/executar.sh visibilidade/validar-dois-clientes.ps1
```

Parametros:

- `-ClientDirA` (padrao `D:\wyd-client\client`) e `-ClientDirB` (padrao
  `C:\WYD\cliente-b`): diretorios distintos do cliente, fora do repo.
- `-Peer` (padrao `127.0.0.1:18282`): peer real do canal 2, usado pelos dois
  ECAPs.
- `-HealthUrl` (padrao `http://127.0.0.1:17102/ready`): saude do canal real.
- `-LogServidor` (padrao `/tmp/wyd-server-2.log`): log do canal (caminho WSL ou
  Windows).
- `-CaptureRoot` (padrao `%LOCALAPPDATA%\WYD\automacoes\sessoes`): sessoes de
  captura, fora do repo.
- `-EvidenciasDir` (padrao
  `%LOCALAPPDATA%\WYD\automacoes\evidencias\visibilidade-dois-clientes-<data-hora>`):
  screenshots, `relatorio.md`, `resumo.json` e `log-canal-visibilidade.txt`.
  Caminhos dentro de `repositorios\wyd` ou UNC do WSL sao recusados.
- `-SessionIdBase` (padrao `visib-auto-<data-hora>`): as sessoes viram
  `<base>-a` e `<base>-b`; cada tentativa precisa de base nova.
- `-Scenario` (padrao `F-cena`), `-Operador` (padrao `Automacao Dev`),
  `-SemSalvarEvidencias` (nao grava screenshots).

## Roteiro durante a execucao

1. O script confere ambiente, hashes, portas, canal, log e ausencia de estado
   pendente; sobe as duas sessoes de captura (guardando os originais em backup
   fora do repo).
2. Abre o launcher e o cliente A, seleciona grupo WYD/canal 1, faz login, le e
   digita o PIN, espera `event=pin result=ok`, seleciona o slot 0 (modelo em
   `654,404`), clica `Conectar`, registra `result=em_cena` de A e marca
   `credencial-enviada`, `handshake_end`, `resposta` e `cena-carregada`.
3. Repete para o cliente B no canal 2, selecionando o slot 1 (modelo em
   `485,404`), e valida a entrada bilateral (`VIS-01`).
4. Passo (`VIS-02`): a automacao clica no cliente A (ate duas tentativas) e
   confere `result=passo` e `result=visibilidade`; se o cliente nao gerar
   `Action`, o script pede ao operador: de um passo curto com A, dentro da vista
   de B, e pressione Enter. O log e conferido nos dois caminhos (automatico ou
   operador).
5. Travessia de vista (`VIS-03`/`VIS-04`): a automacao tenta cliques em lista
   de pontos para A sair da vista de B (mais de 16 tiles em x ou y) e voltar. Se
   o cliente bloquear o movimento, nao gerar `result=passo` ou nao houver delta
   em 24 cliques, o script pede ao operador para andar com A e pressionar Enter.
   O log e conferido nos dois sentidos.
6. Teleporte (`VIS-05`/`VIS-06`):
   - antes de `VIS-05`, a automacao move B com cliques para perto do portal de
     Armia (ex.: `(2106,2098)`), dentro da vista de A;
   - a automacao navega A com cliques ate o portal de Armia `(2116,2100)`
     (aceito `2116..2119`, `2100..2103`), clica no portal para abrir o dialogo,
     detecta o modal pelo botao `Confirmar` e clica `Confirmar` em `(338,370)`;
   - apos o teleporte para Noatum `(1044,1724)` (aceito `1044..1047`,
     `1724..1727`), a automacao clica no portal de Noatum e em `Confirmar` para
     voltar a Armia;
   - se a navegacao ou o dialogo nao forem detectados, o script pede ao operador
     para levar A ao portal e pressionar Enter; o log e conferido nos dois
     caminhos.
7. Logout (`VIS-07`): o script envia `stop` limpo para a captura A, fecha somente
   o cliente/launcher A, aguarda `result=visibilidade_saida` de A com B ainda
   conectado e encerra a captura A; depois encerra B e valida as duas capturas e
   a restauracao. O prompt de operador do logout retorna EOF em segundo plano,
   entao a execucao segue automaticamente.

Durante a execucao, erros inesperados, Ctrl+C ou fim anormal acionam a
recuperacao das duas sessoes pelo `executar.sh` (`visibilidade/recuperar-visibilidade.ps1`),
que le o estado em
`%LOCALAPPDATA%\WYD\automacoes\logs\visibilidade-ativa.json`, poe os clientes
originais de volta e limpa os processos. Recuperacao manual:

```bash
MSYS_NO_PATHCONV=1 wsl.exe -e bash /home/lucas/repositorios/wyd/wyd-client/automacoes/client/executar.sh visibilidade/recuperar-visibilidade.ps1
```

## Saidas e codigos

- Evidencias fora do repositorio:
  `%LOCALAPPDATA%\WYD\automacoes\evidencias\visibilidade-dois-clientes-<data-hora>\`
  com `cliente-a/`, `cliente-b/`, `relatorio.md`, `resumo.json` e
  `log-canal-visibilidade.txt` (somente linhas `result=visibilidade...`,
  `result=passo`, `result=teleporte` e `result=em_cena`, sem senha/PIN).
- Sessoes: `%LOCALAPPDATA%\WYD\automacoes\sessoes\<sessao>-a` e `<sessao>-b`.
- Logs de execucao/recuperacao: `%LOCALAPPDATA%\WYD\automacoes\logs\`.
- Codigos de saida: `0` todas as validacoes, capturas e restauracao passaram;
  `1` alguma etapa (`PRE`, `VIS` ou `ERRO`) falhou; `2` as etapas passaram mas
  captura/restauracao/limpeza falhou.
- `CAP-01`/`CAP-02` so sao registrados para as sessoes que chegaram a iniciar;
  falha no pre-voo gera apenas a linha `ERRO` (ou `PRE-01` mais `ERRO` se a
  falha ocorrer depois dele). `ENC-01` so aparece quando o estado da execucao
  foi gravado.

## Recuperacao e revisao de 2026-12-23

O script reutiliza `comum/wyd-dois-clientes.ps1` para os helpers das duas sessoes e o
estado/recuperacao por `comum/wyd-comum.ps1::Invoke-WydRecuperacaoEstado` (o mesmo caminho
do Restart). Em interrupcao real com `SIGTERM` no meio do login/PIN dos dois clientes, a
recuperacao automatica do `executar.sh` encerrou clientes/ECAPs, fechou as capturas,
restaurou os dois diretorios aos hashes originais, removeu `visibilidade-ativa.json` e o
temporario; evidencia em
`%LOCALAPPDATA%\WYD\automacoes\evidencias\recuperacao-interrupcao-20261223-204124`. A
analise completa da automacao (incluindo PS1 x Python) esta em `automacao-analise.md` na
raiz do repositorio.

## Limites

- Depende do operador para posicionar os personagens nos portais, eventualmente
  para a travessia de vista e para clicar em Confirmar se a deteccao falhar.
- A recuperacao (no `finally` do script e no `recuperar-visibilidade.ps1`)
  encerra por nome qualquer `WYD`, `WYDLauncher`, `wyd-capture-endpoint` ou
  `wyd-captura` da maquina, nao so os dois clientes desta execucao.
- Se sobrar estado de execucao anterior em
  `%LOCALAPPDATA%\WYD\automacoes\logs\visibilidade-ativa.json`, o pre-voo
  recusa; rode `visibilidade/recuperar-visibilidade.ps1` (pelo `executar.sh`
  a recuperacao roda sozinha depois da falha do pre-voo).
- Nao valida troca de canal (`/srv`), sussurro, party, spawn pela ultima
  cidade, `ChangeCity` ou `Restart`; esses fluxos continuam nos seus proprios
  roteiros/decisoes.
- Nao executa CI, nao altera o cliente e nao faz commit/push. O texto do `.ps1`
  e ASCII puro para PowerShell 5.1 sem BOM.
