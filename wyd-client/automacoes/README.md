# Automacao do cliente WYD 7662 (Python)

Pacote `wyd-automacao` (`wyd_automacao`), criado na **F1** e ampliado nas **F2**, **F3**, **F4**,
**F5** e **F6** do plano aprovado em 2026-12-24:
[`planejamento-0.1.0/wyd-client/docs/planos/migracao-automacao-python.md`](../../../planejamento-0.1.0/wyd-client/docs/planos/migracao-automacao-python.md).

**Estado:** F1-F6 executadas e **F7 (aposentadoria do legado) executada em 2026-12-24**: nao ha
mais script `.ps1`, `executar.sh` ou `relay_restart.py` em `wyd-client/automacoes/`; pasta `client/`
removida. Toda a automacao do cliente e feita pelos comandos Typer do pacote `wyd-automacao`
(`login fluxo`, `login testar`, `login simular-suite`, `login simular-demora`, `restart validar`,
`visibilidade validar`, `relay servir|status`, `captura status|recuperar`, `guarda vigiar`,
`sombra observar`, `diagnostico`), empacotavel como wheel (`uv build`) e instalavel no Windows
(`uv tool install dist/wyd_automacao-0.1.0-py3-none-any.whl` ou `pipx install`). O login real, a
recuperacao/relay, o restart e a visibilidade foram validados no Windows/cliente 7662 com o
legado ainda presente (secoes F3/F5/F6). O gate real da F7 em 2026-12-24
(`%LOCALAPPDATA%\WYD\automacoes\evidencias\gate-f7-20261224-200218`) validou banco e guarda e
expos 7 falhas de criterio na suite real (`login testar`: 40 PASS, 7 FALHA, 4 LIMITE,
1 NAO_EXECUTADO). Apos as correcoes de ambiente do ECAP, OCR/retry de botoes e selecao/login e
coordenada/retry do botao Criar, a nova rodada real em 2026-12-25
(`%LOCALAPPDATA%\WYD\automacoes\evidencias\gate-f7-20261225-010700`) fechou `login testar` com
47 PASS, 0 FALHA, 4 LIMITE, 1 NAO_EXECUTADO, `banco=true` e exit 0 (`SEL-01`, `SEL-03`,
`CHAR-04`, `PIN-08`, `CRI-04`, `CRI-05` e `CRI-TEC` passaram). O health `/ready` passou a
aceitar `{"pronto": true}` e a nova rodada real em 2026-12-25
(`%LOCALAPPDATA%\WYD\automacoes\evidencias\gate-f7-restart-visib-20261225-015800`) fechou
`restart validar` 10/10 (exit 0, 65,7 s), `visibilidade validar` 12/12 (exit 0, 163,3 s,
VIS-01..VIS-08, CAP-01/02 e ENC-01) e `captura recuperar --fluxo restart` com
`relay_parado=true`, 0 processos e hashes originais; o `relay servir` pelo wheel instalado subiu
com `relay status` `ok=true/vivo=true` e recusou duplicado com exit 1. O wheel reconstruido apos
a revisao de olhos frescos (SHA-256 `0bcac162d1235bd72d441c2710f2dd4620ba5a958d8aed72c4d3851ed533cecd`)
repetiu `login testar --conjunto todos` real em 2026-12-25
(`%LOCALAPPDATA%\WYD\automacoes\evidencias\gate-f7-login-pos-revisao-20261225-122036`):
47 PASS, 0 FALHA, 4 LIMITE, 1 NAO_EXECUTADO, `banco=true` e exit 0, com `SEL-01`, `SEL-03`,
`CHAR-04`, `PIN-08`, `CRI-04`, `CRI-05` e `CRI-TEC` PASS. Com o mesmo wheel novo, a rodada
real de 2026-12-25 (`%LOCALAPPDATA%\WYD\automacoes\evidencias\gate-f7-restart-visib-pos-revisao-20261225-125629`)
repetiu `restart validar` (10/10, exit 0, 64,2 s), `visibilidade validar` (12/12, exit 0,
215,4 s na segunda tentativa; a primeira falhou `VIS-05` e ficou preservada) e
`captura recuperar --fluxo restart` (`relay_parado=true`, 0 processos, hashes originais),
com o relay reiniciado pelo wheel ao final. A tabela de palavras vai
empacotada no wheel (`adaptadores/gerado/palavras.rs`) com busca no repositorio e override
`WYD_PALAVRAS_RS`. Testes de contrato usam fixtures congeladas
(`tests/fixtures/legado-paridade-*.json`) em vez dos scripts removidos.

