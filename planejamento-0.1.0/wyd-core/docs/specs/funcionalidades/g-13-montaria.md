# G-13 — Montaria

> Pergunta: "como a montaria entra na `0.1.0`, o que ela muda em combate e o que acontece quando morre?"
> Público: Produto, arquitetura, desenvolvimento e QA
> Dono: `wyd-core` (regra) + `wyd-db` (persistência)
> Base: `planejamento-0.1.0/wyd-core/lacunas.md` (`LCORE-18`); `planejamento-0.1.0/wyd-ops/docs/planos/decisoes-abertas.md` §3
> Revisado em: 2026-12-07

**Estado:** aceito (2026-12-07). Escopo decidido pelo dono em 2026-12-06 (`LCORE-18`); sem código. A
interação de status da montaria é o ponto que a implementação precisa especificar antes de codar.

## 1. Escopo decidido

A montaria entra na `0.1.0`; pode ser usada em combate, tem status e altera números do jogador; o item
tem durabilidade e a morte da montaria desmonta; a montaria equipada persiste e a aparência vem do
item; `MSG_Mount*` é mapeado do legado.

## 2. Requisitos

### RF-MNT-001 — Montar e desmontar
- **Entrada:** comando do jogador com montaria equipada.
- **Saída:** personagem montado ou a pé.
- **Aceitação:** montar exige montaria equipada e viva; desmontar é sempre permitido; morte do
  personagem desmonta.

### RF-MNT-002 — Números do jogador
- **Entrada:** montaria ativa.
- **Saída:** números alterados.
- **Aceitação:** a montaria aplica os status declarados no conteúdo; o cálculo é o da cadeia de
  affects, sem caminho paralelo; o cliente não calcula o número.

### RF-MNT-003 — Combate montado
- **Entrada:** combate com montaria ativa.
- **Saída:** dano e defesa com os status da montaria.
- **Aceitação:** montaria pode ser usada em combate; os status entram na mesma ordem da cadeia de
  dano; não existe tabela de dano separada para montado.

### RF-MNT-004 — Durabilidade e morte
- **Entrada:** uso e dano recebido.
- **Saída:** durabilidade reduzida e montaria morta.
- **Aceitação:** o item perde durabilidade pelo uso; durabilidade zerada mata a montaria; montaria
  morta desmonta o personagem e não pode ser equipada até ser recuperada.

### RF-MNT-005 — Persistência e aparência
- **Entrada:** reconexão.
- **Saída:** montaria equipada restaurada.
- **Aceitação:** a montaria equipada persiste; a aparência vem do item, não de campo livre editável.

### RNF-MNT-001 — Um caminho de cálculo
- **Critério:** os status da montaria entram pela cadeia de affects; nenhum módulo soma bônus de
  montaria por fora.

## 3. Dados

O item de montaria é linha de inventário com durabilidade; a montaria equipada é referência no
personagem. Nenhuma tabela nova é necessária, mas a decisão de persistência precisa caber no schema
de inventário existente.

## 4. Fio e payloads

`MSG_Mount*` do cliente 7662, com offsets do legado por ora. Montar, desmontar e morte são eventos do
servidor.

## 5. Pendente de captura (`H`)

- Offsets e ordem dos `MSG_Mount*` no cliente 7662.
- Lista de status que o cliente 7662 aplica à montaria e a ordem deles.

## 6. Evidência

- Decisão do dono em 2026-12-06, registrada em `planejamento-0.1.0/wyd-core/lacunas.md` (`LCORE-18`)
  e em `planejamento-0.1.0/wyd-ops/docs/planos/decisoes-abertas.md` §3.
- Prova futura: teste de montar/desmontar, de morte da montaria e de status na cadeia de dano.
