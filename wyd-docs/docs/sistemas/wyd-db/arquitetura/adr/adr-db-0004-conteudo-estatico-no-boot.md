# ADR-DB-0004 — Conteúdo estático validado no boot (adoção da decisão `0009` do legado)

> Pergunta: \"por que a `0.1.0` valida (ou não) o catálogo estático no boot, e como isso se verifica?\"
> Público: Arquitetura, `wyd-db`, `wyd-server` e operação
> Dono: equipe do `wyd-db` (com aprovação de arquitetura)
> Base: `deprecated/docs/arquitetura/adr/0009-conteudo-estatico.md`; `planejamento-0.1.0/wyd-db/lacunas.md` (seeds `#192`–`#197` bloqueados); `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md`
> Revisado em: 2026-12-05

**Estado:** proposto (2026-12-07) — aceito em 2026-12-06; sem implementação concluída (issue #399 aberta) — **adota** a decisão do `deprecated` (`0009`, nível 4, `H`), aprovada pelo dono em 2026-12-06.
**Implementação:** [#399](https://github.com/lucascantarelli/wyd/issues/399)

## Contexto

O `ADR-0009` do `deprecated` (aceito) decidiu que o **conteúdo estático é validado no boot** do serviço
(`H`: leitura do ADR do legado). A `0.1.0` **não** registrou equivalente: nenhum documento novo valida o
catálogo no boot, e as seeds `#192`–`#197` do `wyd-db` seguem bloqueadas (`V`, 2026-12-05).

Medição (`V`, 2026-12-05):

| Fato | Medição |
|---|---|
| Validação de catálogo no boot | **nenhum** documento novo em `planejamento-0.1.0/` ou `crates/` declara a regra |
| Seeds bloqueadas | `#192`–`#197` em `planejamento-0.1.0/wyd-db/lacunas.md` |
| Runner de migrations | `ADR-DB-0002`/`ADR-DB-0003` (schema, não conteúdo) |

## Decisão

A `0.1.0` **propõe adotar a validação de conteúdo estático no boot**: o serviço recusa subir com
catálogo incompleto ou inconsistente, e a validação é parte do contrato de `/ready` (ou do passo de seed),
não um passo manual posterior. Enquanto não houver evidência (`V`), a regra segue `H`.

## Consequências

- **Positivas:** falha de catálogo vira erro de operação explícito, não runtime silencioso; alinha com
  o runner de migrations (`ADR-DB-0002`) que já trata schema ausente como erro.
- **Negativas/custos:** subir ambiente limpo exige seed válido antes do `/ready` verde; pode atrasar
  o primeiro boot em desenvolvimento.
- **O que muda nos outros sistemas:** `wyd-server` consome um catálogo que já foi validado; `wyd-portal`
  deixa de assumir conteúdo presente sem verificação. Nenhum contrato de fio muda.

## Alternativas consideradas

| Alternativa | Por que não |
|---|---|
| Validar só em CI, não no boot | empurra a falha para produção; o legado recusou isso |
| Não validar e confiar na seed | é o estado atual, sem registro; seeds bloqueadas continuam bloqueadas |
| Validar no `wyd-server` em vez do `wyd-db` | divide o dono do conteúdo; o `wyd-db` já é dono do schema e da seed |

## Como verificar

```bash
# 1. a regra ainda não está em vigor (prova do estado atual)
grep -rn 'valida.*conteúdo\|valida.*catalogo\|catalog.*boot' crates/ planejamento-0.1.0 --include='*.rs' --include='*.md' | grep -v 'adr-db-0004'   # sem saída relevante

# 2. seeds bloqueadas que fechariam a lacuna
grep -n '#192\|#197' planejamento-0.1.0/wyd-db/lacunas.md
```

A decisão entra em vigor quando existir documento/teste que recuse boot com catálogo inválido. Até lá,
a prova é o item 1 vazio.

## Referências

- `deprecated/docs/arquitetura/adr/0009-conteudo-estatico.md` — decisão substituída (nível 4, `H`).
- `planejamento-0.1.0/wyd-db/lacunas.md` — seeds `#192`–`#197` bloqueadas.
- `ADR-DB-0002`, `ADR-DB-0003` — runner e migrations fora do boot.
- Índice: `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md` §2.1.
