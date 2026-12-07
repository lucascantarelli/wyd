# ADR-OPS-0021 — Build do site em dois ambientes: o `wyd-docs` monta, o `wyd-ops` opera

> Pergunta: "quem monta o site e com qual ambiente, depois de o build sair do `gate full` do container?"
> Público: Arquitetura, `wyd-ops`, `wyd-docs` e revisores
> Dono: equipe do `wyd-ops` (gate e operação), com o dono do `wyd-docs` (site)
> Base: `ADR-OPS-0006` (gate único de documentação); `ADR-OPS-0005` (containers e CI); `ADR-OPS-0001` (workspace e lock único do Rust); `wyd-ops/src/wyd_ops/docs/build.py`; `wyd-ops/pyproject.toml`; `wyd-ops/wyd-docs.Dockerfile`; `.github/actions/docs-check/action.yml`; `Makefile`; `wyd-docs/zensical.toml`; `wyd-ops/src/wyd_ops/gate/checks/layout.py`
> Revisado em: 2026-12-06

**Estado:** proposto (2026-12-06) — proposta registrada com as respostas do dono; **não é decisão** até o
"sim" explícito (`AGENTS.md` §5, item 3). Enquanto `proposto`, nada do que está aqui pode ser executado.

**Implementação:** — (a issue nasce **depois** da aprovação; §5.9 exige pedido explícito, e proposta não
abre issue de implementação).

## Contexto

O site é o Zensical 0.1.5 rodando dentro do ambiente Python do `wyd-ops` (`V`, 2026-12-06):

| Fato | Medição |
|---|---|
| Montagem | `wyd-ops/src/wyd_ops/docs/build.py`, 228 linhas: copia a fonte para `wyd-docs/.build`, roda `zensical build` por subprocesso e publica em `wyd-docs/site` |
| Dependência | `zensical==0.1.5` em `wyd-ops/pyproject.toml`, resolvido no `wyd-ops/uv.lock`; o site não tem `pyproject.toml` nem `uv.lock` próprios |
| Testes da montagem | `wyd-ops/tests/docs/test_build.py`, 21 funções `test_`, no `pytest` do `wyd-ops` |
| Comando público | `make docs-build` chama `$(WYD_OPS) docs build`, ou seja, `uv run --project wyd-ops wyd-ops docs build` |
| CI | `.github/actions/docs-check/action.yml` faz `uv sync --project wyd-ops --frozen`, `pytest -q` em `wyd-ops` e `wyd-ops gate full` |
| Imagem | `wyd-ops/wyd-docs.Dockerfile`: o estágio `gate` instala as dependências e copia as fontes; `build` deriva dele e executa `wyd-ops docs build`; o runtime serve `site/` |
| Container do gate | o serviço `gate` do Compose roda `pytest && gate full`; o `gate full` monta o site dentro do mesmo ambiente |

Esse desenho tem dois efeitos que motivaram a pergunta. Primeiro, o site não tem ambiente próprio: a versão
do Zensical, as dependências de teste da montagem e qualquer ferramenta do site são resolvidas junto com o
CLI de operação, então subir uma muda a outra. Segundo, o build do site entra no `gate full`, e o container
do gate precisa montar o site para o gate passar — o que amarra o container de verificação ao artefato
publicado, não só às regras.

