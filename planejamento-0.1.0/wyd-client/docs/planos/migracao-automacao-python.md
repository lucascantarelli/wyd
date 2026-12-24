# Migração da automação do cliente para Python — plano

> Pergunta: "como planejar a migração completa da automação Windows do `wyd-client` para Python, com bibliotecas atuais, arquitetura, CLI, testes, logs, evidências e expansão futura, sem quebrar o comportamento já validado?"
> Público: dono do produto, `wyd-client`, `wyd-ops` (quando o CI puder ser alterado) e operador da automação
> Dono: `wyd-client`; aprovação de caminho, dependências e fases pelo dono do produto
> Base: `automacao-analise.md` §2/§6; `testes-analise.md`; `wyd-client/automacoes/client/`; `escrever-codigo-python`; estrutura de pastas §2.4
> Revisado em: 2026-12-24

**Estado:** **aprovado; F1–F6 executadas, com gate real da F5 e da F6 no Windows/cliente 7662 (2026-12-24)** — o dono
aprovou o plano, a arquitetura e as decisões PY-1..PY-12 e iniciou a F1; o pacote
`wyd-client/automacoes/` (distribuição `wyd-automacao`) existe com esqueleto, CLI `diagnostico`,
domínio inicial, logs/redaction, testes, `uv.lock`, `.python-version` 3.14.11 e alvos `py-*` no
`Makefile`. A F2 extraiu para o domínio puro estado, ficha, parser de log/eventos JSONL e
manifesto, com fixtures de 2026-12-21/23 e cobertura 100% no domínio. A F3 portou para o pacote a
recuperação de `*-ativa.json` com restauração de hashes, a trava de execução, a parada/pidfile do
relay e os comandos `captura status|recuperar` e `relay servir|status`, com relay testado por
contrato contra vetores do legado; o gate real de `SIGINT`/`SIGTERM` no Windows/cliente 7662 foi
executado em 2026-12-24 (Restart com `SIGINT`, Visibilidade com `SIGTERM`, relay real,
`tasklist`/`taskkill` e `wsl.exe`), com restauração de hashes/sem processos e trava concorrente
(ver §15). A F4 portou o catálogo de 56 IDs de `testes-login.ps1`, o runner sintético com
relatório/códigos de saída/PIN-troca e o equivalente de `simular-demora-proxying` com dublês de
UI/OCR/relógio, sem adaptadores Windows reais. A F5 implementou os adaptadores reais de
UI/OCR/tela/processo/launcher atrás das portas e a navegação de teleporte; o gate real no
Windows/cliente 7662 foi executado em 2026-12-24 (login até a seleção de personagens, validações e
recusas, OCR/PIN/clique/foco/abertura, comparação com PowerShell no mesmo cenário) e corrigiu o
extra `windows`, que não trazia os módulos WinRT de imagem/arquivo (ver §17). A F6 implementou a
sombra e o corte do fluxo de login (`login fluxo` em Python, observador `sombra observar` e
wrapper `client/executar.sh` com `WYD_AUTOMACAO_EXECUTOR` = `ps1`/`python`/`sombra`; o
`login/fluxo-login.ps1` usa Python por padrão e `ps1` reativa o legado), com duas execuções
consecutivas reais comparadas ao rollback PS1 e a suíte completa em modo sombra (ver §18).
`Action.speed` (PY-12) foi implementado no `wyd-server` na mesma rodada. As versões foram
consultadas em 2026-12-24 (PyPI/GitHub) e estão fixadas em `uv.lock`; o login já é executado pelo
Python via wrapper e os demais fluxos seguem nos scripts `client/` até o corte final (F6/F7).

## 1. Contexto e objetivo

A automação atual do cliente vive em `wyd-client/automacoes/client/`: 15 arquivos (cerca de 5.700
linhas de `.ps1`, um `executar.sh`, um relay Python e quatro READMEs), com dois ambientes já em uso:
PowerShell 5.1 para Windows/UI/OCR/launcher e Python 3.14 (WSL) para o relay de restart. A revisão de
2026-12-23 corrigiu dois defeitos de recuperação, consolidou duplicações e provou o comportamento
com o cliente real (interrupção/recuperação e e2e com PIN). O que falta é testabilidade unitária,
tipagem, padronização de logs/evidências e base para as automações futuras do cliente.

**Objetivo:** migrar incrementalmente para Python a camada de estado, recuperação, pré-voo,
evidências, orquestração e testes, mantendo os adaptadores de UI Windows (launcher, clique, teclado,
janela, OCR e screenshot) atrás de portas, até que cada fluxo seja validado com o cliente 7662 real e
o `.ps1` correspondente possa ser aposentado.

**Fora do escopo desta proposta:** reescrever o protocolo/CPSock, o `ECAP` ou a CLI Rust
`wyd-captura` (`wyd-client/tools/`, decisão D4 de `LCLI-04`); alterar CI, workflows ou `wyd-ops`;
substituir os servidores ou o `wyd-sim`; criar serviço de produção, portal ou banco para a
automação; publicar artefatos do cliente.

## 2. Regra de fronteira e localização proposta

A regra de ouro (`AGENTS.md` §5.6; estrutura de pastas §2.4) exige que artefato executável nasça na
pasta real do projeto, na raiz, e que Python novo só nasça depois de decisão aprovada que fixe dono e
caminho. A decisão proposta é:

