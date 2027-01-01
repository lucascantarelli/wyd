---
name: escrever-codigo-python
description: Escreve ou altera Python no WYD — automação do cliente em `wyd-client/automacoes/` (pacote `wyd_automacao`, `uv`/pytest, unidade/contrato e testes Windows) e scripts auxiliares `crates/wyd-db/scripts/explain_cobertura.py` e `wyd-docs/main.py`. Use ao revisar ou alterar código Python existente ou quando uma decisão aprovada criar Python novo.
---

# Escrever código Python

Python não é serviço de produção neste repositório. Existem três lugares com dono:

- `wyd-client/automacoes/` — automação do cliente 7662: pacote `wyd_automacao`, configuração em
  `pyproject.toml`, executada com `uv`; testes em `tests/unidade/`, `tests/contrato/` e
  `tests/windows/` (`make py-test`, `make py-test-windows`, `make py-cov`).
- `crates/wyd-db/scripts/explain_cobertura.py` — medição de leituras SQL via Compose/`psql`.
- `wyd-docs/main.py` — stub do site (`uv`/Zensical em `wyd-docs/`).

A regra é a mesma: função pura quando possível, dependência explícita, efeito colateral só na borda e
teste determinístico que não finge executar o cliente real quando ele não está disponível.

## Quando usar

- Alterar a automação do cliente em `wyd-client/automacoes/`.
- Alterar ou revisar `crates/wyd-db/scripts/explain_cobertura.py` ou `wyd-docs/main.py`.
- Implementar Python novo **depois** de decisão aprovada que fixe dono e caminho.

## Quando não usar

- Workflow ou Dockerfile: `escrever-infra`.
- Página do site: `escrever-documentacao`.
- Testes de Rust/Next.js: `escrever-testes`.
- Criar CLI ou automação Python de operação fora de `wyd-client/automacoes/`: decisão do dono antes.

## Pré-requisitos

- Ler o `pyproject.toml` e o módulo existente que a mudança toca; no cliente, ler também o teste de
  unidade/contrato correspondente e o roteiro de exercício real quando houver.
- `uv` disponível para `uv run pytest`, `uv run ruff`, `uv run mypy` e `uv run coverage` (alvos
  `py-sync`, `py-fmt`, `py-lint`, `py-typecheck`, `py-test`, `py-cov` do Makefile). No WSL, o shell
  de login exporta `TMPDIR` em DrvFs; use `make py-test`, `make py-test-windows` ou `make py-cov`,
  que trocam `TMPDIR`/`--basetemp` para `/var/tmp/wyd-pytest` (ext4, fora do repositório) e limpam
  o resíduo.
- Cliente 7662 real, launcher e tela só entram nos testes marcados de Windows/real; o que exige
  sessão gráfica não vira teste unitário com mock de input de tela.

## Passos

1. **Fique no lugar que existe.** Automação em `wyd-client/automacoes/`; script de banco em
   `crates/wyd-db/scripts/`; ferramenta do site em `wyd-docs/`. Não crie pacote ou CLI novo fora de
   decisão registrada, nem mova o script de banco para dentro da automação.
2. **Assinatura explícita.** Anote parâmetro e retorno público; `from __future__ import annotations`
   no topo quando o módulo existente usar. Dado externo (YAML, JSON, saída de comando, estado de
   janela) é validado antes de virar objeto.
3. **Efeito colateral só na borda.** Função pura para regra e leitura; `print` só na saída do
   `main`/CLI; exceção específica e mensagem com contexto.
4. **Sem `shell=True`.** `subprocess.run([...], text=True, capture_output=True, check=False)` e trate
   o código de retorno; caminho montado com `pathlib`, nunca concatenado com `/`.
5. **Encoding explícito.** `read_text(encoding="utf-8")` e `write_text(..., encoding="utf-8")`; saída
   de console não depende de locale do Windows.
6. **Determinismo.** Ordem de `glob`, `set` e dicionário é explícita (`sorted`); data e relógio entram
   por parâmetro quando o resultado é comparado; teste unitário não abre janela, socket ou rede.
7. **Separe níveis.** Unidade em `tests/unidade/` (sem tela/rede); contrato em `tests/contrato/` para
   formato, paridade e guardas; Windows em `tests/windows/` para adaptadores que exigem host Windows;
   exercício real do cliente só com relatório e evidência própria.