O `layout.py` completa o quadro: em `wyd-docs/`, ele só autoriza `docs/`, `redirects.tsv` e `zensical.toml`
(qualquer outro arquivo na raiz reprova com "arquivo do site fora de docs/, zensical.toml ou
redirects.tsv"). Um ambiente Python do site, portanto, **não existe hoje e não passaria no gate** sem
mudança declarada nessa regra.

## Decisão

O site passa a ter **ambiente Python próprio**, separado do `wyd-ops`, e o build sai do `gate full` do
container. As sete escolhas do dono em 2026-12-06:

1. **Dois ambientes independentes.** `wyd-docs/` ganha `pyproject.toml` e `uv.lock` próprios, com
   `zensical==0.1.5`; o `wyd-ops` mantém seu `pyproject.toml`/`uv.lock` e deixa de resolver o Zensical.
   Cada ambiente sobe e desce sozinho (`uv sync --project wyd-docs` / `--project wyd-ops`).
2. **O `gate full` no container deixa de montar o site.** O container `gate` continua rodando `pytest` e
   `gate full` sobre as regras; a montagem do Zensical acontece só no CI (job próprio) e no host
   (`make docs-build`). O gate deixa de depender do artefato publicado para passar.
3. **Os testes da montagem mudam de dono.** As 21 funções de `wyd-ops/tests/docs/test_build.py` vão para
   `wyd-docs/tests/` e rodam no ambiente do site (`uv run --project wyd-docs pytest`), não mais no
   `pytest` do `wyd-ops`.
4. **`wyd-ops docs build` é removido.** O comando público passa a ser `wyd-docs build`, do console script
   do novo pacote. `Makefile`, `.github/actions/docs-check/action.yml`, `wyd-ops/wyd-docs.Dockerfile`,
   `README`, `AGENTS.md` e as skills que citam o comando antigo são atualizados no mesmo PR da
   implementação — nenhum deles fica apontando para um subcomando que não existe.
5. **O pacote se apresenta como `name = "wyd-docs"`, com console script `wyd-docs`.** O site vira pacote
   Python instalável do próprio sistema, não um módulo interno do CLI de operação.
6. **A versão do Zensical é fixada no pyproject do site (`zensical==0.1.5`) e renovada por decisão
   revisada**, não por `uv lock --upgrade` automático. Dependabot pode cobrir o `uv.lock` do site se for
   configurado, mas atualizar o Zensical continua sendo decisão registrada, com build e gate verdes antes
   do merge.
7. **O registro é proposta, não aceite.** Esta ADR entra como `proposto` em 2026-12-06; vira `aceito`
   somente com o "sim" do dono, e a issue de implementação é aberta **depois** da aprovação, vinculada a
   esta página.

## Consequências

- **Positivas:** o site sobe e desce sem tocar o ambiente do CLI; a versão do Zensical fica isolada; o
  `gate full` do container volta a medir só as regras; a montagem ganha um job de CI com ambiente e testes
  próprios, e o dono do site passa a ser dono do ambiente que o publica.
- **Negativas/custos:** mais um `pyproject.toml` e mais um `uv.lock` para manter e renovar; o `layout.py`
  precisa autorizar esses arquivos em `wyd-docs/` (hoje reprova); o `docs-check` e o `Dockerfile` passam a
  sincronizar dois ambientes, e a imagem do site precisa do ambiente do site no estágio de build; toda
  citação do comando antigo (`make docs-build`, README, `AGENTS.md`, skills e páginas de plano) precisa ser
  atualizada no mesmo PR; a montagem deixa de ser coberta pelo `gate full` do container e passa a depender
  do job de CI e do host.
- **O que muda nos outros sistemas:** `wyd-ops` perde o subcomando `docs` e mantém o gate e a operação;
  `wyd-docs` ganha pacote, ambiente e os testes da montagem; nenhum contrato de fio, schema ou deploy muda.
  A árvore descrita em `planejamento-0.1.0/wyd-0.1.0.md` §8.4 (CLI e montagem em `wyd-ops/src/wyd_ops/`)
  passa a citar o pacote do site — atualização de documento, no PR da implementação.
- **O que não autoriza:** implementar antes do "sim"; publicar o pacote no PyPI; remover o gate do site;
  mudar `wyd-docs/zensical.toml`, a fonte ou o conteúdo publicado; mexer no `ADR-OPS-0001` (o lock único
  que ele fixa é o do workspace Rust, não o do site).

## Alternativas consideradas

| Alternativa | Por que não |
|---|---|
| **C — pacote em `wyd-docs` com *path dependency* no `wyd-ops`** (um ambiente só) | Era a recomendada na análise: um lock, um `uv sync`, sem duplicar resolução. O dono preferiu dois ambientes independentes, aceitando o custo de dois locks; a C fica registrada como a opção mais barata se o custo de manutenção dos dois ambientes pesar. |
| **A — `uvx zensical` sem pacote** | não dá dono ao build, não cria casa para os 21 testes e deixa a montagem como script solto; o comando público continuaria no `wyd-ops`. |
| **Manter como está** (build no ambiente e no `gate full` do `wyd-ops`) | é o estado atual: site e CLI compartilham versão e o container precisa montar o site para o gate passar; foi o que motivou a pergunta. |
| **Dois ambientes, mas com o build ainda dentro do `gate full` do container** | o container passaria a instalar o ambiente do site só para montar, e o gate voltaria a depender do artefato; contraria a escolha 2. |

## Como verificar

Depois da implementação (hoje os comandos 1, 2 e 5 **falham de propósito** — é a proposta):

```bash
# 1. o site tem ambiente próprio
test -f wyd-docs/pyproject.toml && test -f wyd-docs/uv.lock
grep -n 'name = "wyd-docs"' wyd-docs/pyproject.toml
grep -n 'zensical==0.1.5' wyd-docs/pyproject.toml

# 2. os testes da montagem rodam no ambiente do site
uv run --project wyd-docs pytest -q wyd-docs/tests

# 3. o comando público é o do site
uv run --project wyd-docs wyd-docs build --root .
grep -n 'docs build' Makefile .github/actions/docs-check/action.yml

# 4. o `wyd-ops` não monta mais o site
test ! -e wyd-ops/src/wyd_ops/docs
test ! -e wyd-ops/tests/docs

# 5. o gate autoriza os arquivos do ambiente em wyd-docs/
uv run --project wyd-ops wyd-ops gate check layout --root .
```

O resultado esperado, após o merge, é: `wyd-docs/pyproject.toml` e `wyd-docs/uv.lock` existem; os testes da
montagem passam no ambiente do site; `make docs-build` chama `wyd-docs build`; `wyd-ops/src/wyd_ops/docs/`
não existe; e o `layout` aceita `pyproject.toml`/`uv.lock` em `wyd-docs/` sem afrouxar a regra para outros
arquivos. Enquanto esta ADR estiver `proposto`, o estado correto é o inverso: o ambiente mora no `wyd-ops` e
o subcomando `docs` existe.

## Referências

- `ADR-OPS-0006` — gate único de documentação.
- `ADR-OPS-0005` — containers e CI: por que o gate roda em container.
- `ADR-OPS-0001` — workspace Cargo único e lock (Rust; não cobre o ambiente Python do site).
- `wyd-ops/src/wyd_ops/docs/build.py` — montagem atual e a cópia para `.build/`.
- `wyd-ops/wyd-docs.Dockerfile` — estágios `gate`, `build` e runtime.
- `.github/actions/docs-check/action.yml` — sincronização do ambiente e `gate full` no CI.
- `wyd-docs/zensical.toml` — configuração única do site (`docs_dir`, `site_dir`, `strict = true`).
- `wyd-ops/src/wyd_ops/gate/checks/layout.py` — regra que hoje reprova `pyproject.toml` em `wyd-docs/`.
- `planejamento-0.1.0/wyd-docs/wyd-docs-0.1.0.md` §9.1 — censo e páginas montadas.
- Índice: `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md` §2.2.
