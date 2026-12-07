# wyd-ops

CLI de operação do WYD 0.1.0. Concentra o **gate** de documentação e a **montagem do site**
MkDocs 2.0, que antes viviam em scripts soltos dentro de `wyd-docs/`.

## Uso

```bash
uv sync                                  # instala o ambiente (Python 3.15)
uv run wyd-ops --help
uv run wyd-ops gate fast --root ..       # ciclo curto: sem MkDocs, sem Docker
uv run wyd-ops gate full --root ..       # monta o site, confere links e roda todos os domínios
uv run wyd-ops gate check layout --root .. --details
uv run wyd-ops docs build --root ..      # monta e publica o site em wyd-docs/site
uv run pytest                            # testes unitários e de integração
```

`--json` devolve o contrato legível por agente; sem ele, a saída é humana (Rich). Problemas
completos só aparecem com `--details`.

## Layout

| Caminho | Dono |
|---|---|
| `src/wyd_ops/cli.py` | comandos Typer (`gate`, `docs`) |
| `src/wyd_ops/config.py` | configuração (Pydantic) resolvida a partir da raiz |
| `src/wyd_ops/console.py` | console Rich, tema e log com emoji |
| `src/wyd_ops/gate/runner.py` | orquestração assíncrona dos domínios |
| `src/wyd_ops/gate/checks/` | regra de cada domínio, um módulo por domínio |
| `src/wyd_ops/docs/build.py` | montagem do site: navegação, redirects e MkDocs |

As páginas publicadas moram em `wyd-docs/docs/`; o planejamento continua em
`planejamento-0.1.0/` e não é mais copiado para o site.