## Dominio extraido na F2

- `dominio/estado.py`: `EstadoExecucao` (`restart-ativa.json`/`visibilidade-ativa.json`),
  `EstadoCli` (`cli-state.json`) e o `EstadoAtivo` da F1.
- `dominio/ficha.py`: `FichaCaptura` e `ler_ficha` com paridade com `Get-WydFicha` do PowerShell.
- `dominio/log.py`: `RegistroLog` (`chave=valor`), fatiamento/resumo de log, predicados de
  login/PIN/recusa/visibilidade e eventos JSONL do ECAP.
- `dominio/manifesto.py`: `Manifesto` e `ArtefatoManifesto` com SHA-256, tamanho e caminhos
  relativos normalizados.
- `dominio/validacao.py`: validacoes puras de UTC e SHA-256.
- `tests/fixtures/`: recortes das sessoes/logs de 2026-12-21/23 sem segredo, bruto ou caminho de
  usuario (fichas, log do servidor, `events.jsonl`, estados ativos, `cli-state.json` e manifesto).

## Recuperacao e relay da F3

- `dominio/relay.py`: codec da `KEY_TABLE`, quadros do relay, `AttackOne`/`RemoveMob` do `/kill`,
  leitura de `Action` S2C e linhas de log; `dominio/originais.py`: hashes originais do cliente.
- `aplicacao/recuperacao.py` + `restauracao.py`: recuperam `*-ativa.json` como
  `Invoke-WydRecuperacaoEstado` (processos, ECAP por CLI/PID, restauracao de hashes, relay);
  `aplicacao/relay.py`: pidfile e parada do relay; `aplicacao/status.py`: leitura dos estados e
  pidfile via porta `ControleRelay`.
- `portas/` (`Arquivos`, `Processos`, `Relogio`, `Captura`, `ControleRelay`) e `adaptadores/`:
  arquivos com escrita atomica, processos POSIX/Windows, relogio UTC, `wyd-captura` via
  `subprocess` sem shell, trava de execucao por arquivo, servidor de relay asyncio com `/status` e
  `/kill`, e `relay_sistema.py`: pidfile/parada locais na plataforma (sem `wsl.exe`).
- Topologia (F7): `relay servir`, `relay status`, `captura status` e `captura recuperar` usam
  pidfile/processo locais no Windows (`%LOCALAPPDATA%\WYD\automacoes\logs\relay-restart.pid`) ou
  no WSL (`/tmp/relay-restart.pid`); o encaminhamento de portas do WSL mantem o canal real em
  `127.0.0.1`. A topologia antiga com parada do relay pelo `wsl.exe` foi removida nesta fase.
- `tests/fixtures/relay-paridade-20261224.json`: vetores congelados do relay legado para paridade
  de quadros, `kill` e log; `tests/fixtures/legado-paridade-hashes.json` guarda os hashes originais
  do legado conferidos por `tests/contrato/test_paridade_legado.py`.
- Gate real em 2026-12-24 (evidencia em
  `%LOCALAPPDATA%\WYD\automacoes\evidencias\gate-f3-python-20261224-082618`): relay real no WSL
  respondeu `/status` e saiu com `SIGINT`/`SIGTERM` (codigo 0, pidfile/portas removidos), com o
  pidfile lido pelo Python no Windows via `wsl.exe`; Restart com `SIGINT` e Visibilidade com
  `SIGTERM` sobre sessoes reais de captura/ECAP/clientes 7662 terminaram com `ok=true`, 0
  processos, relay parado quando aplicavel, estado removido e hashes originais restaurados; a
  segunda recuperacao concorrente foi bloqueada com codigo 3. O gate achou e corrigiu a corrida
  de parada do relay (~514 ms > espera fixa de 0,3 s), agora com sondagem de ate 4 s no script
  WSL e ate 10 tentativas de 0,3 s no caminho local; falha de parada preserva o pidfile nos dois
  caminhos, cobertos por testes com relay real e processo que ignora SIGTERM.

