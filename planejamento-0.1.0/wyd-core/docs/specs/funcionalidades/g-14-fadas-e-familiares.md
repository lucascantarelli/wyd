# G-14 — Fadas e familiares

> Pergunta: "fada e familiar são o mesmo sistema, o que cada um faz e como evoluem?"
> Público: Produto, arquitetura, desenvolvimento e QA
> Dono: `wyd-core` (regra) + `wyd-sim` (bônus)
> Base: `planejamento-0.1.0/wyd-core/lacunas.md` (`LCORE-19`); `planejamento-0.1.0/wyd-ops/docs/planos/decisoes-abertas.md` §3
> Revisado em: 2026-12-07

**Estado:** aceito (2026-12-07). Escopo decidido pelo dono em 2026-12-06 (`LCORE-19`); sem código.

## 1. Escopo decidido

Fada e familiar são sistemas separados; o efeito é buff passivo mais bônus de drop; existe um slot
ativo por personagem; o companheiro persiste equipado e evolui por EXP e nível; os offsets de
`MSG_Companion*` ficam `H` até a captura.

## 2. Requisitos

### RF-CMP-001 — Dois sistemas distintos
- **Entrada:** companheiro do tipo fada ou familiar.
- **Saída:** regra aplicada ao tipo certo.
- **Aceitação:** fada e familiar têm definições e evolução próprias; um tipo não herda a regra do
  outro por acidente.

### RF-CMP-002 — Efeito passivo
- **Entrada:** companheiro ativo.
- **Saída:** bônus aplicado ao personagem.
- **Aceitação:** o bônus passivo entra pela cadeia de cálculo existente; o bônus de drop é aplicado
  na rolagem de drop, não no inventário depois do fato.

### RF-CMP-003 — Um slot ativo
- **Entrada:** equipar companheiro.
- **Saída:** um companheiro ativo por personagem.
- **Aceitação:** equipar um substitui o anterior; nunca existem dois ativos ao mesmo tempo.

### RF-CMP-004 — Evolução
- **Entrada:** EXP do companheiro e nível.
- **Saída:** nível e bônus atualizados.
- **Aceitação:** a evolução é por EXP acumulada, com nível máximo definido no conteúdo; o bônus
  acompanha o nível.

### RF-CMP-005 — Persistência
- **Entrada:** reconexão.
- **Saída:** companheiro ativo, nível e EXP restaurados.
- **Aceitação:** o companheiro equipado persiste; EXP e nível não são recomeçados.

### RNF-CMP-001 — Determinismo
- **Critério:** a evolução e o bônus são função do estado persistido; nenhum sorteio fora do RNG de
  paridade participa da evolução.

## 3. Dados

O companheiro é linha própria com tipo, nível e EXP; o ativo é referência no personagem. A definição
de cada tipo e seus bônus vivem no conteúdo.

## 4. Fio e payloads

`MSG_Companion*` do cliente 7662 fica `H` até a captura. O servidor é dono do bônus e da evolução.

## 5. Pendente de captura (`H`)

- Offsets e ordem dos `MSG_Companion*` no cliente 7662.
- Se o cliente desenha o companheiro em cena e com qual aparência.

## 6. Evidência

- Decisão do dono em 2026-12-06, registrada em `planejamento-0.1.0/wyd-core/lacunas.md` (`LCORE-19`)
  e em `planejamento-0.1.0/wyd-ops/docs/planos/decisoes-abertas.md` §3.
- Prova futura: teste de slot único, de evolução por EXP e de bônus de drop.
