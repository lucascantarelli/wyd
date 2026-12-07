---
name: escrever-codigo-python
description: Escreve ou altera Python no WYD seguindo o contrato do CLI wyd-ops — ruff, tipagem na fronteira, check puro e teste pytest determinístico. Use ao implementar comando, check de gate, script de operação ou corrigir código Python do repositório.
---

# Escrever código Python

O Python do projeto é ferramenta de operação: CLI `wyd-ops`, checks de gate e scripts de apoio. Não é
serviço de produção. Por isso a regra é menor e mais dura: função pura quando possível, dependência
explícita, saída legível e teste que roda sem rede e sem Docker.

## Quando usar

- Comando, check de gate ou utilitário em `wyd-ops/src/wyd_ops/`.
- Script de operação ou CI em `wyd-ops/scripts/`.
- Correção de lint, tipagem, encoding ou subprocesso no Python do repositório.
- Revisar Python antes do PR (com `revisar-codigo` no veredito).

## Quando não usar

- Workflow ou Dockerfile: `escrever-infra`.
- Página do site: `escrever-documentacao`.
- Só teste: `escrever-testes`.

## Pré-requisitos

- `wyd-ops/pyproject.toml` lido: versão, ruff, pytest e dependências são do arquivo.
- `uv run --project wyd-ops` é o executor; não crie ambiente virtual paralelo.
- O dono do dado que o comando lê (documento, árvore, censo) identificado.

## Passos

1. **Módulo no lugar certo.** Domínio em `wyd-ops/src/wyd_ops/<dominio>/`; check em
   `wyd-ops/src/wyd_ops/gate/checks/`; script de shell/CI em `wyd-ops/scripts/ci/`.
2. **Assinatura explícita.** O check recebe o `Workspace` e devolve `CheckResult`; não use estado global
   de módulo nem `chdir` para "facilitar". Efeito colateral só no `main`.
3. **Tipagem na fronteira.** Anote parâmetro e retorno público; `from __future__ import annotations` no
   topo como o resto do pacote. Dado externo (YAML, JSON, markdown) é validado antes de virar objeto.
4. **Erro com contexto.** Exceção específica ou `CheckResult` reprovado com `arquivo:linha: motivo`.
   `except Exception` só no topo do comando, para transformar em saída e código de retorno.
5. **Sem `shell=True`.** `subprocess.run([...], check=True, text=True)`; caminho montado com `pathlib`,
   nunca concatenado com `/`.
6. **Encoding explícito.** `read_text(encoding="utf-8")` e `write_text(..., encoding="utf-8")`; saída de
   console não depende de locale do Windows.
7. **Determinismo.** Ordem de `glob`, `set` e dicionário é explícita (`sorted`); data e relógio entram por
   parâmetro quando o resultado é comparado; nada de rede em teste unitário.
8. **Stdlib primeiro.** Dependência nova só com justificativa e versão no `pyproject.toml`; o CLI roda no
   job de gate, então peso e tempo contam.
9. **Teste espelhando `src/`.** `pytest`, fixture pequena, marcador `integration` quando tocar a árvore
   real ou subprocesso. Saída do check comparada por mensagem, não por "não vazio".
10. **Rode o que o CI roda.** `ruff check`, `ruff format --check`, `pytest` e, quando o check mudou,
    `make gate-fast` — o comando real, não um equivalente inventado.

## Ferramentas

| Ferramenta | Uso | Limite |
|---|---|---|
| `ruff` | lint e formato, regras `E/F/W/I/UP/B` | supressão exige motivo no código |
| `pytest` | unidade e integração marcada | sem rede; árvore real é `integration` |
| `make gate-fast` | prova do check no domínio real | não substitui teste da função |
| `sequential-thinking` | decompor check com várias regras | plano no PR |
| GitHub | issue e PR | sem push sem pedido |

Contrato completo em `usar-ferramentas`.

## Como verificar


<!-- prova-por-item: codigo-python -->
| Critério | Norma dona | Prova |
|---|---|---|
| lint e formato | `wyd-docs/docs/contribuir/praticas-de-engenharia.md` §3 | `uv run --project wyd-ops ruff check wyd-ops` |
| teste | `planejamento-0.1.0/wyd-ops/docs/planos/estrategia-de-testes.md` §2 | `make test-gate` |
| check funciona no repo | `wyd-docs/docs/sistemas/wyd-ops/devops/index.md` §2 | `make gate-fast` |
| reprova o caso ruim | `planejamento-0.1.0/wyd-ops/docs/planos/estrategia-de-testes.md` §8 | `uv run --project wyd-ops pytest wyd-ops/tests` |
| sem estado global | `wyd-docs/docs/contribuir/praticas-de-engenharia.md` §3 | `git grep -n "_WS" -- wyd-ops/src/` |
| sem segredo | `wyd-docs/docs/sistemas/wyd-db/arquitetura/seguranca.md` §O que nunca é gravado | `git grep -n "DATABASE_URL" -- wyd-ops/src/` |

## Quando parar e perguntar

- O comando precisa de dependência nova, serviço externo ou credencial.
- A regra exige mudar o contrato do `CheckResult` ou o estágio do gate.
- O comportamento diverge entre Windows e Linux por caminho ou encoding.

## Armadilhas

- **Mutável como default** (`def f(x=[])`) e dataclass com lista compartilhada.
- **`print` em vez de saída do CLI**: quebra cor, teste e redirecionamento.
- **Caminho absoluto da máquina** no código ou na fixture.
- **`except: pass`** que transforma falha de gate em verde.
- **Regex gigante sem teste de caso real** — a fixture do repositório é o caso.
- **Tempo e aleatoriedade reais** em teste que compara saída.
