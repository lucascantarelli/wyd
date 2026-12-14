# ADR-OPS-0023 — Remoção do gate de documentação; o site monta a si mesmo com o Zensical

> Pergunta: "o gate de documentação do `wyd-ops` ainda se paga depois do enxugamento da documentação, e quem monta o site?"
> Público: Arquitetura, `wyd-ops`, `wyd-docs` e revisores
> Dono: equipe do `wyd-ops`, com o dono do `wyd-docs`
> Base: `ADR-OPS-0006` (gate único); `ADR-OPS-0010` (camada única de gate); `ADR-OPS-0021` (build do site em dois ambientes, proposto); `wyd-ops/src/wyd_ops/`, `wyd-docs/zensical.toml`, `Makefile`
> Revisado em: 2026-12-14

**Estado:** aceito (2026-12-14) — decisão do dono: remover o gate por completo e deixar o build do site
com o Zensical nativo.

**Implementação:** `planejamento-0.1.0/LIMPEZA-2026-12-14.md` §8.10; `Makefile` (alvos `doc-build` e
`doc-serve`); commit desta entrega.

## Contexto

Medido em 2026-12-14, antes da remoção:

| Fato | Medição |
|---|---|
| Tamanho | 6.483 linhas em `wyd-ops/src/wyd_ops/gate/` — 624 no núcleo e 5.859 em `gate/checks/` |
| Domínios | 14, cada um com uma regra própria (layout, ambiente, alvos, antiskip, skills, provas, caminhos, lacunas, links, testes, issues, workflows, pinos, rotulos) |
| Testes | 16 arquivos e 185 casos dentro de `wyd-ops/tests/gate/` |
| Entrada | `wyd-ops gate fast`, `gate full`, `gate check <domínio>` e `gate prova` |
| Build do site | dentro do gate: `gate full` chamava `wyd_ops/docs/build.py`, que copiava a fonte para `.build`, gerava stubs de redirect e publicava em `site/` |

Dois problemas motivaram a decisão. Primeiro, o gate passou a cobrar da documentação um custo maior que o
valor que entregava: 5.859 linhas de regra para uma árvore de 764 páginas que estava sendo enxugada, e
cinco domínios de prosa (`contagens`, `censos`, `capacidades`, `hoje`, `frescor`) já tinham sido
aposentados por decisão anterior. Segundo, o site não tinha build próprio: dependia de um script Python
do CLI de operação, o que contradiz a regra de que o `wyd-docs` valida a si mesmo.

O Zensical já resolve o que o domínio `links` fazia: `[project.validation]` liga `invalid_links` e
`invalid_link_anchors`, e `strict = true` aborta o build no primeiro problema.

## Decisão

1. **O gate sai por inteiro.** O pacote `wyd-ops/src/wyd_ops/gate/`, os testes dele, os comandos `gate`
   no CLI e o pacote `wyd-ops/src/wyd_ops/docs/` foram apagados. O CLI `wyd-ops` fica com `pr metadata`,
   `issue status`, `labels drift` e `version`.
2. **O build do site é do Zensical.** `make doc-build` roda `zensical build --clean --strict` dentro de
   `wyd-docs/`, e `make doc-serve` roda `zensical serve`. Não há script Python do projeto no caminho do
   build, nem cópia para `.build`, nem geração de stub de redirect.
3. **A verificação de fato passa a ser leitura.** Caminho citado, alvo de teste, contagem e rótulo são
   conferidos por quem escreve, com `arquivo:linha` na prova. A regra continua valendo; o verificador
   automático é que sai.
4. **`ADR-OPS-0006` e `ADR-OPS-0010` ficam superados.** O registro deles permanece, com a nota de
   superação. `ADR-OPS-0021` continua `proposto`: a parte de ambiente Python próprio do site não foi
   decidida aqui.

## Consequências

- O que se perde: reprovação automática de caminho citado inexistente, de alvo de teste inventado, de
  `uses:` sem SHA, de imagem sem digest, de pasta sem `area/*` e de contagem divergente.
- O que fica coberto sem o gate: link e âncora pelo build estrito do Zensical, `cargo clippy`/`test`,
  `pytest` do CLI, `actionlint`, Dependabot e os workflows de rótulo e de frescor de imagem.
- O nome do check `gate-docs` no CI não muda: o ruleset de `develop` exige esse nome. Mudar o CI é
  entrega separada e não foi feita nesta.

## Alternativas

| Alternativa | Por que não |
|---|---|
| Manter o gate como está | 6.483 linhas e 185 testes para uma árvore em enxugamento; o custo de manutenção já superava o valor medido |
| Manter só 4 domínios (`caminhos`, `alvos`, `pinos`, `rotulos`) | Era a opção do meio; o dono decidiu pelo corte completo |
| Manter o build em `wyd_ops/docs/build.py` | Contradiz a regra de o site validar e montar a si mesmo |

## Como verificar

- `ls wyd-ops/src/wyd_ops/gate` → inexistente.
- `grep -rn "wyd_ops.gate\|wyd_ops\.docs" wyd-ops/src wyd-ops/tests` → nenhum resultado.
- `make doc-build` → monta o site; link quebrado ou âncora inexistente reprovam com `strict = true`.
- `make doc-serve` → prévia local.