## Runner de login da F4

- `dominio/resultado.py` + `dominio/relatorio.py`: `ResultadoTeste` com os campos do legado
  (`Id`, `Nome`, `Esperado`, `Observado`, `Status`, `Evidencia`), resumo, codigos 0/1/3,
  `relatorio.md` e `resultados.json` no formato de `Write-WydRelatorio`/`ConvertTo-Json`.
- `dominio/casos_login.py`: catalogo com os 56 IDs congelados do legado (52 fixos e PIN-09/10 +
  TEC de `--troca-pin`), agrupados em `ui`, `recusas`, `pin` e `criacao`; os nomes/esperados estao
  em `tests/fixtures/legado-paridade-login.json`.
- `dominio/login.py` + `aplicacao/login.py`: `pin_deslocado` (`Get-WydPinDeslocado`),
  `enviar_credenciais` (espera 2 s por `status/proxying`, repete so o clique em `357,330` sem
  reenviar credenciais) e `trocar_pin` (Alterar nas tres telas + TEC, sempre restaurando o PIN
  original).
- `aplicacao/testes_login.py`: runner da suite sintetica (`PASS`/`FALHA`/`LIMITE`/`BLOQUEADO`/
  `NAO_EXECUTADO`) e simulacao equivalente do antigo `simular-demora-proxying.ps1`.
- `portas/login.py`: `InterfaceLogin`, `ExecutorCasos` e `CenarioRetry`; `adaptadores/
  simulacao_login.py` e o duble de UI/OCR/log/relogio virtual (estado de tela, campos, dialogos,
  PIN, log do servidor, banco de personagens e parada) e `adaptadores/casos_login_simulados.py`
  executa as acoes de cada caso e deriva status/observacao das condicoes medidas, sem observacoes
  fixas por ID; nenhum cliente, ECAP ou `wyd-captura` real e chamado. O catalogo, o relatorio, os
  codigos de saida e o fluxo de PIN/troca foram preservados (52 casos base: 49 PASS, 2 LIMITE e
  1 NAO_EXECUTADO). O titulo do relatorio sintetico e o diretorio `testes-login-sim-*` deixam
  claro que nao e a suite real; a suite real e `login testar` (`--simulado` usa estes dubles).
- `tests/contrato/test_paridade_login.py` confere o catalogo contra os IDs e nome/esperado das
  chamadas estaticas congeladas em `tests/fixtures/legado-paridade-login.json`; o JSON de
  `simular-demora` mantem as chaves do script legado (incluindo `Eventos`, sem `Status`).

## Adaptadores Windows da F5

- `dominio/coordenadas.py`, `ocr.py`, `pin_tela.py`, `tela.py` e `teleporte.py`: coordenadas da
  UI, normalizacao/similaridade/regioes de OCR, glifos do PIN e asteriscos, metricas de cena e
  leitura de posicao/teleporte, sem bibliotecas Windows.
- `portas/` (`Janela`, `Entrada`, `Ocr`, `Tela`, `Processos` com `iniciar`) e
  `adaptadores/windows/`: `janela.py` (pywin32), `entrada.py` (pywin32/SendKeys), `ocr_winrt.py`
  (Windows.Media.Ocr via PyWinRT), `tela_mss.py` (mss + Pillow) e `processo.py` (reutiliza
  `ProcessosSistema`); as bibliotecas Windows sao importadas so quando o adaptador real e usado.
