# Automacao do cliente WYD 7662 (Python)

Pacote `wyd-automacao` (`wyd_automacao`), criado na **F1** e ampliado nas **F2**, **F3**, **F4**,
**F5** e **F6** do plano aprovado em 2026-12-24:
[`planejamento-0.1.0/wyd-client/docs/planos/migracao-automacao-python.md`](../../../planejamento-0.1.0/wyd-client/docs/planos/migracao-automacao-python.md).

**Estado:** F1–F5 executadas (F3 com gate real de `SIGINT`/`SIGTERM`; F5 com adaptadores reais de
UI/OCR/launcher e gate real de login/recusas/OCR no Windows/cliente 7662). A **F6** foi
implementada em 2026-12-24: o comando `login fluxo` executa o fluxo de login de ponta a ponta em
Python (sessao de captura, launcher, UI/OCR, PIN, personagens), o observador `sombra observar`
gera evidencias passivas e o wrapper `client/executar.sh` cortou `login/fluxo-login.ps1` para o
executor Python por padrao (`WYD_AUTOMACAO_EXECUTOR=ps1` reativa o legado; `sombra` roda PS1 +
observador). Os demais fluxos continuam em `client/` (PS1) com sombra disponivel ate o corte
final; a remocao dos `.ps1` substituidos e a F7. Gate real da F6 em 2026-12-24: duas execucoes
consecutivas do fluxo Python e uma do rollback PS1 com criterios/evidencias iguais e hashes
originais; `testes-login.ps1 -Conjunto todos` em modo sombra (resultado na secao da F6).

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
  `/kill`, e `relay_sistema.py`: pidfile/parada locais no POSIX e via `wsl.exe` no Windows, igual
  ao legado.
- Topologia: `relay servir` roda no WSL e recusa o Windows (senao gravaria um pidfile local
  invisivel para o `wsl.exe`); `captura status`, `captura recuperar` e `relay status` rodam no
  Windows e consultam/param o relay pelo `wsl.exe` quando o pidfile esta no WSL
  (`/tmp/relay-restart.pid`, ou `--pidfile` convertido para caminho WSL).
- `tests/fixtures/relay-paridade-20261224.json`: vetores congelados do relay legado para paridade
  de quadros, `kill` e log; `tests/contrato/test_paridade_legado.py` confere tambem os hashes do
  cliente com `client/comum/wyd-comum.ps1` (legado intocado).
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
- `dominio/casos_login.py`: catalogo com os 56 IDs de `client/login/testes-login.ps1` (52 fixos e
  PIN-09/10 + TEC de `--troca-pin`), agrupados em `ui`, `recusas`, `pin` e `criacao`.
- `dominio/login.py` + `aplicacao/login.py`: `pin_deslocado` (`Get-WydPinDeslocado`),
  `enviar_credenciais` (espera 2 s por `status/proxying`, repete so o clique em `357,330` sem
  reenviar credenciais) e `trocar_pin` (Alterar nas tres telas + TEC, sempre restaurando o PIN
  original).
- `aplicacao/testes_login.py`: runner da suite sintetica (`PASS`/`FALHA`/`LIMITE`/`BLOQUEADO`/
  `NAO_EXECUTADO`) e simulacao equivalente de `simular-demora-proxying.ps1`.
- `portas/login.py`: `InterfaceLogin`, `ExecutorCasos` e `CenarioRetry`; `adaptadores/
  simulacao_login.py` e o duble de UI/OCR/log/relogio virtual (estado de tela, campos, dialogos,
  PIN, log do servidor, banco de personagens e parada) e `adaptadores/casos_login_simulados.py`
  executa as acoes de cada caso e deriva status/observacao das condicoes medidas, sem observacoes
  fixas por ID; nenhum cliente, ECAP ou `wyd-captura` real e chamado. O catalogo, o relatorio, os
  codigos de saida e o fluxo de PIN/troca foram preservados (52 casos base: 49 PASS, 2 LIMITE e
  1 NAO_EXECUTADO). O titulo do relatorio sintetico e o diretorio `testes-login-sim-*` deixam
  claro que nao e a suite real; os scripts `.ps1` seguem invocaveis.
- `tests/contrato/test_paridade_login.py` confere o catalogo contra os IDs e nome/esperado das
  chamadas estaticas lidas do `.ps1` legado; o JSON de `simular-demora` mantem as chaves do
  script legado (incluindo `Eventos`, sem `Status`).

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
  abertura do launcher com retry de clique a cada 7 s (25 s), espera da tela carregada (35 s),
  selecao de servidor e `Invoke-NavegarAteVis`.
- `tests/unidade/test_*_dominio.py`, `test_windows_adapters.py`, `test_launcher.py`,
  `test_ui_automacao.py`, `test_navegacao.py`, `test_leitura_ocr.py` e
  `tests/contrato/test_paridade_f5.py` cobrem a logica com dubles e conferem glifos, regioes,
  coordenadas/areas e pontos de navegacao com os `.ps1` legado.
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
  `finalizar_inicio`; `adaptadores/config/credenciais.py` (ambiente ou `.env` via `wsl.exe`, sem
  imprimir valores), `adaptadores/config/wsl.py`, `adaptadores/log_servidor.py` e defaults de
  cliente/captura em `adaptadores/config/ambiente.py`.
