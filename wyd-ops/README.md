# wyd-ops

CLI de operação do WYD 0.1.0. Mantém os comandos usados pelos workflows: metadados de PR, estado de
issue e deriva de rótulos.

O antigo **gate de domínios** e a montagem própria do site (`docs build`) foram descontinuados e
removidos em 2027-01-01. A verificação da documentação é o build estrito do Zensical (`make
doc-build` local e action `docs-check` no CI).

## Uso

```bash
uv sync                                              # instala o ambiente (Python 3.15)
uv run wyd-ops --help
uv run wyd-ops pr metadata --repo dono/repo --number 42
uv run wyd-ops issue status --event evento.json --event-name issues
uv run wyd-ops labels drift --repo dono/repo
uv run pytest                                        # testes unitários
```

## Layout

| Caminho | Dono |
|---|---|
| `src/wyd_ops/cli.py` | comandos Typer (`pr`, `issue`, `labels`) |
| `src/wyd_ops/console.py` | console Rich, tema e log com emoji |
| `src/wyd_ops/github.py` | cliente REST/GraphQL do GitHub com repetição segura |
| `src/wyd_ops/pr/` | rótulo de área e tamanho do PR e marco herdado |
| `src/wyd_ops/issue/` | sequência de estado da issue e espelho no Project |
| `src/wyd_ops/labels/` | deriva entre `AREAS` e as labels do GitHub |

As páginas publicadas moram em `wyd-docs/docs/` e o planejamento em `planejamento-0.1.0/`.