- `aplicacao/ui.py`, `leitura_ocr.py`, `launcher.py` e `navegacao.py`: foco/clique/campos/login,
  envio do PIN pelo mapa lido, OCR multi-escala com evidencia, leitura do teclado do PIN,
  abertura do launcher com retry de clique a cada 7 s (25 s), fechamento do launcher quando o
  `WYD` abre, espera da tela carregada (35 s), selecao de servidor e `Invoke-NavegarAteVis`.
  A navegacao usa rota fixa e so liga o fallback de obstaculo depois de duas falhas seguidas sem
  passo; o passo lento acima de 2 s nao troca a rota deterministica.
- `tests/unidade/test_*_dominio.py`, `test_windows_adapters.py`, `test_launcher.py`,
  `test_ui_automacao.py`, `test_navegacao.py`, `test_leitura_ocr.py` e
  `tests/contrato/test_paridade_f5.py` cobrem a logica com dubles e conferem glifos, regioes,
  coordenadas/areas e pontos de navegacao com `tests/fixtures/legado-paridade-f5.json`.
- Gate real em 2026-12-24 no Windows/cliente 7662 (evidencia em
  `%LOCALAPPDATA%\WYD\automacoes\evidencias\gate-f5-20261224-1012`): PowerShell e Python
  passaram nos mesmos cenarios (login valido ate a selecao de personagens, recusa de conta e de
  senha), com OCR identico nos dois motores na mesma imagem, hashes originais restaurados e sem
  processos; o gate achou e corrigiu o extra `windows` (faltavam
  `winrt-Windows.Graphics.Imaging` e `winrt-Windows.Storage`).

## Sombra e corte da F6

- `dominio/sessao.py`; `portas/captura.py` (inicio/marca/parada/verify/restore),
  `portas/credenciais.py`, `portas/log_servidor.py` e `portas/arquivo.py` (`anexar_texto`,
  `garantir_diretorio`).
- `adaptadores/captura.py`: `start` em processo separado com espera de `ready` (20 s, logs em
  `%LOCALAPPDATA%\WYD\automacoes\logs`), `mark`, `stop`, `verify`, `restore` e
  `finalizar_inicio`; `adaptadores/config/credenciais.py` (ambiente ou `.env` via caminho UNC do
  WSL no Windows, sem imprimir valores), `adaptadores/config/wsl.py`, `adaptadores/log_servidor.py`
  e defaults de cliente/captura em `adaptadores/config/ambiente.py`.
- `aplicacao/sessao_captura.py` (`garantir_backup`, `preparar_sessao`, `fechar_cliente`,
  `parar_sessao`), `aplicacao/fluxo_login.py` (porte do antigo `fluxo-login.ps1` com etapas
  `selecao-servidor`/`login`/`pin`/`personagens`, evidencias `01-launcher`..
  `07-selecao-personagem`, `05-pin`, `05-recusa`, `06-pin-confirmado`, `erro-<etapa>`,
  `resumo.json` com as chaves do legado, verificacao de `result=aceito`/`event=pin result=ok` no
  log e codigos 0/1/2) e `aplicacao/sombra.py` (observador passivo: `eventos.jsonl`, PNGs da
  area do cliente quando a cena/PIN muda, OCR periodico, `resumo.json` com hashes/processos
  finais e parada por arquivo sentinela; nao recebe `Entrada` nem clica).
- CLI: `login fluxo` (`--ate`, `--sessao`, `--scenario`, `--client-dir`, `--capture-root`,
  `--evidencias-dir`, `--log-servidor`, `--sem-salvar-evidencias`, `--json`) e
  `sombra observar` (`--client-dir`, `--saida`, `--parada`, `--intervalo-s`, `--max-pngs`,
  `--timeout-s`, `--json`); ambos exigem Windows.
- Testes: `tests/unidade/test_sessao_captura.py`, `test_fluxo_login.py`, `test_sombra.py`,
  `test_adaptadores_f6.py`, `test_cli.py`/`test_cli_login.py` e
  `tests/contrato/test_paridade_f6.py` (chaves do resumo, evidencias/marcas/mensagens do legado,
  corte/rollback do wrapper e observador sem `Entrada`/clique).