- `aplicacao/sessao_captura.py` (`garantir_backup`, `preparar_sessao`, `fechar_cliente`,
  `parar_sessao`), `aplicacao/fluxo_login.py` (porte de `fluxo-login.ps1` com etapas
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
- Wrapper `client/executar.sh`: `WYD_AUTOMACAO_EXECUTOR` = `ps1` | `python` | `sombra`;
  `login/fluxo-login.ps1` usa `python` por padrao (demais scripts seguem `ps1`), `ps1` reativa o
  legado (rollback) e `sombra` inicia/para o observador com `WYD_AUTOMACAO_PYTHON`; o modo Python
  exige `WYD_AUTOMACAO_PYTHON` (python.exe com o extra `windows`), converte
  `-CaptureRoot`/`-EvidenciasDir` para Windows e recusa `-Usuario`/`-Senha`/`-Pin` em argv.
- Testes: `tests/unidade/test_sessao_captura.py`, `test_fluxo_login.py`, `test_sombra.py`,
  `test_adaptadores_f6.py`, `test_cli.py`/`test_cli_login.py` e
  `tests/contrato/test_paridade_f6.py` (chaves do resumo, evidencias/marcas/mensagens do legado,
  corte/rollback do wrapper e observador sem `Entrada`/clique).
- Gate real no Windows/cliente 7662 (2026-12-24, evidencia em
  `%LOCALAPPDATA%\WYD\automacoes\evidencias\gate-f6-20261224-121544-revisao`):
  - duas execucoes consecutivas `login/fluxo-login.ps1 -Ate personagens` pelo executor Python
    (`f6-20261224-121544-1`/`-2`): `ok=true`, `etapa=personagens`, `captura_completa=true`,
    `motivo=stop`, `verify=0`, `restore=0`, `cliente_restaurado=true`,
    `arquivos_originais=true`, `processos_limpos=true`, hashes originais restaurados e o mesmo
    conjunto de 8 PNGs + `resumo.json`; `ficha` com `Completa=true`, `ClientChanged=false` e os
    mesmos `Registros=13`, `BytesC2S=164`, `BytesS2C=2020` (o `ShaBruto` varia por ser o hash do
    bruto da sessao);
  - rollback `WYD_AUTOMACAO_EXECUTOR=ps1` (`fluxo-login-20261224-121834`) com os mesmos
    criterios/evidencias; `COMPARACAO_OK True` em `comparacao.json`;
  - `testes-login.ps1 -Conjunto todos` em modo sombra (`testes-login-20261224-122158`):
    `total=52 PASS=40 FALHA=7 LIMITE=4 BLOQUEADO=0 NAO_EXECUTADO=1`, `EXIT=1`; as 7 falhas
    (`SEL-01`, `CHAR-01`, `CHAR-03`, `MUNDO-01`, `PIN-07B`, `CRI-04`, `CRI-05`) sao de criterio de
    OCR/UI/criacao, sem falha de processo (todas as sessoes `TEC` passaram com processos limpos e
    arquivos originais). O observador (`sombra-20261224-122155`) terminou com `ok=true`, 166
    ciclos, 155 eventos, 60 PNGs, hashes originais e 0 processos; a revisao esta em
    `%LOCALAPPDATA%\WYD\automacoes\evidencias\gate-f6-20261224-121544-revisao`.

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

Direto com `uv`:

```bash
cd wyd-client/automacoes
uv sync --frozen
uv run wyd-automacao diagnostico
uv run wyd-automacao diagnostico --json
# no Windows (estado/processos); o relay e controlado via wsl.exe
uv run wyd-automacao captura status --json
uv run wyd-automacao captura recuperar --fluxo restart
uv run wyd-automacao relay status --json
# no WSL: servidor do relay
uv run wyd-automacao relay servir --listen-port 18290 --peer-port 18282 --ctl-port 18291
# F4: suite sintetica de login e retry (dubles; nenhum cliente real)
uv run wyd-automacao login testar --conjunto todos
uv run wyd-automacao login testar --conjunto pin --troca-pin --json
uv run wyd-automacao login simular-demora
# F6 (Windows): fluxo real de login em Python e observador passivo
uv run wyd-automacao login fluxo --ate personagens --client-dir D:\wyd-client\client
uv run wyd-automacao sombra observar --client-dir D:\wyd-client\client --json
```

Corte, rollback e sombra pelo wrapper (WSL; `WYD_AUTOMACAO_PYTHON` = python.exe do Windows com o
extra `windows`, em caminho WSL):

```bash
# login/fluxo-login.ps1 usa o executor Python por padrao
WYD_AUTOMACAO_PYTHON=/mnt/c/.../.venv/Scripts/python.exe \
  bash wyd-client/automacoes/client/executar.sh login/fluxo-login.ps1 -Ate personagens
# rollback: reativa o PS1 legado
WYD_AUTOMACAO_EXECUTOR=ps1 \
  bash wyd-client/automacoes/client/executar.sh login/fluxo-login.ps1 -Ate personagens
# sombra: roda o PS1 e um observador Python passivo
WYD_AUTOMACAO_EXECUTOR=sombra WYD_AUTOMACAO_PYTHON=/mnt/c/.../.venv/Scripts/python.exe \
  bash wyd-client/automacoes/client/executar.sh login/testes-login.ps1 -Conjunto todos
```

Saidas e evidencias da automacao continuam fora do repositorio, em
`%LOCALAPPDATA%\WYD\automacoes\`; logs usam JSONL e redacao de segredos (`senha`, `pin`, `token`,
`password`, etc.).
