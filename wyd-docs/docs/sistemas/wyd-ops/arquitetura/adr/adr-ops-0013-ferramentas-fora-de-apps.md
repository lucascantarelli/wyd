# ADR-OPS-0013 — Ferramentas fora de `apps/`: CLI no sistema dono, dentro do workspace único

> Pergunta: "por que a `0.1.0` não tem `apps/` como o `ADR-0028` do legado, onde ficam as ferramentas e como
> isso se verifica?"
> Público: Arquitetura, `wyd-ops`, `wyd-client` e revisores
> Dono: equipe do `wyd-ops` (workspace e árvore), com o dono do `wyd-client`
> Base: `ADR-0028` do `deprecated`; `ADR-OPS-0001` (workspace Cargo único, aceito em 2026-11-25); `Cargo.toml` da raiz;
> `wyd-client/tools/Cargo.toml`; `.github/workflows/ci.yml`; `wyd-docs/docs/sistemas/wyd-ops/estrutura-de-pastas-e-modulos.md` §3
> Revisado em: 2026-12-06

**Estado:** rejeitado (2026-12-06) — a divergência do `ADR-0028` do legado não foi adotada como ADR aceito (`AGENTS.md` §5, item 3). **Superado por [ADR-OPS-0020](adr-ops-0020-ratificacao-da-arvore-de-deploy-e-infraestrutura.md) (aceito em 2026-12-06), que ratifica a árvore atual.**

## Contexto

O `ADR-0028` do `deprecated` (aceito em 2026-11-12) decidiu que `apps/tools/` é o app de análise: uma CLI
**Node sem dependências** (`inventario`, `docs`, `zip-check`) com testes em `node --test`, reusando a
biblioteca de captura em `tools/` (`H`: leitura do ADR do legado). O motivo era ter uma porta de entrada
única para script de análise, geração e verificação, sem duplicar formato.

A `0.1.0` trocou o local e a linguagem da ferramenta sem registrar a troca:

| Fato | Medição (`V`, 2026-12-05) |
|---|---|
| `apps/` no repositório | **ausente** (`test -d apps` → falso) |
| Ferramenta de captura | pacote **`wyd-captura`** em `wyd-client/tools/`, 6 arquivos versionados, Rust |
| Vínculo com o workspace | `Cargo.toml` da raiz cita `wyd-client/tools` em `members` **e** `default-members` |
| Relatório do run | exceção declarada em `wyd-ops/scripts/notificacao/*.mjs` (Node), com teste em `wyd-ops/tests/unitario/` |
| Gate e regra de árvore | `wyd-ops` é dono de `deny.toml`, scripts de CI e do gate (Python); a árvore tem dono em `estrutura-de-pastas-e-modulos.md` §3 |

O `ADR-OPS-0001` (workspace Cargo único) é a decisão que sustenta o novo local: a ferramenta é um pacote
Rust com versão herdada, um `Cargo.lock` e as mesmas dependências internas do workspace.

## Decisão

**Rejeitada pelo dono em 2026-12-06:** a proposta de adotar a divergência do `ADR-0028` não virou ADR aceito
(`AGENTS.md` §5, item 3). A árvore descrita abaixo é o estado atual — `apps/` ausente, captura em
`wyd-client/tools/` (`wyd-captura`, membro do workspace) e operação/gate em `wyd-ops` — e foi ratificada pelo
`ADR-OPS-0020` (aceito em 2026-12-06); `apps/` não volta como pasta de crate nem de script, e recriá-lo reabre a divergência.

## Consequências

- **Positivas:** uma árvore só (`crates/` + o dono de cada ferramenta), um `Cargo.lock`, versão e dependências
  herdadas; a CLI de captura é testada pelo `cargo test` no job `cli / wyd-client / ubuntu-latest` do CI.
- **Negativas/custos:** qualquer script novo precisa de decisão de dono (o `apps/` do legado era um destino
  óbvio e barato); a exceção Node viva em `wyd-ops/scripts/notificacao/` precisa continuar declarada, senão
  vira o `apps/` disfarçado.
- **O que muda nos outros sistemas:** `wyd-client` ganha a CLI como ferramenta do sistema, não como app
  independente; `wyd-ops` continua dono do gate e do relatório. Nenhum contrato de fio muda.

## Alternativas consideradas

| Alternativa | Por que não |
|---|---|
| Recriar `apps/` para a CLI de captura | contraria `ADR-OPS-0001`: pacote fora de `crates/` exige exceção no workspace e `COPY` extra em imagem |
| Manter a CLI em Node, como no legado | perde o `cargo test`/`clippy` do gate e duplica o parsing que o `wyd-protocol` já tem em Rust |
| Criar um crate próprio de ferramentas dentro de `crates/` | o dono da ferramenta é o `wyd-client`, e a pasta do sistema já é o lugar do artefato (`estrutura-de-pastas-e-modulos.md` §3) |
| Manter como está e não registrar | é o estado atual: a troca existe sem decisão, e `0028` fica como decisão do legado sem resposta |

## Como verificar

```bash
# 1. não existe apps/
test -d apps && echo "apps/ existe" || echo "sem apps/"

# 2. a CLI é pacote do workspace, no dono
grep -n 'wyd-client/tools' Cargo.toml                       # members e default-members
grep -n 'name = "wyd-captura"' wyd-client/tools/Cargo.toml

# 3. a ferramenta passa pelo CI como pacote próprio
grep -n 'crate: wyd-captura' .github/workflows/ci.yml       # 1: job `cli / wyd-client`
cargo test -p wyd-captura --locked
```

O estado atual é: o item 1 imprime `sem apps/` **e** os itens 2 e 3 passam. Um `apps/` novo, ou uma CLI fora
do workspace, muda a árvore sem decisão registrada — o que esta ADR rejeitada não cobre; a árvore em vigor é
a do `ADR-OPS-0020`.

## Referências

- `deprecated/docs/arquitetura/adr/0028-*.md` — decisão substituída (nível 4, `H`).
- `ADR-OPS-0001` — workspace Cargo único, toolchain e versões.
- `ADR-OPS-0020` — sucessor; ratifica a árvore atual.
- `planejamento-0.1.0/wyd-0.1.0.md` §8 e `wyd-docs/docs/sistemas/wyd-ops/estrutura-de-pastas-e-modulos.md` §2.4 — onde mora cada artefato.
- Índice: `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md` §2.1.