- Gate real no Windows/cliente 7662 (2026-12-24, evidencia em
  `%LOCALAPPDATA%\WYD\automacoes\evidencias\gate-f6-20261224-121544-revisao`):
  - duas execucoes consecutivas do fluxo de login Python (`-Ate personagens`, antes do wrapper ser removido)
    (`f6-20261224-121544-1`/`-2`): `ok=true`, `etapa=personagens`, `captura_completa=true`,
    `motivo=stop`, `verify=0`, `restore=0`, `cliente_restaurado=true`,
    `arquivos_originais=true`, `processos_limpos=true`, hashes originais restaurados e o mesmo
    conjunto de 8 PNGs + `resumo.json`; `ficha` com `Completa=true`, `ClientChanged=false` e os
    mesmos `Registros=13`, `BytesC2S=164`, `BytesS2C=2020` (o `ShaBruto` varia por ser o hash do
    bruto da sessao);
  - rollback PS1 (`fluxo-login-20261224-121834`, antes da remocao do legado) com os mesmos
    criterios/evidencias; `COMPARACAO_OK True` em `comparacao.json`;
  - suite real em modo sombra (`testes-login-20261224-122158`, antes da remocao do legado):
    `total=52 PASS=40 FALHA=7 LIMITE=4 BLOQUEADO=0 NAO_EXECUTADO=1`, `EXIT=1`; as 7 falhas
    (`SEL-01`, `CHAR-01`, `CHAR-03`, `MUNDO-01`, `PIN-07B`, `CRI-04`, `CRI-05`) sao de criterio de
    OCR/UI/criacao, sem falha de processo (todas as sessoes `TEC` passaram com processos limpos e
    arquivos originais). O observador (`sombra-20261224-122155`) terminou com `ok=true`, 166
    ciclos, 155 eventos, 60 PNGs, hashes originais e 0 processos; a revisao esta em
    `%LOCALAPPDATA%\WYD\automacoes\evidencias\gate-f6-20261224-121544-revisao`.

## Infra local e fluxos reais

A regra de uso da infra local e das automacoes e normativa em `AGENTS.md` §8: o Compose/banco
local ja disponivel e a infra de teste, sem subir servidor/relay/base temporaria, e todo fluxo
real do cliente 7662 passa pelos comandos `wyd-automacao` deste pacote. Quando um fluxo ou um
endereco da infra local nao tiver suporte na automacao, o recurso entra aqui e e documentado; nao
se usa script avulso nem chamada manual de `WYDLauncher.exe` como contorno.

Enderecos da infra local na automacao (sem editar codigo nem rodar script avulso):

- `WYD_CAPTURE_HEALTH_URL` — health do `wyd-server` local (Compose dev: `http://127.0.0.1:7101/health`
  no WSL; no Windows use o IP alcancavel do WSL);
- `WYD_CAPTURE_LISTEN` — endereco de escuta do ECAP (padrao `127.0.0.1:8281`);
- `WYD_CAPTURE_PEER` — canal real de destino do ECAP (Compose dev: `127.0.0.1:8281` no WSL,
  ajustado para o IP do WSL quando o fluxo roda no Windows). O ECAP exige `peer` loopback; quando
  o host do `peer` e remoto, a automacao abre um tunel TCP efemero em `127.0.0.1` no proprio
  processo do fluxo e passa esse endereco ao ECAP, sem relay externo nem script avulso;
- `WYD_LAUNCHER_CANAIS_URL` — URL de `/api/canais` usada pelo launcher (padrao
  `http://127.0.0.1:3000/api/canais`);
- `WYD_LAUNCHER_SEM_CANAIS` — `1` repassado automaticamente pelo fluxo de captura ao launcher:
  nesse modo o launcher nao sincroniza `/api/canais` e preserva o `serverlist.bin`/`sn.bin`
  adaptados pelo ECAP (`wyd-captura start --adapter serverlist-7662`). Fora da captura a variavel
  nao e definida e o sync normal acontece na abertura e no Jogar.

