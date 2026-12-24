# Automacao do cliente WYD 7662 (Python)

Pacote `wyd-automacao` (`wyd_automacao`), criado na **F1** do plano aprovado em 2026-12-24:
[`planejamento-0.1.0/wyd-client/docs/planos/migracao-automacao-python.md`](../../../planejamento-0.1.0/wyd-client/docs/planos/migracao-automacao-python.md).

**Estado:** F1 (esqueleto). A execucao oficial continua em `client/` (`.ps1` + `executar.sh`) ate
as fases de sombra/corte; aqui ainda nao ha adaptadores Windows nem fluxos de login/restart.

## Decisoes aprovadas

- Arquitetura hexagonal + SOLID + DDD leve + diario JSONL; Python 3.14.11; Typer 0.29.5 pinado;
  Pydantic/pydantic-settings; structlog + Rich; anyio; pytest + Hypothesis + coverage.py;
  Ruff + mypy; alvos `py-*` no `Makefile`.
- Dependencias Windows (`pywin32`, `mss`, `Pillow`, `winrt-runtime`, `winrt-Windows.Media.Ocr`)
  ficam no extra `windows`, instalado so na maquina operadora.

## Comandos

```bash
make py-sync        # uv sync --locked
make py-fmt         # ruff format --check
make py-lint        # ruff check
make py-typecheck   # mypy
make py-test        # pytest (unidade + contrato)
make py-cov         # coverage run -m pytest + coverage report
make py-test-windows  # pytest completo no Windows (mesmo conjunto na F1)
```

Direto com `uv`:

```bash
cd wyd-client/automacoes
uv sync --locked
uv run wyd-automacao diagnostico
uv run wyd-automacao diagnostico --json
```

Saidas e evidencias da automacao continuam fora do repositorio, em
`%LOCALAPPDATA%\WYD\automacoes\`; logs usam JSONL e redacao de segredos (`senha`, `pin`, `token`,
`password`, etc.).