| Item | Proposta | Observação |
|---|---|---|
| Dono | `wyd-client` | A automação opera o cliente; não vira infraestrutura compartilhada de `wyd-ops` |
| Raiz do pacote | `wyd-client/automacoes/` | Fica ao lado de `client/`; o legado permanece intocado até a fase de corte |
| Distribuição | `wyd-automacao` | Segue o prefixo `wyd-*` dos outros artefatos; comando instalado `wyd-automacao` |
| Pacote de importação | `wyd_automacao` | `snake_case`, minúsculo, sem acento |
| Runtime de execução | Python 3.14.11 no Windows (operador) e WSL 3.14.10 (desenvolvimento) | `uv` gerencia versão/ambiente; ver §4 e §5 |
| Evidências | fora do repositório, em `%LOCALAPPDATA%\WYD\automacoes\` | Mantém o contrato atual; nada de bruto no git |
| Ferramenta de captura | continuar chamando `wyd-captura` (Rust) | A automação não reimplementa captura de protocolo |

`planejamento-0.1.0/` continua só com documentação; nenhum `.py`, `.sh`, manifesto ou lock entra lá.
A tabela §2.4 de `wyd-docs/docs/sistemas/wyd-ops/estrutura-de-pastas-e-modulos.md` deve ganhar a
linha do novo artefato na fase F1, com esta decisão registrada. Se o dono preferir outro caminho,
ele é decidido antes de qualquer código.

**Árvore proposta (F1):**

```text
wyd-client/automacoes/
├── pyproject.toml
├── uv.lock
├── .python-version
├── README.md
├── src/wyd_automacao/
│   ├── __init__.py
│   ├── __main__.py
│   ├── observabilidade.py
│   ├── cli/
│   │   ├── app.py
│   │   ├── login.py
│   │   ├── restart.py
│   │   ├── visibilidade.py
│   │   ├── captura.py
│   │   └── diagnostico.py
│   ├── dominio/
│   │   ├── sessao.py
│   │   ├── estado.py
│   │   ├── evidencia.py
│   │   ├── credenciais.py
│   │   ├── resultado.py
│   │   └── politica.py
│   ├── aplicacao/
│   │   ├── orquestracao.py
│   │   ├── recuperacao.py
│   │   ├── testes_login.py
│   │   ├── relatorio.py
│   │   └── pre_voo.py
│   ├── portas/
│   │   ├── janela.py
│   │   ├── entrada.py
│   │   ├── ocr.py
│   │   ├── tela.py
│   │   ├── processo.py
│   │   ├── relay.py
│   │   ├── relogio.py
│   │   ├── arquivo.py
│   │   └── evidencia.py
│   └── adaptadores/
│       ├── windows/
│       │   ├── janela.py
│       │   ├── entrada.py
│       │   ├── ocr_winrt.py
│       │   ├── tela_mss.py
│       │   └── processo.py
│       ├── wsl/
│       │   ├── ponte.py
│       │   └── relay.py
│       ├── evidencia/
│       │   ├── jsonl.py
│       │   ├── manifesto.py
│       │   └── markdown.py
│       └── config/
│           ├── ambiente.py
│           └── credenciais.py
├── tests/
│   ├── unidade/
│   ├── contrato/
│   ├── integracao/
│   ├── sistema/
│   └── fixtures/
└── scripts/              # entrada PowerShell fina durante a transição (sem regra duplicada)
```

Nomes: arquivos e módulos em `snake_case`; classes em `PascalCase`; constantes em `UPPER_SNAKE_CASE`;
comandos e alvos `make` em `kebab-case`; termos de domínio em português (`Sessao`, `Evidencia`,
`EstadoAtivo`, `Resultado`) para acompanhar os scripts, os logs e os documentos existentes.

## 3. Arquitetura e padrões de projeto

### 3.1 Clean Architecture / Hexagonal

- **Domínio** (`dominio/`): entidades e regras puras (transições de estado da sessão, validação de
  ficha, regra de retry, política de timeout, nomes/formatos de evidência). Sem Windows, rede,
  arquivo, relógio real ou ambiente.
- **Aplicação** (`aplicacao/`): casos de uso que orquestram portas (`PrepararSessao`, `RecuperarEstado`,
  `ExecutarConjuntoDeTestes`, `GerarRelatorio`, `ValidarPreVoo`). Não conhece `pywin32`, Typer nem
  detalhes de arquivo.
- **Portas** (`portas/`): `Protocol` pequenos e explícitos (`Janela`, `Entrada`, `Ocr`, `Tela`,
  `Processo`, `Relay`, `Relogio`, `Arquivo`, `Evidencia`). Dublês de teste implementam as mesmas
  portas.
- **Adaptadores** (`adaptadores/`): Windows (pywin32/PyWinRT/mss/Pillow), WSL (ponte e relay),
  arquivo/evidência e configuração/ambiente. O relógio real, o sleep e o subprocess vivem só aqui.
- **Composição** (`cli/` + `bootstrap`): Typer monta o grafo de dependências; comandos são finos e
  traduzem argumentos para casos de uso. A regra de importação (domínio/aplicação não importam
  adaptadores) deve ser guardada por teste de contrato, como já ocorre nos crates Rust.

### 3.2 SOLID, DDD e design patterns

| Padrão / princípio | Uso previsto | Limite para não virar sobreprojeto |
|---|---|---|
| SRP | Um arquivo por responsabilidade; módulos e testes com teto suave de 300 linhas (alinhado às guardas Rust) | Dividir por assunto antes de crescer; uma função pública clara |
| OCP/LSP | Novos adaptadores de OCR, entrada, relógio ou relay entram atrás da mesma porta | Dublês e adaptadores reais substituíveis sem `if platform` no caso de uso |
| ISP/DIP | Portas segregadas (`Entrada` não conhece `Evidencia`); aplicação depende de `Protocol` | Nenhum import de biblioteca Windows fora de `adaptadores/windows/` |
| Strategy | Estratégia de OCR/screenshot e de parada de relay | Uma estratégia padrão por máquina; escolha explícita na composição |
| Adapter / Repository / Unit of Work | Adaptadores de sistema operacional; repositório de estado/evidência com escrita atômica; `TransacaoDeLimpeza` garante restauração/limpeza mesmo em falha | Estado em JSON + evidência em arquivos; sem banco local |
| State machine | Ciclo `Preparando -> EmSessao -> Encerrando -> Recuperado/Falhou`, inspirado em `EstadoDaTela` do launcher | Transições inválidas são erro tipado, não `bool` solto |
| Command / Facade | Comandos Typer chamam fachadas da aplicação; `executar.sh`/wrapper legado é fachada fina | Comandos não implementam regra |
| Retry / timeout | Política declarativa com prazo total, tentativas e espera (launcher `REC-01ERRO`, relay, health) | Sem `sleep` fixo em domínio/teste; relógio injetado |
| DDD tático | Linguagem ubíqua em português; value objects para `Pin`, `Credencial`, `Hash`, `CaminhoDeSessao`, `EstadoAtivo` | Sem agregados artificiais; o domínio é a sessão de automação |

**CQRS e Event Sourcing:** não são justificados como arquitetura completa para uma CLI local de
operação (não há banco de leitura/escrita separado nem necessidade de reconstruir estado por replay
de eventos). Aplicamos apenas a separação de comandos e consultas nos casos de uso
(`executar`/`recuperar` × `status`/`diagnostico`) e um **diário append-only JSONL** de eventos de
execução/evidência (com `seq` monotonico e hash do arquivo), usado para auditoria e relatórios. O
estado ativo continua sendo um snapshot atômico (`*-ativa.json`); o diário não substitui o snapshot
nem serve de fonte de verdade do jogo.

**TDD e BDD:** TDD nas funções puras (transições, parse de estado/log, redaction, retry, manifesto);
BDD como cenários de aceite descritos em português nos testes de sistema (`Dado ... Quando ...
Então ...`) mapeando login/recusas/PIN/Restart/visibilidade/interrupção. Não adicionar `pytest-bdd`
sem decisão; os cenários ficam em `pytest` com nomes e marcadores claros.

### 3.3 Assíncrono, concorrência, timeout e cancelamento

- **CLI:** comandos Typer são síncronos na borda; trabalham com `anyio.run` quando houver I/O
  concorrente (relay, espera de processo, health) e usam `anyio.to_thread.run_sync` para chamadas
  Win32 bloqueantes, sem bloquear o laço.
- **Relay de restart:** permanece um processo separado; o caso de uso o inicia/para por porta e
  PID, com prazo e health `/status`. Migrar o relay para o pacote só na fase F3, mantendo o
  contrato HTTP/pidfile atual e teste de contrato antes do corte.
- **Timeout e retry:** todo wait tem prazo total e prazo por tentativa (`anyio.fail_after` ou
  `asyncio.timeout`); o retry de `Open-WydJogo` (25 s, reclicando após ~7 s sem `WYD`) vira política
  testável. Nada de `while True` sem prazo; cancelamento (`SIGINT`/`SIGTERM`) dispara a transação de
  limpeza (`finally` + estado preservado + código de saída 130/143).
- **Concorrência:** lock de execução por sessão (arquivo de lock) para impedir duas automações
  simultâneas na mesma máquina; PIDs das árvores iniciadas ficam no estado para que a recuperação
  encerre só o que a execução criou (corrige A-1/A-2/A-3 de `automacao-analise.md`).
- **Sem tarefas órfãs:** `TaskGroup`/`anyio` estruturado; subprocessos sempre aguardados e
  encerrados em `finally`; sem `create_task` solto.

## 4. Bibliotecas pesquisadas (2026-12-24)

Versões atuais consultadas; a escolha final é decisão do dono e será fixada em `uv.lock`.

| Necessidade | Bibliotecas atuais | Avaliação e recomendação (`P`) |
|---|---|---|
| Runtime / gestor | Python 3.14.11 ou 3.15.3; `uv` 0.14.0 | **Recomendar Python 3.14.11** (wheels para todas as libs, inclusive OCR alternativo); 3.15 só sem dependência ONNX. `uv` já existe no WSL; instalar runtime Windows via `uv python install` na máquina do operador |
| CLI | Typer 0.29.5; alternativa stdlib `argparse`/Click (base do Typer) | **Typer** com versão pinada (`~=0.29.5`): subcomandos, ajuda e testes com `typer.testing.CliRunner`; aceitar o custo de API 0.x |
| Validação/config | Pydantic 2.14.4; `pydantic-settings` 2.16.4; alternativa `dataclasses` + validação manual | **Pydantic 2 + pydantic-settings** para estado/ficha/ambiente, com `SecretStr`; domínio puro pode usar `dataclass(frozen=True)` |
| Logs | structlog 26.1.0; Rich 15.0.0; `logging` stdlib | **structlog** para JSONL estruturado + processador de redaction; **Rich** só na saída humana do terminal (nunca em arquivo de evidência) |
| OCR Windows | `winrt-Windows.Media.Ocr`, `winrt-Windows.Graphics.Imaging` e `winrt-Windows.Storage` `4!10.0.28000.3231` + `winrt-runtime` 4.2.1; RapidOCR 3.10.1 + onnxruntime 1.32.0 | **WinRT via PyWinRT** primeiro: mantém o motor Windows.Media.Ocr já usado pelo PowerShell e evita ONNX (o gate F5 mostrou que imagem/arquivo também precisam dos pacotes WinRT correspondentes); RapidOCR fica alternativa só se o OCR nativo não atender (e prende Python 3.14) |
| UI Windows | pywin32 312; PyWinAuto 0.6.9 (estável) / 1.0.0b1 (beta); `ctypes` stdlib | **pywin32** como base (janela, foco, clique, teclado, processo); PyWinAuto só se houver ganho claro e aceitação do risco de beta; `ctypes` para chamadas pontuais |
| Tela/imagem | mss 10.2.0; Pillow 13.0.0 | **mss + Pillow** para captura/recorte e leitura de layout do PIN; mantém coordenadas e dimensões validadas atuais |
| Testes | pytest 9.2.0; pytest-asyncio 1.5.0; anyio 4.16.0; Hypothesis 6.177.3; coverage.py 7.18.0 | **pytest + anyio** (plugin pytest já suportado) + **Hypothesis** nos parsers/redaction/retry + **coverage.py** direto (`coverage run -m pytest`), sem plugin extra |
| Qualidade | Ruff 0.17.8; mypy 2.5.0; Pyright 1.1.414 | **Ruff** (lint + format) e **mypy** em modo estrito; Pyright fica opcional para IDE, sem duplicar gate |

Sem dependência nova para HTTP/JSON/hash: `http.server`/`urllib`/`json`/`hashlib`/`pathlib` da
stdlib bastam para relay, cliente de controle e evidências. Dependência nova exige justificativa no
PR e entrada no lock.

## 5. Segurança, segredos e configuração

- O `.env` é lido apenas em memória por `adaptadores/config/ambiente.py`; valores nunca são
  impressos, gravados em evidência, incluídos em exceção ou passados por `argv` (evita exposição em
  lista de processos). Testes de redaction cobrem `senha`, `pin`, `token`, `password`, `secret`,
  `authorization`, `cookie` e nomes equivalentes.
- Credenciais de teste por parâmetro continuam apenas onde já existem; a recomendação é tornar
  interativos/ambiente o caminho padrão e marcar o parâmetro explícito como uso local de teste.
- O conteúdo de frames/pacotes não entra em log; logs registram apenas allowlist de campos
  (`event`, `result`, `session_id`, `slot`, `reason`, `count`, `duration_ms`, `code`). O teste de
  contrato varre logs gerados com credenciais sintéticas e reprova vazamento.
- Ações destrutivas (encerrar processos, restaurar arquivos) só ocorrem sobre PIDs/caminhos
  registrados no estado da execução; se o estado estiver ausente, a recuperação pede confirmação ou
  falha com diagnóstico, em vez de matar qualquer `WYD` da máquina.
- Evidências seguem a política atual: `%LOCALAPPDATA%\WYD\automacoes\evidencias\<timestamp>` e
  `sessoes\<sessao>`, com `ficha.md`, `resumo.json`, `resultados.json`, `relatorio.md`; escrita
  atômica (`tmp` + `rename`), permissões do usuário, retenção/limpeza explícita e hash dos artefatos
  no manifesto. Nada de bruto no repositório.

## 6. CLI, logs e evidências

**CLI Typer proposta** (nomes em `kebab-case`):

```text
wyd-automacao --json ...
  login fluxo [--ate selecao-servidor|login|pin|personagens] [--sessao ID]
  login testar [--conjunto todos|ui|recusas|pin|criacao] [--troca-pin]
  restart validar
  visibilidade validar
  captura status|recuperar
  diagnostico
  relay servir|status
