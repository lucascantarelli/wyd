# Migração da automação do cliente para Python — plano

> Pergunta: "como planejar a migração completa da automação Windows do `wyd-client` para Python, com bibliotecas atuais, arquitetura, CLI, testes, logs, evidências e expansão futura, sem quebrar o comportamento já validado?"
> Público: dono do produto, `wyd-client`, `wyd-ops` (quando o CI puder ser alterado) e operador da automação
> Dono: `wyd-client`; aprovação de caminho, dependências e fases pelo dono do produto
> Base: `automacao-analise.md` §2/§6; `testes-analise.md`; `wyd-client/automacoes/client/`; `escrever-codigo-python`; estrutura de pastas §2.4
> Revisado em: 2026-12-24

**Estado:** **aprovado e F1 executada (2026-12-24)** — o dono aprovou o plano, a arquitetura e as
decisões PY-1..PY-12 e iniciou a F1; o pacote `wyd-client/automacoes/` (distribuição
`wyd-automacao`) existe com esqueleto, CLI `diagnostico`, domínio inicial, logs/redaction, testes,
`uv.lock`, `.python-version` 3.14.11 e alvos `py-*` no `Makefile`. `Action.speed` (PY-12) foi
implementado no `wyd-server` na mesma rodada. As versões foram consultadas em 2026-12-24
(PyPI/GitHub) e estão fixadas em `uv.lock`; a execução oficial continua nos scripts `client/` até
as fases de sombra/corte (F2–F7).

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
| OCR Windows | `winrt-Windows.Media.Ocr` `4!10.0.28000.3231` + `winrt-runtime` 4.2.1; RapidOCR 3.10.1 + onnxruntime 1.32.0 | **WinRT via PyWinRT** primeiro: mantém o motor Windows.Media.Ocr já usado pelo PowerShell e evita ONNX; RapidOCR fica alternativa só se o OCR nativo não atender (e prende Python 3.14) |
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

## 13. Como a proposta completa será verificada

- `make doc-build` verde (link e âncora).
- Nenhum arquivo executável novo dentro de `planejamento-0.1.0/` e nenhuma alteração de CI.
- Aprovação registrada em 2026-12-24 (PY-1..PY-12); F1 executada e estrutura §2.4 e README da
  automação atualizados.
- A partir de F2: cada fase atualiza esta tabela de verificação e mantém legado + Python em sombra
  até o gate real no Windows.
