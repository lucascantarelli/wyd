# Gate e aceite: as duas regras no mesmo lugar

> Pergunta: "o aceite dos oito planos exige gate verde ou é ato documental, e o que muda em cada sistema em cada caso?"
> Público: donos dos oito sistemas, arquitetura, QA e `wyd-ops`
> Dono: arquitetura (registro) — a regra do aceite é do checklist; a do gate é da missão e do `wyd-ops`
> Base: [`decisoes-de-aceite-dos-oito-planos.md`](decisoes-de-aceite-dos-oito-planos.md) `Q17`; [`checklist-aceite-donos.md`](checklist-aceite-donos.md) §5 e §6.1; `wyd-db` §12 item 9; `wyd-admin` §10 item 8; `AGENTS.md` §9
> Revisado em: 2026-12-14

**Estado:** proposta (2026-12-14). Nada foi executado: nenhum gate, teste ou build rodou. A decisão
continua na `Q17`; esta página só junta as duas regras e mede o efeito.

## 1. As duas regras

| Regra | Texto | Onde está | A quem se aplica |
|---|---|---|---|
| R1 — aceite com gate verde | "o aceite pressupõe gate verde, não árvore vermelha" | `wyd-db` §12, item 9 | ao aceite de um plano de sistema |
| R2 — esta rodada não roda o gate | "não executar o gate" | missão desta rodada, "O que não fazer" | à rodada documental dos oito planos |

O `wyd-admin` segue a mesma linha do `wyd-db`: a saída de `P0` exige gate fast verde (§10, item 8) e a
fase `P5` exige gate full verde (§5, linha `P5`), e o aceite pressupõe a árvore que o plano descreve.

As duas regras não se contradizem no texto; elas respondem perguntas diferentes. R1 diz **o que** o
aceite exige. R2 diz **quando** o gate roda nesta rodada. O conflito aparece quando o aceite dos oito
é tratado como aceite de sistema: aí R1 pediria o gate agora, e R2 proíbe.

## 2. O que cada regra cobre

- **R1 vale para um plano de sistema que já tem código e gate próprio.** O `wyd-db` fechou em
  2026-12-12 com os nove itens da §12, e o gate verde foi um deles.
- **R2 vale para esta rodada.** Os oito planos são documento: não há código novo, migration ou
  workflow para o gate julgar. Rodar o gate agora julgaria a árvore de outros sistemas, não o plano.
- **O aceite da §6 do checklist é ato do dono sobre o documento**, não sobre a árvore. É por isso que
  o estado é `aceito com ressalva` e não `aceito`.

## 3. Opções

| Opção | O que acontece | Efeito |
|---|---|---|
| **A (recomendada)** | Aceite documental agora; o gate roda na fase `0` do sistema e no primeiro PR dela | respeita R2; o gate passa a ser critério de saída da fase `0`, como no `wyd-admin` `P0` |
| B | Gate verde antes do aceite de cada sistema | cumpre R1 ao pé da letra; contraria R2 e trava oito sistemas por um gate que não julga documento |
| C | Gate só no primeiro PR da fase `0`, sem esperar o aceite | meio-termo; o aceite fica sem prova e o PR carrega sozinho a primeira falha |

**Recomendada: A.** A fase `0` de cada plano já tem critério de saída observável. Colocar o gate lá
dá a R1 um lugar real, sem pedir à rodada documental uma prova que ela não pode produzir. B só faz
sentido se o dono quiser trocar R2 por R1; C deixa o aceite sem prova nenhuma.

## 4. O que muda para cada sistema

A coluna "gate hoje" diz o que o CI já roda para o crate. A coluna A e a coluna B dizem o que o dono
vê no aceite e na fase `0`.

| Sistema | Gate hoje | Com A (recomendada) | Com B |
|---|---|---|---|
| `wyd-core` | `fmt`, `clippy`, teste do crate, cobertura `cobertura / wyd-core` | aceita sem rodar; a `C0` abre com gate fast e teste verde como critério | o dono espera o gate antes de marcar a §1 |
| `wyd-net` | idem, `cobertura / wyd-net` | idem; a `N0` carrega o gate | idem |
| `wyd-protocol` | `fmt`, `clippy`, teste; **sem** job de cobertura | aceita; a `P0` fecha com gate e com a entrada de cobertura nova | idem, com a lacuna de cobertura ainda aberta |
| `wyd-server` | `fmt`, `clippy`, teste, `cobertura / wyd-server` | aceita; a `R0` carrega o gate | idem |
| `wyd-sim` | `fmt`, `clippy`, teste, `cobertura / wyd-sim` | aceita; a `S0`/`S1` carrega o gate e o piso de 90% | idem |
| `wyd-bots` | `fmt`, `clippy`, teste, `cobertura / wyd-bots` | aceita; a `B0` carrega o gate | idem |
| `wyd-launcher` | `fmt`, `clippy`, teste, `cobertura / wyd-launcher` | aceita; a `L0` carrega o gate | idem |
| `wyd-launcher-ui` | teste do crate; **sem** job de cobertura | aceita; a `U0` carrega o gate e a entrada de cobertura nova | idem, com a lacuna de cobertura aberta |

O que **não** muda em nenhuma opção: a matriz de auditoria, as metas de cobertura, as fases e o teto
de 300 linhas. A escolha mexe só em **quando** o gate entra.

## 5. Sequência com a opção A

1. O dono responde `Q1`–`Q17` e marca, por sistema, os doze itens da §6.1.
2. O sistema que tiver os doze marcados passa de `aceito com ressalva` para `aceito`.
3. A fase `0` daquele sistema começa e roda `uv run --project wyd-ops wyd-ops gate fast` e o teste do
   crate como critério de saída.
4. O primeiro PR da fase `0` roda o gate no CI, com os checks de sempre.
5. Se o gate reprovar, o defeito é da árvore, não do plano: o plano continua aceito e a fase `0` não
   fecha.

## 6. O que esta página não faz

- Não escolhe. A `Q17` foi respondida em 2026-12-14: opção **A** (aceite documental, gate na fase
  `0`). Esta página não altera essa resposta.
- Não roda nada. Os checks citados vêm de `.github/workflows/` e de `AGENTS.md` §9.
- Não afirma que o gate está verde. Nenhum run desta rodada foi lido.
- Não altera o `wyd-db` nem o `wyd-admin`: as duas regras deles ficam como estão.
