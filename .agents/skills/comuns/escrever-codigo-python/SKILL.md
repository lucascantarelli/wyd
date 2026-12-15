---
name: escrever-codigo-python
description: Escreve ou altera Python no WYD quando ele existir no repositório — hoje só `crates/wyd-db/scripts/explain_cobertura.py` e o stub `wyd-docs/main.py`; não há CLI nem suíte de testes Python na árvore. Use ao revisar ou alterar script Python existente ou quando uma decisão aprovada criar Python novo.
---

# Escrever código Python

Python não é serviço de produção neste repositório. Não há CLI nem suíte Python de operação. O que
existe é: `crates/wyd-db/scripts/explain_cobertura.py` (script que mede leituras SQL via
`docker compose exec db psql`) e o stub `wyd-docs/main.py`; o site usa `uv`/Zensical em `wyd-docs/`.
Por isso a regra é menor e mais dura: função pura quando possível, dependência explícita, saída legível
e teste/medição que rode sem rede.

## Quando usar

- Alterar ou revisar `crates/wyd-db/scripts/explain_cobertura.py` ou `wyd-docs/main.py`.
- Implementar Python novo **depois** de decisão aprovada que fixe dono e caminho.
- Corrigir encoding, `subprocess` ou tipagem em Python que exista na árvore.

## Quando não usar

- Workflow ou Dockerfile: `escrever-infra`.
- Página do site: `escrever-documentacao`.
- Testes de Rust/Next.js: `escrever-testes`.
- Criar CLI ou automação Python de operação: decisão do dono antes.

## Pré-requisitos

- Arquivo real e dono identificados na
 `wyd-docs/docs/sistemas/wyd-ops/estrutura-de-pastas-e-modulos.md` §2.4.
- Ler o arquivo existente inteiro e a página do sistema que o usa.
- Se a mudança tocar o script de cobertura, Docker Compose com o serviço `db` disponível; se tocar
 `wyd-docs/main.py`, `wyd-docs/pyproject.toml` lido (`uv` é o executor do site).

## Passos

1. **Fique no lugar que existe.** Hoje: script de banco em `crates/wyd-db/scripts/`; ferramenta do
 site em `wyd-docs/`. Não crie módulo, pacote ou CLI novo fora de decisão registrada.
2. **Assinatura explícita.** Anote parâmetro e retorno público; `from __future__ import annotations` no
   topo como em `explain_cobertura.py`. Dado externo (YAML, JSON, saída de comando) é validado antes
 de virar objeto.
3. **Efeito colateral só no `main`.** Função pura para regra e leitura; `print` só na saída do
 script; exceção específica e mensagem com contexto.
4. **Sem `shell=True`.** `subprocess.run([...], text=True, capture_output=True, check=False)` e trate
 o código de retorno como o script existente; caminho montado com `pathlib`, nunca concatenado com `/`.
5. **Encoding explícito.** `read_text(encoding="utf-8")` e `write_text(..., encoding="utf-8")`; saída
   de console não depende de locale do Windows.
6. **Determinismo.** Ordem de `glob`, `set` e dicionário é explícita (`sorted`); data e relógio entram
   por parâmetro quando o resultado é comparado; nada de rede em teste unitário.
7. **Stdlib primeiro.** Dependência nova só com justificativa; hoje o Python do projeto usa só
 biblioteca padrão. Dependências do site ficam em `wyd-docs/pyproject.toml` (grupo `dev`: Zensical).
8. **Prove o que mudou.** Script de banco: rode o comando real contra o Compose e registre saída e
 código de retorno; documente o que não rodou. Não invente alvo `make`.
 Se introduzir teste Python, ele nasce com decisão sobre config/dependência.

## Ferramentas

| Ferramenta | Uso | Limite |
|---|---|---|
| `python3` | executar, compilar e conferir script | sem suíte de testes Python configurada na árvore |
| `docker compose` | subir o `db` e rodar `explain_cobertura.py` | não substitui prova de schema |
| `uv` em `wyd-docs/` | comandos do site (`make doc-build` usa Zensical) | não é CLI do projeto |
| `freebuff-sequential-thinking` | decompor mudança com várias etapas | plano no PR |
| GitHub | issue e PR | sem push sem pedido |

Contrato completo em `usar-ferramentas`.

## Como verificar

| Critério | Norma dona | Prova |
|---|---|---|
| sintaxe e execução | arquivo alterado | `python3 -m py_compile <arquivo>` e execução real, se aplicável |
| sem dependência oculta | `crates/wyd-db/scripts/explain_cobertura.py` | revisão de import + saída do comando |
| site intacto (quando muda `wyd-docs/`) | `wyd-docs/pyproject.toml` e `make doc-build` | `make doc-build` verde |
| sem segredo | `AGENTS.md` §5.7 | busca no diff e na saída |
| sem estado global | `wyd-docs/docs/contribuir/praticas-de-engenharia.md` §3 | revisão de módulo e globais |

## Quando parar e perguntar

- A mudança exige dependência nova, serviço externo ou credencial.
 de arquitetura, não ajuste de script.
- O comportamento diverge entre Windows/Linux por caminho ou encoding.
- O script exige Docker/banco que não está disponível: registre a limitação, não invente resultado.

## Armadilhas

- **Citar alvo `make` inexistente ou `ruff` configurado** sem conferir.
- **Mutável como default** (`def f(x=[])`) e dataclass com lista compartilhada.
- **`print` em vez de saída do `main`**: quebra teste e redirecionamento.
- **Caminho absoluto da máquina** no código ou na fixture.
- **`except: pass`** que esconde falha de medição.
- **Regex gigante sem caso real** — a fixture do repositório é o caso.