```

Cada comando aceita `--json` para saída legível por máquina e devolve código de saída estável
(`0` sucesso, `1` falha de teste/regra, `2` uso inválido, `3` bloqueado/limite, `130` interrupção,
`143` término). O `executar.sh` atual continua aceitando os mesmos nomes de script durante a
transição e vira wrapper fino que chama `wyd-automacao` por fase.

**Pipeline de log/evidência:**

1. `structlog` em JSONL para arquivo e `--json`; Rich apenas para console humano.
2. `run_id` e `session_id` em todos os eventos; relógio UTC ISO-8601 com milissegundos.
3. Redaction antes de qualquer renderer/handler; lista de chaves proibidas testada por Hypothesis.
4. Eventos de domínio do diário append-only (`seq`, `event`, `timestamp`, `payload` permitido) e
   snapshot de estado atômico para recuperação.
5. `relatorio.md` e `resultados.json` gerados a partir dos objetos tipados, com hashes SHA-256,
   duração, contagem PASS/FALHA/LIMITE/BLOQUEADO/NAO_EXECUTADO e links para `capture.wydcap`/ficha.

## 7. Testes e automação da verificação

| Nível | O que cobre | Ferramenta e regra |
|---|---|---|
| Unidade | Domínio puro: transições, parser de estado/log, retry, manifesto, redaction, validação de `.env` sem segredo | pytest; Hypothesis onde houver entrada variada; sem rede/Windows/relógio real |
| Contrato | Portas e adaptadores com dublês; manifesto/ficha/relatório; paridade de códigos de saída e formato de evidência com os scripts atuais | pytest + fixtures congeladas; nenhuma chamada real a Win32 |
| Integração | Ponte WSL, arquivo/lock/estado atômico, relay em processo, health e shutdown | pytest + anyio; relógio falso; porta local |
| Sistema/aceite | Cenários BDD de login/recusas/PIN/Restart/visibilidade/interrupção | pytest com marcador `windows`; roda na máquina operadora |
| E2E real | Cliente 7662 + servidor local + `wyd-captura`, evidência/ficha/hash | rodada manual/guiada na máquina Windows, nunca em CI Linux; aceite igual ao de 2026-12-23 |

- TDD obrigatório para regras extraídas do PowerShell: primeiro um caso que reproduz o comportamento
  medido, depois a implementação.
- Sem `pytest.skip`/`xfail`/asserção enfraquecida para esconder falha; teste dependente de Windows
  usa marcador e é executado no Windows antes do corte da fase.
- Cobertura proposta: ≥90% em `dominio/` e `aplicacao/`; ≥80% no pacote agregado, com `coverage.py`
  medindo só `src/wyd_automacao` (sem `tests/`). O piso entra no Makefile; o gate de CI só é
  alterado quando o dono autorizar mudança de CI.
- Fixtures reais podem ser derivadas de sessões sintéticas, mas sem segredo, sem bruto de jogador e
  sem caminho absoluto da máquina; logs/fichas congelados guardam só campos permitidos.

**Alvos de Makefile propostos** (prefixo `py-`; o `py-cov` hoje em `.PHONY` sem alvo passa a existir):

| Alvo | Comando previsto |
|---|---|
| `py-sync` | `uv sync --directory wyd-client/automacoes --frozen` |
| `py-fmt` | `uv run --directory ... ruff format --check` (alvo `py-fmt-fix` separado se aprovado) |
| `py-lint` | `uv run --directory ... ruff check` |
| `py-typecheck` | `uv run --directory ... mypy src` |
| `py-test` | `uv run --directory ... pytest tests/unidade tests/contrato` |
| `py-test-windows` | executa também `tests/integracao tests/sistema` no Windows |
| `py-cov` | `uv run --directory ... coverage run -m pytest` + `coverage report`/`xml` |
| `py-test-e2e` | comando guiado de E2E real no Windows (fora do CI Linux) |

Nenhum alvo `make` será inventado antes de a implementação existir (`escrever-codigo-python`); este
quadro é a especificação a implementar na fase aprovada. O Makefile atual usa `cargo nextest`/`cargo
llvm-cov` e tem `.PHONY` sem alvo; a correção desses alvos é a decisão T-7 de `testes-analise.md` e
não é feita nesta rodada.

## 8. Fases da migração, gates e rollback

| Fase | Entrega | Gate de saída | Rollback |
|---|---|---|---|
| F0 — aprovação | Decisões de caminho, Python, CLI, libs e fases registradas | Resposta do dono às perguntas abertas; atualização da estrutura §2.4 | Nada muda na árvore |
| F1 — esqueleto | `pyproject.toml`, `uv.lock`, `.python-version`, pacote/CLI vazio, logging/redaction, README, testes de unidade; alvos `py-*` no Makefile | `uv sync` + `ruff` + `mypy` + `pytest` verdes no Linux/WSL; teste de importação de camadas | Remover pacote novo; legado intacto |
| F2 — domínio e evidência | Extração pura de estado, validação de ficha, parser de log/pré-voo, manifesto/relatório | Fixtures de logs/fichas reais de 2026-12-21/23 reproduzidas com paridade de saída; cobertura ≥90% no domínio | `client/` continua sendo a execução oficial |
| F3 — recuperação e relay | Recuperação de `*-ativa.json`, lock/PID por execução, parada de relay, `captura status/recuperar`; relay Python testado por contrato | Exercício real de `SIGINT`/`SIGTERM` com restauração de hashes/sem processos, igual a 2026-12-23; teste de concorrência/lock | Wrappers atuais permanecem; trocar por variável de ambiente em caso de falha |
| F4 — runner de testes | Porte da estrutura de `testes-login.ps1` (casos, relatório, códigos de saída, PIN/troca), dublês de UI/OCR/relógio | Suíte sintética PASS/FALHA/LIMITE/BLOQUEADO idêntica à atual; execução de `simular-demora-proxying` equivalente | Scripts PowerShell continuam invocáveis |
| F5 — adaptadores Windows | `janela`/`entrada`/`ocr_winrt`/`tela_mss`/`processo` com pywin32/PyWinRT/mss/Pillow; retry do launcher e navegação de teleporte | Prova em Windows real de leitura de tela/PIN/OCR, clique, foco e abertura do `WYD` em pelo menos login e recusas; comparação com PowerShell no mesmo cenário | Adaptador Windows antigo (PS1) mantido; feature flag para escolher executor |
| F6 — sombra e corte | Execução em sombra (Python gera evidência sem agir, ou age em conjunto com PS1) em login/recusas/PIN/criação/Restart/visibilidade; depois corte por fluxo | Duas execuções consecutivas com cliente real, mesmos hashes/evidências/critérios de aceite; rodada completa de `testes-login` sem falha de processo; READMEs atualizados | Reativar PS1/Wrapper; estado/evidências são compatíveis nos dois lados até o corte final |
| F7 — aposentadoria e expansão | Remover só o `.ps1` substituído após o gate; novos comandos futuros sobre as mesmas portas | Nenhuma referência órfã; revisão de documentação e guarda de importação; decisão de CI separada | Histórico Git preserva o legado |

O corte de cada fluxo é independente. Nenhum arquivo `.ps1` é removido antes de o fluxo equivalente
passar duas vezes no Windows real. Até F6, o comportamento validado de 2026-12-23 (interrupção,
recuperação, e2e de PIN e `REC-01ERRO`) é a linha de base de comparação.

## 9. Expansão futura prevista

- **Operação do cliente:** reset/limpeza de configuração, verificação de patch/hashes, diagnóstico
  de launcher e coleta de logs; comandos novos só com contrato e teste próprios.
- **Capturas guiadas:** orquestrar cenários do `programa-de-captura.md` (A2, B/C, F-*) chamando a
  CLI Rust `wyd-captura` e o ECAP, sem mover semântica de protocolo para a automação.
- **Testes de regressão visual/OCR:** catálogo de telas e regiões em fixture, com comparação
  determinística e relatório de diferença; nunca transformar OCR em fonte de verdade do protocolo.
- **Concorrência controlada:** dois clientes A/B com lock, portas e pidfiles parametrizados por
  execução; o exercício de visibilidade de 2026-12-23 é o caso base.
- **Relatórios:** agregação local de evidências por `run_id`; um painel/portal só entra por decisão
  de fronteira com `wyd-portal`/`wyd-ops`, nunca por dependência oculta da CLI.
- **Empacotamento:** instalação reproduzível via `uv`/`pipx` no Windows; instalador MSI/NSIS só com
  decisão do `wyd-launcher`/`wyd-ops`, fora deste plano.

## 10. Riscos e mitigação

| Risco | Impacto | Mitigação |
|---|---|---|
| Python/Windows ausente na máquina operadora (hoje só WSL 3.14.10) | Fases F5/F6 não executam | F1 instala runtime com `uv` e valida `python -c`/WinRT antes de portar UI; manter PS1 até prova |
| OCR PyWinRT divergir do OCR PowerShell | Leitura de PIN/mensagens muda | Manter o mesmo motor Windows.Media.Ocr, comparar saídas em Fixture e ter RapidOCR como fallback condicionado a Python 3.14 |
| pywin32/cliques/teclado dependem de foco e DPI | Instabilidade de UI como em `REC-01ERRO` | Porta `Entrada` com retry/prazos; teste real no Windows; logs de tentativa sem dados sensíveis |
| Typer 0.x e libs evoluírem | Quebra em atualização | Pin exato/faixa fechada e `uv.lock`; atualização só com decisão e teste |
| Reescrita duplicar regra entre PS1 e Python durante transição | Divergência silenciosa | Regra única no domínio; PS1 chama o Python ou vira adaptador; sombra comparando saídas antes do corte |
| Segredo vazar em log/exceção | Incidente de segurança | Redaction testada, `SecretStr`, allowlist de campos, revisão de diff e teste com credenciais sintéticas |
| Custo de manutenção/escopo crescer | Migração não terminar | Fases pequenas com gate e rollback; cada fase entrega um fluxo validado, sem big bang |
| Regra do repositório exige decisão aprovada para Python novo | Bloqueio de implementação | Esta proposta pede aprovação explícita e atualização da estrutura §2.4 antes de F1 |

## 11. Decisões aprovadas (2026-12-24)

As treze perguntas foram respondidas pelo dono em 2026-12-24; todas as opções recomendadas foram
aceitas e estão registradas aqui. `PY-1..PY-11` orientam F1–F7; `PY-12` foi cumprida no
`wyd-server` (`lacunas.md` §41.5).

| ID | Decisão | Escolha aprovada |
|---|---|---|
| PY-1 | Aprovar o plano e iniciar F1 | **A** — aprovar e implementar F1 (sem UI Windows nesta fase) |
| PY-2 | CLI | **A** — Typer 0.29.5 pinado |
| PY-3 | Runtime | **A** — Python 3.14.11 |
| PY-4 | Caminho/nome | **A** — `wyd-client/automacoes/`, distribuição `wyd-automacao`, pacote `wyd_automacao` |
| PY-5 | UI Windows | **A** — pywin32 + PyWinRT + mss/Pillow |
| PY-6 | OCR | **A** — Windows.Media.Ocr via PyWinRT |
| PY-7 | Logs e validação | **A** — structlog + Pydantic/pydantic-settings + Rich |
| PY-8 | Testes e cobertura | **A** — pytest + anyio + Hypothesis + coverage.py, piso 90%/80% |
| PY-9 | Makefile | **A** — `py-sync`, `py-fmt`, `py-lint`, `py-typecheck`, `py-test`, `py-cov`, `py-test-windows` |
| PY-10 | Estratégia de migração | **A** — incremental por fluxo, com sombra e rollback |
| PY-11 | Async | **A** — anyio como base + asyncio no relay |
| PY-12 | Action.speed (`wyd-server` §41.5) | **A** — implementar opção B (feito na revisão de 2026-12-24) |

## 12. Verificação da F1 (executada em 2026-12-24)

- `uv lock` + `uv sync --frozen` com `.python-version` 3.14.11: 39 pacotes resolvidos, ambiente criado.
- `uv run ruff format --check`, `uv run ruff check` e `uv run mypy`: verdes.
- `uv run coverage run -m pytest`: 15 testes verdes (13 de unidade + 2 de contrato); cobertura
  total 95% (domínio 100%), piso do `pyproject.toml` 80%.
- `make py-sync`, `make py-fmt`, `make py-lint`, `make py-typecheck`, `make py-test`, `make py-cov`:
  alvos criados no `Makefile`; execução registrada na resposta final.
- Nenhum adaptador Windows foi testado nesta fase; `tests/unidade` e `tests/contrato` rodam no
  Linux/WSL. O mesmo comando `py-test-windows` existe para o Windows.
- Estrutura §2.4 e README da automação atualizados; legado `client/` continua oficial até F6.

## 13. Verificação da F2 (executada em 2026-12-24)

- `dominio/estado.py`: `EstadoExecucao` para `restart-ativa.json`/`visibilidade-ativa.json`
  (campos e sessões A/B) e `EstadoCli` para `cli-state.json` (PID, peer, captura, hashes);
  `interpretar_estado_execucao` e `interpretar_estado_cli` validam JSON estrito.
- `dominio/ficha.py`: `ler_ficha` reproduz a precedência e os defaults de `Get-WydFicha` e
  expõe os campos da ficha gerada por `wyd-captura`; `sha_bruto_valido` confere o hash.
- `dominio/log.py`: `RegistroLog`, fatiamento/resumo (`Get-LinhasDesdeLog`, `Resumir-Linhas`),
  falhas de visibilidade, predicados de PIN/recusa/`em_cena`/`tolerado` e parser tolerante de
  `events.jsonl` (`ready`, `status/proxying`, `marked`, `closed`).
- `dominio/manifesto.py`: `Manifesto`/`ArtefatoManifesto` com SHA-256, tamanho, caminhos relativos
  normalizados, detecção de duplicados, conferência contra bytes e JSON determinístico.
- `tests/fixtures/`: fichas de `recusa-conta-001025`, `captura-cena-2026-12-21-17` e
  `restart-d4-152824`, logs do servidor de 2026-12-21/23, `events.jsonl`, estados ativos,
  `cli-state.json` e manifesto de 2026-12-23; sem segredo, bruto ou caminho de usuário.
- Verificação local (WSL, Python 3.14.11): `uv run ruff format --check`, `ruff check`, `mypy`
  verdes; `pytest tests/unidade tests/contrato` verde; cobertura do domínio **100%** (piso 90%) e
  total acima do piso de 80%; `make py-cov` passa a checar o piso do domínio. Legado `client/`
  não foi alterado; CI não foi alterado.
- **Não verificado:** adaptadores Windows (F5/F6) e execução no cliente real continuam fora desta
  fase; os fixtures são recortes derivados dos registros de 2026-12-21/23, não brutos de captura.
- **Revisão de olhos frescos (2026-12-24):** mensagem do `diagnostico` atualizada para a F2
  concluída, comentários de fase removidos dos alvos `py-*` do `Makefile` e constante tautológica
  retirada do teste de camadas; `ruff`, `mypy`, 76 testes e cobertura 100% do domínio verdes.
- **Revisão de olhos frescos da F2 (2026-12-24):** parser de estado, manifesto e `events.jsonl`
  aceita o BOM UTF-8 que `Set-Content -Encoding UTF8` do PowerShell 5.1 grava; `tem_recusa` aceita
  `result=recusado` sem motivo, como em `fluxo-login.ps1`; o manifesto ordena artefatos na
  validação para manter o JSON determinístico; testes cobrem a ficha com as seções extras geradas
  por `wyd-captura` (marcas e segunda leitura), a linha crua do servidor e o BOM. O manifesto de
  evidência é formato novo planejado (não há manifesto equivalente no legado). Verificação em WSL:
  `make py-fmt py-lint py-typecheck py-test py-cov` verde, 80 testes, cobertura 100% no domínio e
  99% no total; `client/` e `.github/` sem alteração.

## 14. Como a proposta completa será verificada

- `make doc-build` verde (link e âncora).
- Nenhum arquivo executável novo dentro de `planejamento-0.1.0/` e nenhuma alteração de CI.
- Aprovação registrada em 2026-12-24 (PY-1..PY-12); F1 executada e estrutura §2.4 e README da
  automação atualizados.
- A partir de F2: cada fase atualiza a seção de verificação correspondente e mantém legado +
  Python em sombra até o gate real no Windows.

## 15. Verificação da F3 (executada em 2026-12-24)

- `dominio/relay.py`: parser da `KEY_TABLE`, codec de quadros (cifra/decifra), montagem de
  `AttackOne` letal/`RemoveMob` 1, leitura de `Action` S2C e linhas de log do relay;
  `dominio/originais.py`: hashes originais do cliente e `estado_originais`;
  `dominio/recuperacao.py`: resultados tipados da recuperação.
- `portas/` (`Arquivos`, `Processos`, `Relogio`, `Captura`, `ControleRelay`) e `aplicacao/`:
  `restauracao.py` repõe `WYD.exe`/`serverlist.bin`/`sn.bin` com as fontes e retentativas do
  legado; `recuperacao.py` executa `Invoke-WydRecuperacaoEstado` (para WYD/launcher, fecha ECAP
  pela CLI/PID, restaura, para o relay e confere processos restantes); `relay.py` lê/escreve/remove
  pidfile e para o relay por PID; `status.py` lê os `*-ativa.json` e o pidfile sem alterar nada.
- `adaptadores/`: arquivos com escrita atômica e SHA-256, processos POSIX (`/proc`) e Windows
  (`tasklist`/`taskkill`), relógio UTC, CLI `wyd-captura` via `subprocess` sem shell, trava de
  execução (`flock`/`msvcrt`), servidor de relay asyncio com controle HTTP (`/status`, `/kill`,
  log e encerramento limpo) e `relay_sistema.py`: pidfile/parada locais no POSIX e via `wsl.exe`
  no Windows, como o legado (o relay roda no WSL e o cliente/processos no Windows).
- CLI: `wyd-automacao relay servir|status` (portas e pidfile parametrizáveis; recusa segundo relay
  vivo; remove pidfile no fim) e `wyd-automacao captura status|recuperar` (fluxos `restart`,
  `visibilidade` ou `todos`; trava `execucao.lock`; saída `--json`; códigos 0/1/3).
- Paridade: `tests/fixtures/relay-paridade-20261224.json` guarda vetores gerados do
  `client/restart/relay_restart.py` (tabela de chaves, quadros Restart/Action/kill e linhas de
  log); `tests/contrato/test_paridade_legado.py` confere os hashes com `client/comum/wyd-comum.ps1`
  sem alterar o legado. `tests/contrato/test_relay_contrato.py` exercita o servidor em porta local
  (proxy C2S/S2C, `/status`, `/kill`, logs, peer indisponível e parada); `tests/integracao/` cobre
  `relay servir` em subprocesso com pidfile e `SIGTERM`, processos reais e trava entre processos.
- Verificação local (WSL, Python 3.14.11): `make py-fmt py-lint py-typecheck py-test py-cov`
  verde, 145 testes em `unidade+contrato`, 150 no total; cobertura do domínio **100%** (piso 90%) e
  total **89%** (piso 80%). `client/` e `.github/` sem alteração; `git diff --check` verde.
- **Revisão de olhos frescos da F3 (2026-12-24):** conferência com `wyd-comum.ps1` e
  `relay_restart.py` fechou a paridade de pidfile/parada do relay no Windows: `captura status`,
  `captura recuperar --fluxo restart`, `relay status` e o `Recuperador` usam `wsl.exe` no Windows
  (via `ControleRelaySistema`), enquanto `relay servir` roda no WSL e recusa o Windows para não
  gravar pidfile local invisível ao `wsl.exe`; no POSIX o controle continua local. Saíram excessos sem equivalente legado (`--capture-root`/`--bin-dir` e as sobrescritas de
  `Recuperador.executar`), as classes duplicadas `SessaoStatus`/`RelayStatus`, o mapa duplicado de
  arquivos de estado e `Arquivos.criar_diretorio`; `PidfileRelay` virou objeto de domínio. Os
  scripts POSIX do adaptador WSL são exercitados no WSL contra processo real.
- **Gate real no Windows/cliente 7662 (2026-12-24, executado):** Python 3.14.6 no Windows
  (cópia temporária do pacote fora do repositório), `wyd-captura.exe`/`wyd-captura-endpoint.exe`
  (ECAP), cliente 7662 real (`D:\wyd-client\client` e `C:\WYD\cliente-b`) e relay real no WSL.
  - Relay: `relay servir` no WSL respondeu `/status`; `relay status` e `captura status` rodando no
    Python do Windows consultaram o pidfile via `wsl.exe` (PID e `vivo=true`); `SIGINT` e
    `SIGTERM` saíram com código 0 e removeram pidfile/portas; segunda instância recusou
    (`relay ja ativo`, código 1) e `relay servir` no Windows recusou com `exige_wsl` (código 1).
  - Restart/`SIGINT`: sessão real `gate-f3-restart-a2` (ECAP `127.0.0.1:8281`), `WYD`,
    `WYDLauncher`, relay real e `restart-ativa.json` ativos; o sinal disparou a recuperação no
    Python do Windows (`tasklist`/`taskkill`, `wyd-captura.exe stop`, `wsl.exe`): `ok=true`,
    `processos_restantes=0`, `relay_parado=true`, estado removido, ficha/captura fechadas e os
    três hashes originais restaurados.
  - Concorrência/lock: durante essa recuperação, uma segunda execução de
    `captura recuperar --fluxo restart` no Windows devolveu código 3
    (`bloqueado=execucao_em_andamento`).
  - Visibilidade/`SIGTERM`: duas sessões reais (`gate-f3-visib-a` em `127.0.0.1:8281` com
    `D:\wyd-client\client` e `gate-f3-visib-b` em `127.0.0.2:8281` com `C:\WYD\cliente-b`) e
    `visibilidade-ativa.json`; o sinal disparou a recuperação no Python do Windows: `ok=true`,
    A/B com `arquivos_originais=true`, 0 processos, portas 8281 livres, estado removido e os seis
    arquivos restaurados aos hashes originais.
  - **Falha real corrigida no gate:** o relay Python leva ~514 ms para encerrar após `SIGTERM`,
    acima da espera fixa de 0,3 s; na primeira tentativa a recuperação reportou
    `relay_parado=false` e preservou o estado, embora o relay tenha saído com código 0 logo
    depois. `SCRIPT_PARAR_RELAY` passou a sondar até 4 s (passos de 0,1 s) e `parar_relay` até 10
    tentativas de 0,3 s; falha de parada preserva o pidfile nos dois caminhos. Testes novos em
    `tests/unidade/test_relay_uso.py` e `tests/integracao/test_relay_processo.py` cobrem relay real
    lento e processo que ignora `SIGTERM` (retorna `falhou` e mantém o pidfile). Evidência:
    `C:\Users\Canta\AppData\Local\WYD\automacoes\evidencias\gate-f3-python-20261224-082618`
    (logs, recuperações `17-...`/`23-...`/`31-...`, concorrência `25-...`, verificações 26/33; a
    primeira tentativa falha ficou em `restart-logs`).
  - Verificação final após a correção (WSL, Python 3.14.11):
    `make py-fmt py-lint py-typecheck py-test py-cov doc-build` verde, 203 testes em
    `unidade+contrato`, 210 no total; cobertura do domínio **99%** e total **92%**;
    `client/` e `.github/` sem alteração.
- **Não verificado no gate:** não foi executado o fluxo completo de login/Restart/visibilidade
  contra servidor/canais reais; o gate cobriu a interrupção/recuperação sobre captura, ECAP,
  cliente e relay reais. Adaptadores Windows de UI/OCR seguem para F5/F6. Na recuperação de
  `*-ativa.json` legado, clientes/launcher ainda são encerrados por nome porque esse formato não
  guarda PIDs; o ECAP sai por PID do `cli-state.json` e o relay pelo pidfile no WSL.

## 16. Verificação da F4 (executada em 2026-12-24)

- `dominio/resultado.py` + `dominio/relatorio.py`: `ResultadoTeste` com os campos do legado
  (`Id`, `Nome`, `Esperado`, `Observado`, `Status`, `Evidencia`), resumo com códigos 0/1/3,
  `relatorio.md` no formato de `Write-WydRelatorio` e `resultados.json` com as chaves PascalCase
  de `ConvertTo-Json`. `dominio/casos_login.py` reúne os 56 IDs de `testes-login.ps1` (52 fixos e
  PIN-09/10 + TEC de `--troca-pin`) nos conjuntos `ui` (19), `recusas` (8), `pin` (19/23) e
  `criacao` (6); `tests/contrato/test_paridade_login.py` compara o catálogo com os IDs e com
  nome/esperado das chamadas estáticas lidas do `.ps1` legado sem alterá-lo (incluindo o
  `UI-TEC` próprio do bloco UI).
- `dominio/login.py` + `aplicacao/login.py`: `pin_deslocado` (`Get-WydPinDeslocado`),
  `enviar_credenciais` (espera 2 s por `status/proxying` com polling de 100 ms e repete só o
  clique em `357,330`, marcando `login-clique-repetido`, sem reenviar credenciais) e `trocar_pin`
  (Alterar nas três telas, `change=0`/sem frame/`change=1`, espera de seleção com 4 s na troca e
  padrão 5 s como `Esperar-CharSelection`, TEC no fim e restauração obrigatória do PIN original em
  `finally`, inclusive quando a troca falha).
- `aplicacao/testes_login.py` + `portas/login.py` + `adaptadores/simulacao_login.py`: runner dos
  conjuntos, relatório/JSON, códigos de saída e simulação equivalente de `simular-demora-proxying`,
  com dublês de UI/OCR e relógio virtual; o relatório sintético usa título e diretório
  `testes-login-sim-*` explícitos e nenhuma chamada a cliente, ECAP ou `wyd-captura` real.
- CLI: `wyd-automacao login testar [--conjunto ...] [--troca-pin] [--json]` (suíte sintética) e
  `wyd-automacao login simular-demora [--atraso-ms] [--atraso-controle-ms] [--json]`; os scripts
  `client/login/*.ps1` continuam invocáveis e não foram alterados.
- `adaptadores/casos_login_simulados.py` + `adaptadores/simulacao_login.py`: os casos sintéticos
  executam cliques, digitação, PIN e leituras contra o estado do dublê (tela, campos, diálogos,
  layout do PIN, log do servidor, banco de personagens e parada) e derivam status/observação das
  condições medidas, sem observações fixas por ID; falhas de OCR/UI/log/estado viram `FALHA`,
  `LIMITE` ou `NAO_EXECUTADO` conforme a condição, preservando catálogo, relatório, códigos de
  saída e fluxo de PIN/troca. Os TEC honram `MotivoEsperado`/`VerificarCompleta` do legado
  (`PIN-TEC` com `peer_eof`; `PIN-SEL-TEC` e `CRI-TEC` com `stop` + captura completa).
- Revisão dos roteiros sintéticos: `LOG-06`/`LOG-10` conferem o campo digitado, `PIN-03`/`SEL-03`
  conferem o fechamento do diálogo e `CRI-03` confere a volta à seleção de personagens; helpers de
  diálogo/painel e validação de mensagem foram simplificados e o OCR duplicado `painel_auto` saiu.
- Revisão de paridade da F4: o JSON de `simular-demora` voltou às 19 chaves do script legado
  (inclui `Eventos` e não inclui `Status`), os índices de eventos contam o `ready` inicial e a
  linha do cenário `controle` omite `clique=...` como no `.ps1`; removidos helper/coordenada/ramo
  de OCR sem uso.
- Verificação local (WSL, Python 3.14.11): `make py-fmt py-lint py-typecheck py-test py-cov
  doc-build` verde, 203 testes em `unidade+contrato`, 210 no total; cobertura do domínio **99%**
  (piso 90%) e total **92%** (piso 80%). `client/` e `.github/` sem alteração; `git diff --check`
  verde.
- **Não verificado (gate pendente):** adaptadores Windows de UI/OCR (`pywin32`/PyWinRT/mss/Pillow),
  execução em sombra/corte com o cliente 7662 real (F5/F6) e a suíte real `testes-login.ps1`
  reexecutada após o retry de `REC-01ERRO`.

## 17. Verificação da F5 (implementada e gate real executado em 2026-12-24)

- `dominio/coordenadas.py`, `ocr.py`, `pin_tela.py`, `tela.py`, `teleporte.py`: coordenadas da UI
  (fonte única também para os casos sintéticos), normalização/similaridade/regiões de OCR,
  leitura dos glifos do PIN e asteriscos, métricas de cena e posição/teleporte, sem bibliotecas
  Windows ou I/O.
- `portas/` (`Janela`, `Entrada`, `Ocr`, `Tela`, `Processos.iniciar`) e `adaptadores/windows/`:
  `janela.py` (pywin32), `entrada.py` (pywin32/SendKeys com os tempos do clique), `ocr_winrt.py`
  (Windows.Media.Ocr via PyWinRT assíncrono), `tela_mss.py` (mss + Pillow) e `processo.py`
  (reutiliza `ProcessosSistema`, com início sem shell); as bibliotecas Windows são importadas sob
  demanda e falham com mensagem explícita quando ausentes.
- `aplicacao/ui.py`, `leitura_ocr.py`, `launcher.py`, `navegacao.py`, `tempo.py`: foco/clique/campos
  e login, envio do PIN pelo mapa lido, OCR multi-escala com escolha por texto normalizado e
  evidência, leitura do teclado do PIN/asteriscos/cena, retry do launcher (clique a cada 7 s em
  25 s), espera de 35 s para sair da tela preta, seleção de servidor e navegação de teleporte com
  os mesmos pontos grossos/finos do legado.
- Testes em `tests/unidade/` e `tests/contrato/test_paridade_f5.py`: dublês de janela, entrada,
  tela, OCR, processos e relógio cobrem os fluxos e falhas; o contrato confere glifos do PIN,
  todas as 10 regiões de OCR, coordenadas/áreas de login/PIN, coordenadas do launcher/seleção e
  pontos de navegação lidos do `.ps1` sem alterá-lo; o teste de dependências do extra `windows`
  cobre os módulos WinRT exigidos pelo OCR.
- **Gate real no Windows/cliente 7662 (2026-12-24, executado):** Python 3.14.6 no Windows
  (cópia temporária do pacote), cliente `D:\wyd-client\client`, servidor local em
  `127.0.0.1:18281` e sessão de captura real; evidência em
  `%LOCALAPPDATA%\WYD\automacoes\evidencias\gate-f5-20261224-1012`. O roteiro legado
  `fluxo-login.ps1 -Ate pin` passou (`ok=true`, captura completa, `verify=0`, `restore=0`) e os
  cenários pareados PowerShell x Python passaram nos três casos:
  - **login válido**: launcher/WYD abertos (`800x600`, origem `3,26`), foco alterado de
    launcher para cliente, Login vazio exibiu `ID muito curto.`, Senha com 13 caracteres mostrou
    10 asteriscos, teclado PIN 2x5 lido por glifos (10 dígitos, 5+5, mapa nas 10 células), PIN
    confirmado saiu do teclado até a seleção de personagens e o servidor registrou
    `event=pin result=ok mode=conferido` e `event=login result=aceito`;
  - **recusa de conta inexistente**: lista de servidores lida por OCR, credenciais inválidas
    exibiram `Usuário ou senha incorretos.` e o servidor registrou `result=recusado
    reason=conta_inexistente`;
  - **recusa de senha incorreta**: mesma mensagem no cliente e no servidor
    `result=recusado reason=senha_incorreta`;
  - **paridade de OCR**: `OcrWinRt` e `Get-WydOcrLinhas` devolveram as mesmas linhas nos quatro
    PNGs de região comparados; as leituras ruidosas do cliente (`ID rnGito corto,`, por exemplo)
    continuam aceitas pela normalização/similaridade do legado, e não por igualdade literal;
  - **limpeza**: todas as sessões terminaram com `restore=0`, cliente restaurado, arquivos
    originais e 0 processos; os hashes de `WYD.exe`, `serverlist.bin` e `sn.bin` voltaram a
    `04c9…`, `d835…` e `6ab7…`, iguais aos originais. A completude da captura (`verify=3`) não
    foi critério deste gate de UI; marcas/fechamento da captura continuam no fluxo legado.
- **Falha real corrigida no gate:** a primeira execução do OCR no Windows falhou com
  `ModuleNotFoundError: winrt.windows.graphics`; o extra `windows` declarava só
  `winrt-runtime` e `winrt-Windows.Media.Ocr`. Foram adicionados
  `winrt-Windows.Graphics.Imaging` e `winrt-Windows.Storage` (com `Storage.Streams` transitivo)
  em `pyproject.toml`/`uv.lock`; uma venv Windows limpa com `.[windows]` instalou os três,
  reconheceu a imagem de teste e o `uv lock --check` passou. O teste de regressão confere esses
  nomes no extra.
- **Revisão de olhos frescos da F5 (2026-12-24):** a conferência com `wyd-comum.ps1` e
  `wyd-dois-clientes.ps1` confirmou o centro dos glifos do PIN (`round` do Python equivale ao
  `[int]` do PowerShell, que arredonda metade para par) e corrigiu a amostragem/quantização de
  `metricas_cena`/`diferenca_cena` para o mesmo arredondamento do legado (antes `//` truncava
  passos e cores); o prazo de 25 s do launcher passou a contar a partir do clique inicial e o
  contrato passou a conferir as 10 regiões de OCR e as coordenadas/áreas de login/PIN contra o
  legado. Saíram o helper `melhor_leitura` sem uso (a escolha da leitura fica só em
  `leitura_ocr.py`), o override vazio `ProcessosWindows.iniciar`, o teste de região duplicado e
  execuções antigas duplicadas da evidência do gate; o teste de regressão do extra `windows`
  ficou como comparação de conjunto.
- Verificação final (WSL, Python 3.14.11): `make py-fmt py-lint py-typecheck py-test py-cov
  doc-build` verde, 254 testes em `unidade+contrato`, 261 no total; cobertura do domínio **99%**
  (piso 90%) e total **90%** (piso 80%). `client/` e `.github/` sem alteração; `git diff --check`
  verde.
- **Pendente (F6, resolvido na §18):** sombra/corte com o cliente real nos fluxos completos,
  incluindo marcas e captura completa; o legado `client/` continua sendo a execução oficial até o
  corte.

## 18. Verificação da F6 (implementada e gate real executado em 2026-12-24)

- **Escopo entregue:** `login fluxo` (fluxo real em Python: sessão de captura, launcher,
  UI/OCR, PIN, personagens, evidências e `resumo.json` com as chaves do legado), `sombra
  observar` (observador passivo com `eventos.jsonl`, PNGs por mudança de cena/PIN, OCR periódico,
  `resumo.json` de hashes/processos e parada por sentinela) e o corte no wrapper
  `client/executar.sh` (`WYD_AUTOMACAO_EXECUTOR` = `ps1`/`python`/`sombra`; `login/fluxo-login.ps1`
  usa Python por padrão; `ps1` reativa o legado; `-Usuario`/`-Senha`/`-Pin` são recusados no modo
  Python). Os demais fluxos continuam em `.ps1` e aceitam o modo `sombra`; a remoção dos `.ps1`
  substituídos fica para a F7.
- **Gate real no Windows/cliente 7662 (2026-12-24, evidência em
  `%LOCALAPPDATA%\WYD\automacoes\evidencias\gate-f6-20261224-121544-revisao`):**
  - **duas execuções consecutivas Python** (`login/fluxo-login.ps1 -Ate personagens`;
    `f6-20261224-121544-1`/`-2`): `ok=true`, `etapa=personagens`, `login_aceito=true`,
    `teclado_pin_lido=true`, `servidor_aceito=true`, `servidor_accountsecure=true`,
    `captura_completa=true`, `motivo=stop`, `verify=0`, `restore=0`, `cliente_restaurado=true`,
    `arquivos_originais=true`, `processos_limpos=true`; as duas com os mesmos critérios, os mesmos
    8 PNGs + `resumo.json` e a ficha com `Completa=true`, `Motivo=stop`, `ClientChanged=false`,
    `Registros=13`, `BytesC2S=164`, `BytesS2C=2020` (o `ShaBruto` varia por ser o hash do bruto da
    sessão);
  - **rollback** `WYD_AUTOMACAO_EXECUTOR=ps1` (`fluxo-login-20261224-121834`): os mesmos
    critérios/evidências; `COMPARACAO_OK True` em `comparacao.json`, hashes finais
    `04c9…`/`d835…`/`6ab7…` iguais aos originais e 0 processos;
  - **suíte completa em modo sombra** (`testes-login.ps1 -Conjunto todos`;
    `testes-login-20261224-122158`): `total=52 PASS=40 FALHA=7 LIMITE=4 BLOQUEADO=0
    NAO_EXECUTADO=1`, `EXIT=1`; as 7 falhas (`SEL-01`, `CHAR-01`, `CHAR-03`, `MUNDO-01`,
    `PIN-07B`, `CRI-04`, `CRI-05`) são de critério de OCR/UI/criação, **nenhuma de processo**
    (todas as sessões `TEC` passaram com `processos_limpos=true`, `restore=0` e arquivos
    originais); o observador (`sombra-20261224-122155`) terminou com `ok=true`, 166 ciclos, 155
    eventos, 60 PNGs, hashes originais e 0 processos;
  - **ressalva de caminho no modo `ps1`/`sombra`:** os argumentos vão direto ao PowerShell; no
    rollback, `-CaptureRoot`/`-EvidenciasDir` devem ser caminhos Windows (ou omitidos para os
    padrões do legado), pois o PowerShell não lê `/mnt/...`. A tentativa com caminhos WSL falhou
    com `E_CLI: Acesso negado` antes de criar a sessão (`rollback-caminho-wsl-resumo.json`) e foi
    refeita sem esses caminhos;
  - **sombra real em `restart` e `visibilidade` (2026-12-24, `V`):** com cliente real, canal 2
    (`teleporte-dev`), relay, cliente B (`admin1`) e banco temporario descartavel fora do repo
    (`wyd-captura-f6-sombra`, removido ao fim): `restart/validar-restart.ps1` passou
    `ok=True total=10 PASS=10 FALHA=0` (76,6 s; spawn `1050,1706`, `last_city=4`; observador
    `sombra-20261224-130129` com `ok=true`, 23 ciclos, 18 PNGs, hashes originais e 0 processos);
    `visibilidade/validar-dois-clientes.ps1` rodou 4 vezes (sessoes A/B 338/339, 340/341, 342/343,
    344/345) e em todas passou `PRE-01`, `VIS-01`..`VIS-04`, `CAP-01` e `ENC-01` (na 4ª tambem
    falhou `CAP-02` com `peer_eof`/`verify=3`, restauracao ok), mas **`VIS-05` falhou nas 4**
    (`result=teleporte` ausente ou `teleporte_recusado motivo=rota_ausente` por A terminar em
    `2120,2100`/`2120,2103`, fora da faixa `2116..2119 x 2100..2103`; na 1ª A ficou em `2119,2100`
    com o dialogo aberto e ainda assim sem `result=teleporte`), entao `VIS-06`..`VIS-08` nao rodaram;
    todos os observadores `sombra-*` terminaram `ok=true` com hashes originais e 0 processos. A
    execucao automatica continua dependendo do operador no portal/`Confirmar` (limite ja declarado
    em `visibilidade/README.md`). Evidencias fora do repo em
    `%LOCALAPPDATA%\WYD\automacoes\evidencias\gate-f6-sombra-restart-visibilidade-20261224-130132\`
    (relatorio consolidado) e nas pastas `restart-last-city-20261224-*`,
    `visibilidade-dois-clientes-20261224-*` e `sombra-20261224-13*`. Uma primeira tentativa de
    `restart` (`restart-last-city-20261224-130029`) recusou no pre-voo por `restart-ativa.json`
    pendente; a recuperacao automatica do wrapper limpou o estado.
  - **não verificado nesta rodada:** uma rodada completa sem o observador para isolar as 7 falhas
    de caso da suíte `testes-login`, e o fluxo completo de visibilidade (`VIS-05`..`VIS-08`) em modo
    `sombra`.
- **Verificação local (WSL, Python 3.14.11):** `make py-fmt py-lint py-typecheck py-test py-cov
  doc-build` verde; 319 testes; cobertura total **90%** e domínio **99%**. `client/` teve apenas
  `executar.sh` e `README.md` alterados; os `.ps1` do legado e `.github/` ficaram intactos (o teste
  de contrato da F6 confere o wrapper e o legado).
- **Revisão de código de 2026-12-24 (paridade e simplificação):** removidos os campos de
  credencial sem uso em `DependenciasFluxoLogin` (o wrapper recusa `-Usuario`/`-Senha`/`-Pin` no
  modo Python; as credenciais vêm do ambiente/`.env`), a leitura da mensagem de recusa passou a
  ser única como no legado, o observador lê cena e PIN da mesma captura da área do cliente (uma
  captura por ciclo) e o wrapper aceita os parâmetros do legado sem diferenciar caixa (`-Ate`
  normalizado). `bash -n` ok; `make py-fmt py-lint py-typecheck py-test` verde (319 testes).
  **Diferença conhecida:** o fluxo Python não porta a guarda `comum/wyd-guarda.ps1` nem
  `Invoke-WydRecuperacaoSessao`/`Invoke-WydRecuperacaoPendente` (recuperação de sessão sem ficha
  e mover a sessão para `sessoes-incompletas`); `preparar_sessao` restaura os originais e recusa
  WYD/WYDLauncher/ECAP ativos, e o `finally` encerra a sessão normal.
- **Rollback:** `WYD_AUTOMACAO_EXECUTOR=ps1` reativa o `.ps1` legado; para reverter o wrapper,
  restaurar o `executar.sh` anterior; estados/evidências seguem compatíveis nos dois lados até o
  corte final.