O launcher nao gera `Config.bin` nem configuracao padrao: le e grava apenas o `Config.bin` do
cliente, e `serverlist.bin`/`sn.bin` sao sincronizados com `/api/canais` do portal local,
sobrescrevendo a lista quando divergir, exceto durante a captura ECAP (`WYD_LAUNCHER_SEM_CANAIS=1`).

O `login fluxo` real contra o Compose local foi validado em 2026-12-29
(`fluxo-login-20261229-172839`): `ok=true`, etapa `personagens`, `servidor_aceito=true`,
`servidor_accountsecure=true`, ficha completa (13 registros, `164 B` C2S/`2020 B` S2C),
`cliente_restaurado=true`, `arquivos_originais=true`, `processos_limpos=true`; o log do launcher
registrou `canais: sincronização preservada para a captura (WYD_LAUNCHER_SEM_CANAIS)` e o servidor
`event=pin result=ok account=teste01` e `event=login result=aceito account=teste01`. O ECAP exige
`peer` loopback; para peer remoto (IP do WSL) a automacao cria o tunel loopback efemero descrito
acima. A espera de `ready` do `start` tem padrao de 90 s para suportar a varredura de sessoes antigas.

`launcher validar --client-dir <pasta> --json` abre o `WYDLauncher.exe` pelo fluxo real, confere
`serverlist.bin` e `sn.bin` contra o JSON de `/api/canais` (com a mesma queda de loopback para o IP
do WSL que o launcher usa) e exige que o hash do `Config.bin` fique igual antes e depois. A
violacao de qualquer criterio retorna exit 1; a evidencia fica em
`%LOCALAPPDATA%\WYD\automacoes\evidencias\launcher-canais-*\resumo.json`.

## Decisoes aprovadas

- Arquitetura hexagonal + SOLID + DDD leve + diario JSONL; Python 3.14.11; Typer 0.29.5 pinado;
  Pydantic/pydantic-settings; structlog + Rich; anyio; pytest + Hypothesis + coverage.py;
  Ruff + mypy; alvos `py-*` no `Makefile`.
- Dependencias Windows (`pywin32`, `mss`, `Pillow`, `winrt-runtime`, `winrt-Windows.Media.Ocr`,
  `winrt-Windows.Graphics.Imaging`, `winrt-Windows.Storage`) ficam no extra `windows`, instalado
  so na maquina operadora.

## Comandos

```bash
make py-sync        # uv sync --frozen
make py-fmt         # ruff format --check
make py-lint        # ruff check
make py-typecheck   # mypy
make py-test        # pytest (unidade + contrato)
make py-cov         # coverage run -m pytest + piso 80% total e 90% dominio
make py-test-windows  # pytest completo no Windows (inclui testes de integracao)
```

**TMPDIR no WSL (testes Python):** o shell de login do WSL exporta
`TMPDIR=/mnt/d/wyd-build/tmp` (DrvFs); o capture do pytest cria arquivos temporarios no inicio e
fica lento ou falha nesse mount. No WSL/Linux, os alvos `make py-test`, `make py-test-windows` e
`make py-cov` trocam `TMPDIR` e `--basetemp` para `/var/tmp/wyd-pytest` (ext4, fora do DrvFs e do
repositorio) e removem o residuo ao final; no Windows os alvos mantem o `TEMP` padrao. Para
`uv run pytest` direto no WSL, defina `TMPDIR` e `--basetemp` fora do DrvFs e do repositorio, e
apague o diretorio depois:

```bash
TMPDIR=/var/tmp/wyd-pytest uv run pytest --basetemp=/var/tmp/wyd-pytest/basetemp
rm -rf /var/tmp/wyd-pytest
```

Direto com `uv` (ou com o comando instalado `wyd-automacao` apos `uv tool install`):

