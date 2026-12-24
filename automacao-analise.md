# Análise da automação do cliente — 2026-12-23 (revisada em 2026-12-24)

> Pergunta: "os scripts de automação do cliente estão corretos, recuperam uma execução interrompida, não duplicam lógica e devem continuar em PowerShell ou migrar para Python?"
> Público: operador da captura, QA do cliente 7662 e equipe do `wyd-client`
> Dono: equipe do `wyd-client` (scripts); operação é do operador local
> Base: `wyd-client/automacoes/client/**`, execução real de 2026-12-23, [`testes-analise.md`](testes-analise.md) e `planejamento-0.1.0/wyd-server/lacunas.md` §44
> Revisado em: 2026-12-24

**Estado:** revisão executada em 2026-12-23 e complementada em 2026-12-24 (F1 Python aprovada,
`Action.speed` B implementado; F2 do domínio Python, F3 de recuperação/relay e F4 do runner
sintético de login executadas; gate real de `SIGINT`/`SIGTERM` da F3 executado no Windows/cliente
7662 em 2026-12-24, com a UI Windows das fases F5/F6 ainda pendente). Marcadores: `V` =
visto/executado, `H` = hipótese/leitura sem execução, `P` = proposta. Nenhum CI foi alterado,
nenhum segredo foi lido ou impresso e nenhum commit/push foi feito nesta rodada.

## 1. Resumo executivo

- **O que existia:** 13 arquivos de automação em `wyd-client/automacoes/client/` (~6.040 linhas),
  misturando PowerShell 5.1 e Python 3 (relay dev-only do Restart).
- **Validado de verdade em 2026-12-23:** `login_com_dsn` com PIN passou com a conta semeada que tem
  PIN (`1 passed`), e a interrupção/recuperação foi exercitada com `SIGINT` no Restart e `SIGTERM`
  na visibilidade, com estado ativo. A recuperação limpou processos, capturas, estado, relay/pidfile,
  container e temporários, e restaurou os hashes originais de A e B.
- **Corrigido em 2026-12-23:** dois defeitos de recuperação (`recuperar()` do `executar.sh` testava
  caminho Windows no WSL; parada do relay com quoting/redirecionamento do PowerShell), consolidação
  de `validar-dois-clientes.ps1` sobre `comum/wyd-dois-clientes.ps1` (~1.080 linhas removidas),
  wrappers finos, remoção de prints/função morta e simplificação do teleporte.
- **Complementado em 2026-12-24:** investigação do `REC-01ERRO`, retry em `Open-WydJogo`, correção
  do `.vscode`, decisões de testes registradas, análise do `Action.speed` com implementação da
  opção B, plano Python aprovado, F1, F2 e F3 executadas em `wyd-client/automacoes/` (domínio de
  estado/ficha/log/manifesto, recuperação de `*-ativa.json`, trava por execução, relay com paridade
  de contrato, `captura status|recuperar`, `relay servir|status` e, na F4, runner sintético de
  login com catálogo de 56 IDs, relatório/códigos de saída/PIN-troca e retry de credenciais com
  dublês de UI/OCR/relógio; os casos sintéticos avaliam condições medidas de UI/OCR/log/estado
  no dublê, sem observações fixas por ID).
- **Gate F3 em Python (2026-12-24, `V`):** exercício real com Python 3.14.6 no Windows, cliente
  7662 (`D:\wyd-client\client` e `C:\WYD\cliente-b`), `wyd-captura.exe`, ECAP e relay real no
  WSL: Restart com `SIGINT` e Visibilidade com `SIGTERM` terminaram com `ok=true`, 0 processos,
  estado removido e hashes originais restaurados; o relay saiu com `SIGINT`/`SIGTERM` (código 0,
  pidfile/portas removidos) e o pidfile foi lido pelo Python do Windows via `wsl.exe`; a segunda
  recuperação concorrente devolveu código 3 (`bloqueado=execucao_em_andamento`). Evidência:
  `C:\Users\Canta\AppData\Local\WYD\automacoes\evidencias\gate-f3-python-20261224-082618`.
  O gate revelou e corrigiu uma corrida real: o relay Python leva ~514 ms para encerrar após
  `SIGTERM`, acima da espera fixa de 0,3 s; a parada agora sonda até 4 s no script WSL (passos de
  0,1 s) e até 10 tentativas de 0,3 s no caminho local, com testes usando relay real.