8. **Dependência com justificativa.** Dependência nova entra em `pyproject.toml` da automação com
   justificativa no PR; os scripts auxiliares usam stdlib (o site fica em `wyd-docs/pyproject.toml`).
9. **Prove o que mudou.** Rode `make py-test`, `make py-fmt`, `make py-lint`, `make py-typecheck` e,
   quando a mudança for de cobertura, `make py-cov`; registre o que é Windows-only e não rodou. Não
   invente alvo `make`.

## Ferramentas

| Ferramenta | Uso | Limite |
|---|---|---|
| `uv run pytest` em `wyd-client/automacoes/` | unidade e contrato (`make py-test`) | suite Windows só em host Windows (`make py-test-windows`) |
| `uv run coverage` | cobertura (`make py-cov`, pisos 80% total e 90% `dominio/`) | cobre o que a suite local executa; não substitui teste real |
| `uv run ruff` / `uv run mypy` | lint, formatação e tipos (`py-fmt`, `py-lint`, `py-typecheck`) | regras de `pyproject.toml` |
| `python3` | executar script auxiliar (`explain_cobertura.py`, `wyd-docs/main.py`) | sem transformar script em serviço |
| `docker compose` | subir `db` e rodar `explain_cobertura.py` | não substitui prova de schema (`provar-schema`) |
| `freebuff-sequential-thinking` | decompor mudança com várias etapas | plano no PR |
| GitHub | issue e PR | sem push sem pedido |

Contrato completo em `usar-ferramentas`.

## Segurança

- **Valide a fronteira**: arquivo, JSON, saída de comando e argumento de CLI são validados antes de
  virar objeto; caminho montado com `pathlib` e confinado ao diretório permitido.
- **Sem `shell=True`**: `subprocess.run([...])` com lista de argumentos e código de retorno tratado.
- **Segredo fora de log, exceção e relatório**: DSN, token, senha e PIN nunca entram em `print`, log,
  mensagem de erro ou evidência; descreva tipo e lugar.
- **Sem permissão ampla**: não rode com administrador, não altere configuração de sistema e não use
  `sudo`; efeito destrutivo exige autorização ou base separada.
- **Dependência justificada**: pacote novo entra no `pyproject.toml` com motivo e passa por auditoria;
  cuidado com `eval`, `pickle` e `yaml.unsafe_load` em dado externo.

## Como verificar

| Critério | Norma dona | Prova |
|---|---|---|
| sintaxe e execução | arquivo alterado | `python3 -m py_compile <arquivo>` e execução real, se aplicável |
| unitários e contrato | `wyd-client/automacoes/pyproject.toml` | `make py-test` verde |
| cobertura | `Makefile` (`py-cov`) | `make py-cov` verde com os dois pisos |
| lint/tipos | `Makefile` (`py-fmt`, `py-lint`, `py-typecheck`) | alvos verdes |
| sem dependência oculta | `pyproject.toml` do pacote tocado | revisão de import + saída do comando |
| site intacto (quando muda `wyd-docs/`) | `wyd-docs/pyproject.toml` e `make doc-build` | `make doc-build` verde |
| sem segredo | `AGENTS.md` §5.7 | busca no diff e na saída |
| sem estado global | `wyd-docs/docs/contribuir/praticas-de-engenharia.md` §3 | revisão de módulo e globais |

## Quando parar e perguntar

- A mudança exige dependência nova, serviço externo ou credencial.
- O comportamento diverge entre Windows/Linux por caminho ou encoding.
- O teste exige cliente 7662 real/launcher/janela e não há host Windows ou sessão autorizada: registre
  a limitação, não invente resultado nem simule sucesso.
- O script exige Docker/banco que não está disponível: registre a limitação, não invente resultado.

## Armadilhas

- **Citar alvo `make` inexistente ou `ruff` configurado** sem conferir.
- **Mutável como default** (`def f(x=[])`) e dataclass com lista compartilhada.
- **`print` em vez de saída do `main`**: quebra teste e redirecionamento.
- **Caminho absoluto da máquina** no código ou na fixture.
- **`except: pass`** que esconde falha de medição.
- **Mock de janela/teclado chamado de E2E real**: teste real exige cliente 7662 e evidência.
- **Regex gigante sem caso real** — a fixture do repositório é o caso.