```bash
cd wyd-client/automacoes
uv sync --frozen
uv run wyd-automacao diagnostico
uv run wyd-automacao diagnostico --json
# estado/processos/relay (pidfile local; roda no Windows e no WSL)
uv run wyd-automacao captura status --json
uv run wyd-automacao captura recuperar --fluxo restart
uv run wyd-automacao captura recuperar --sessoes-pendentes
uv run wyd-automacao relay status --json
# servidor do relay em primeiro plano
uv run wyd-automacao relay servir --listen-port 18290 --peer-port 18282 --ctl-port 18291
# suite sintetica de login e retry (dubles; nenhum cliente real)
uv run wyd-automacao login simular-suite --conjunto todos
uv run wyd-automacao login simular-suite --conjunto pin --troca-pin --json
uv run wyd-automacao login simular-demora
# suite real de login no Windows (cliente 7662; --simulado usa dubles)
uv run wyd-automacao login testar --conjunto todos --client-dir D:\wyd-client\client
# fluxo real de login, observador passivo, restart e visibilidade (Windows/cliente 7662)
uv run wyd-automacao launcher validar --client-dir D:\wyd-client\client --json
uv run wyd-automacao login fluxo --ate personagens --client-dir D:\wyd-client\client
uv run wyd-automacao sombra observar --client-dir D:\wyd-client\client --json
uv run wyd-automacao restart validar --client-dir-a D:\wyd-client\client
# entrada esperada: posicao salva em Noatum 1060,1735 (diferente do ponto-base 1050,1706);
# ajuste com --posicao-salva-x/--posicao-salva-y conforme o seed do banco
# retorno esperado: cidade de nascimento 0 (Armia), spawn 2096,2096; last_city=4 legado e ignorado
uv run wyd-automacao visibilidade validar --client-dir-a D:\client-a --client-dir-b D:\client-b
uv run wyd-automacao guarda vigiar
```

Captura automatica no mundo (comandos do pacote, sem script avulso):

```bash
uv run wyd-automacao captura executar --scenario F-movimento --sessao <id> \
  --client-dir D:\wyd-client\client --capture-root D:\WYD\capture \
  --conta admin --slot 0 --log-servidor D:\WYD\logs\server-canal-1.log
```

Executa login, entrada no mundo, a acao do cenario, `handshake_end`, `stop`, `verify` e `restore` e grava
`capture.wydcap`/`ficha.md`/`resumo.json`. Cenarios com roteiro: `F-login` (use
`--credencial-invalida` para a recusa), `F-cena` (porta pelo portal), `F-movimento` (passos pela rota),
`F-habilidades`, `F-gm` (comandos GM `set`, `heal`, `notice`, `item`, `save` e `goto` com log e uma
tela por comando) e `F-guilda` (evidencia negativa). Endpoints por `WYD_CAPTURE_LISTEN`, `WYD_CAPTURE_PEER`,
`WYD_CAPTURE_HEALTH_URL`, `WYD_CAPTURE_RELAY_CTL` e `WYD_ENV_FILE` (arquivo `.env` acessivel ao processo
Windows). Em `F-gm-relogin`, `--relogin-entrada X,Y` define a posicao esperada na entrada (padrao
`2096,2096`); a restauracao final continua em nivel 400 e `(2096,2096)`. `F-habilidades` usa o relay
dev-only (`--peer 127.0.0.1:18290 --relay-ctl http://127.0.0.1:18291`) para abrir os 4 Skillmasters de
Armia e injetar `ApplyBonus` tipo 2 (sucesso e recusas).

Instalacao no Windows (wheel gerado com `uv build`):

```powershell
uv build
uv tool install dist\wyd_automacao-0.1.0-py3-none-any.whl
# ou: pipx install dist\wyd_automacao-0.1.0-py3-none-any.whl
wyd-automacao diagnostico
```

As dependencias de UI/OCR/relay (`pywin32`, `mss`, `Pillow`, `winrt-*`) ficam no extra `windows`:

```powershell
uv tool install "dist\wyd_automacao-0.1.0-py3-none-any.whl[windows]"
```

Saidas e evidencias da automacao continuam fora do repositorio, em
`%LOCALAPPDATA%\WYD\automacoes\`; logs usam JSONL e redacao de segredos (`senha`, `pin`, `token`,
`password`, etc.).