- **Limite principal:** a suíte de login completa não foi reexecutada com o cliente real nesta
  rodada (canal 1 ausente); UI/OCR continuam em PowerShell até as fases F5/F6 da migração.

## 2. Inventário medido (`V`, 2026-12-23)

- `client/comum/wyd-comum.ps1` (núcleo de janela, clique, teclado, OCR, launcher, captura e
  recuperação), `comum/wyd-dois-clientes.ps1` (fluxo de dois clientes A/B), `comum/wyd-guarda.ps1`,
  `comum/wyd-recuperar.ps1`.
- `login/fluxo-login.ps1`, `login/testes-login.ps1`, `login/simular-demora-proxying.ps1`.
- `restart/relay_restart.py` (Python 3.14, relay UDP/TCP com `/status` e pidfile),
  `restart/{validar,recuperar}-restart.ps1`; `visibilidade/{validar-dois-clientes,recuperar-visibilidade}.ps1`.
- `executar.sh` (wrapper WSL com pré-voo, recuperação de estado e trap de `INT`/`TERM`).
- READMEs em `client/`, `client/login/`, `client/restart/` e `client/visibilidade/`.
- Evidências e sessões sempre fora do repositório, em `%LOCALAPPDATA%\WYD\automacoes\`.

## 3. Revisão e correções de 2026-12-23

### 3.1 Duplicação e organização (`V` diff revisado)

- `visibilidade/validar-dois-clientes.ps1` reutiliza `comum/wyd-dois-clientes.ps1`; wrappers de
  recuperação chamam `Invoke-WydRecuperacaoEstado`; prints de depuração e função morta saíram.
- Regras de ASCII puro e parser PowerShell 5.1 foram conferidas nos scripts revisados.

### 3.2 Recuperação não rodava no WSL (`V`, corrigido)

`recuperar()` testava `[[ -f "$caminho_windows" ]]` dentro do WSL (sempre falso). Passou a testar o
caminho WSL e chamar o PowerShell com o caminho Windows; `INT`/`TERM` de Restart/visibilidade
acionam a recuperação automática.

### 3.3 Parada do relay na recuperação (`V`, corrigido)

`Invoke-WydRecuperacaoEstado` usava string com dupla interpretação de `$` e redirecionamento do
PowerShell, então não parava o relay. Passou a usar string literal e `sh -c`; falha de parada marca
`Ok=false` e preserva o estado. Prova isolada: `RECUPERACAO_RESTART ok=True
processos_restantes=0 relay_parado=True`, pidfile/estado removidos, relay morto, hashes preservados.

### 3.4 `relay_restart.py` (`V` leitura + execução indireta)

Relay HTTP/status e encaminhamento UDP/TCP; testado pelo exercício de interrupção e pela parada
isolada. Continua como processo separado; a migração para o pacote Python só ocorre na F3.

## 4. Exercício real de interrupção e recuperação (`V`)

- **Restart:** `SIGINT` no meio do fluxo, com `WYD`/`WYDLauncher`/ECAP/CLI vivos (`wrapper_rc=130`);
  recuperação encerrou processos, restaurou hashes, removeu `restart-ativa.json`, parou relay e
  fechou a captura (`Completa=false Motivo=stop`).
- **Visibilidade:** `SIGTERM` no meio do login/PIN (`wrapper_rc=143`); A/B voltaram aos hashes
  originais, sem processos/estado/relay/pidfile, sessões fechadas e temporários removidos.
- Evidência final:
  `C:\Users\Canta\AppData\Local\WYD\automacoes\evidencias\recuperacao-interrupcao-20261223-204124`
  (`restart-antes.txt`, `restart-verificacao.txt`, `visibilidade-antes.txt`,
  `visibilidade-verificacao.txt`, logs/rc dos wrappers e `servidor-ao-fim.log`).
- Evidência do e2e com PIN:
  `C:\Users\Canta\AppData\Local\WYD\automacoes\evidencias\e2e-login-pin-20261223-200208`.
- Validações de sintaxe/estrutura (`V`): `bash -n executar.sh`, `py_compile relay_restart.py`,
  parser PowerShell 5.1 `PS_ERRORS=0` em `comum`, `restart`, `visibilidade` e `login/testes-login.ps1`.

## 5. Achados e riscos remanescentes (`V` leitura; `H` impacto)

| ID | Achado | Impacto / recomendação | Estado |
|---|---|---|---|
| A-1 | Recuperação e `finally` encerram qualquer `WYD`/`WYDLauncher`/ECAP/CLI da máquina | Mitigação parcial na F3: trava `execucao.lock`, ECAP pelo PID do `cli-state.json` e relay pelo pidfile (local no WSL ou via `wsl.exe` no Windows); clientes/launcher ainda por nome no `*-ativa.json` legado (sem PIDs) | Mitigado parcialmente (F3) |
| A-2 | Posse do relay é mista entre wrapper e recuperação | Novo `relay servir` recusa PID vivo no pidfile, recusa rodar no Windows (exige WSL) e a recuperação para pelo pidfile; no Windows o pidfile/parada passam por `wsl.exe`, como `Invoke-WydRecuperacaoEstado`; gate 2026-12-24 validou parada com `SIGINT`/`SIGTERM` e corrigiu a espera curta (~514 ms reais); wrapper legado inalterado até o corte | Mitigado no Python F3 (gate real validado) |
| A-3 | Portas fixas (`8281`, `18282`, `18290`, `18291`) e pidfile fixo `/tmp/relay-restart.pid` | `relay servir` aceita `--listen-port`/`--peer-port`/`--ctl-port`/`--pidfile`; recuperação aceita `--pidfile`; wrapper legado inalterado | Mitigado no Python F3 |
| A-4 | `iniciar_relay_se_preciso` retorna 0 com PID vivo mas `/status` sem resposta | `relay status` devolve erro explícito quando `/status` não responde; wrapper legado inalterado | Mitigado no Python F3 |
| A-5 | Muitos `Start-Sleep` na UI/OCR | Trocar por espera por condição quando houver evento observável; manter no Windows real | Aberto (limitação) |
| A-6 | `.ps1` sem suíte automatizada | F1–F3 criaram domínio, logs, manifesto, recuperação, relay e testes Python com fixtures; F4 criou o runner sintético de login e a paridade do catálogo/relatório/PIN; F5–F6 migram UI/OCR reais com sombra | Em mitigação (F1–F4 feitas) |
| A-7 | `.ps1` exige ASCII puro e PowerShell 5.1 | Manter cuidado; `testes-login.ps1` tem 2 bytes UTF-8 pré-existentes (`Usuário`, linha 634) fora do escopo dos scripts alterados | Observado |
| A-8 | `recuperar()` e trap suprimem saída/erro no wrapper | Registrar log curto fora do repo com o rc da recuperação | Aberto (baixo) |
| A-9 | `executar.sh` só roda recuperação em saída não-zero para Restart/visibilidade | Confirmar cobertura em todos os fluxos | Aberto (verificar) |
| A-10 | Logs de captura/relay fora do repositório podem conter metadados | Não copiar `%TEMP%`/`/tmp` para o repo; limpar após exercício | Regra vigente |
| A-11 | `REC-01ERRO` de 2026-12-21 | Investigado em 2026-12-24: launcher não abriu `WYD` em 25 s; retry de clique/refoco a cada ~7 s em `Open-WydJogo`; não reexecutado no cliente real | Corrigido estaticamente |

## 6. PowerShell × Python e decisão do dono

| Critério | PowerShell 5.1 (atual) | Python 3 |
|---|---|---|
| UI Windows, teclado/mouse, janela e OCR | Nativo com .NET/Win32/WinRT; validado com o cliente 7662 | Precisa de pywin32/PyWinRT/mss/Pillow; instalação na máquina operadora |
| Processos, serviços, caminhos Windows | Direto e já usado | Direto, com cuidado de paths/encoding |
| JSON/estado, parsing de logs, pré-voo | Verboso, sem tipagem, pouco testável | Tipado e testável com pytest/Hypothesis |
| Rede/relay e HTTP | Limitado; o relay já é Python | asyncio/anyio/stdlib fortes |
| Testes unitários | Pester fora do repo/CI | pytest + coverage + mypy + Ruff |
| Custo de migração | Zero agora | Alto se big bang; incremental com sombra controla o risco |

**Decisão do dono (2026-12-23/24):** planejar completamente primeiro e pedir aprovação. O plano
[`planejamento-0.1.0/wyd-client/docs/planos/migracao-automacao-python.md`](planejamento-0.1.0/wyd-client/docs/planos/migracao-automacao-python.md)
foi aprovado (PY-1..PY-12) e a F1 foi executada: pacote `wyd-client/automacoes/` (distribuição
`wyd-automacao`), Typer 0.29.5, Python 3.14.11, Pydantic/pydantic-settings, structlog/Rich, anyio,
pytest/Hypothesis/coverage, Ruff/mypy, alvos `py-*`; UI Windows (pywin32/PyWinRT/mss/Pillow) fica
para F5. A execução oficial continua nos `.ps1` até F6 (sombra/corte por fluxo).

## 7. `REC-01ERRO` de 2026-12-21: causa e correção (2026-12-24)

- A sessão `recusa-conta-001025` abriu ECAP (`ready`/`adapted`), mas a ficha ficou
  `Completa=false Motivo=stop`, 0/0 bytes, só `capture_start`/`capture_stop`: o `WYD` não iniciou.
  `Start-Ctx` chamava `Start-WydLauncher`/`Open-WydJogo`, que focava o launcher, clicava em
  `447,309` uma vez e esperava `WYD` por 25 s; a iteração seguinte (`recusa-senha`) passou,
  indicando falha transitória de foco/clique na janela do launcher.
- **Correção:** `Open-WydJogo` mantém o teto de 25 s, mas repete foco/clique a cada ~7 s enquanto o
  `WYD` com janela não aparece; se o launcher sumir sem `WYD`, o erro continua explícito. Mensagem
  final preservada: `processo nao apareceu: WYD`.
- **Limite:** não reexecutado contra cliente/servidor reais nesta rodada (canal 1
  `127.0.0.1:17101`/CPSock `18281` ausente e `.env` não pode ser lido). Parser PowerShell 5.1:
  `PS_ERRORS=0`. Recomendação: rodar `testes-login.ps1 -Conjunto recusas` quando o ambiente
  local estiver ativo.

## 8. VS Code (`V` leitura dos quatro JSONC)

- `settings.json` citava `make py-cov` como existente; o alvo não existia (só `.PHONY`). O
  comentário foi corrigido e, na F1, `py-cov` passou a existir no `Makefile`.
- `tasks.json` tinha a task de PostgreSQL chamando `wyd-ops/scripts/ci/db-schema-local.sh`, arquivo
  ausente neste branch (removido em `6f0c0e4b`); a task foi removida. Comentários de `make help` e
  detalhe de `rust-build` foram corrigidos.
- `launch.json` sem caminho de binário morto; `extensions.json` coerente com o stack aprovado.
  Observações não bloqueantes: a task de e2e do portal lista nove scripts MJS (o portal tem também
  `fronteira`/`planejamento`); não há snippets/macros/atalhos customizados no `.vscode`.

## 9. Decisões e verificação final

- Decisões registradas: fixture central **A domínio + B padrão**, E2E **Playwright no portal +
  Rust nos demais**, propriedade **A primeiro depois B** (`estrategia-de-testes.md` §11); `wyd-ops`
  removido × workflows **só registrado como bloqueio**; `REC-01ERRO` investigado/corrigido;
  `Action.speed` B implementado (2026-12-24).
- **Verificado nesta rodada:** `pre-commit run --all-files` com 12 hooks `Passed`; `cargo fmt --all
  --check`; `git diff --check`; `make doc-build` (`No issues found`); parser PowerShell 5.1
  `PS_ERRORS=0`; F1 Python com `uv sync --frozen`, Ruff, mypy, 15 testes pytest e cobertura 95%;
  F2 Python com estado/ficha/log/manifesto, fixtures de 2026-12-21/23 e cobertura 100% no domínio;
  `cargo test -p wyd-server --lib` 356/356.
- **Não verificado:** suíte Rust completa/PG/e2e após a mudança de `Action.speed`; suíte de login
  completa com cliente real após o retry; adaptadores Windows Python (fases F5/F6); relay contra o
  cliente real após a correção de parada (validado isoladamente).
- **Infraestrutura fora do cliente:** o HEAD atual não contém arquivos de `wyd-ops` que os workflows
  ainda chamam (`pyproject.toml`, `tests/node`, scripts `ci/*.sh`, `deny.toml`, drill DR), removidos
  em `6f0c0e4b`; nada foi alterado por restrição de CI e o bloqueio ficou registrado em
  [`testes-analise.md`](testes-analise.md) §7.
