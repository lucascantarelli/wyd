# Filtro por categoria da armaria — `RF-POR-022`

> Pergunta: "como o filtro por categoria do equipamento em `/personagem/[id]` decide o grupo de um item,
> o que a opção sem categoria faz com os itens sem `kind_slug`, e quanto custa cada opção?"
> Público: produto, `wyd-portal` e revisor
> Base: `docs/specs/requisitos.md` (`RF-POR-022`); `docs/roadmap/WYDPOR-F7.md` §Filtro (dono do mapa
> slot→categoria); `armaria-e-mercado.md` A5; banco da stack medido em 2026-12-11
> Revisado em: 2026-12-11

**Estado:** aceito (2026-12-11) — opção **A** adotada e implementada no PR #518, com o slot 15 na
quarta categoria (`especial`). A decisão foi tomada nesta sessão, pelo dono do produto, como
instrução de execução; a comparação fica registrada para quem reabrir o assunto.

## 1. Fronteira

**Cobre:** a regra que decide a categoria de um item equipado, o efeito da opção "sem categoria" e o
custo de cada opção.

**Não decide:** o mapa slot→categoria vigente — o dono é `WYDPOR-F7.md` §Filtro, e a tabela de §3 aqui
é leitura daquele bloco; a ordenação (`?ordem=`), já entregue; `?slot=` e `?grau=`, entregues em
2026-12-11 por `WYDPOR-F7.md` §Filtro, porque `RF-POR-022` pede as duas entradas.

## 2. O que o código faz hoje (`V`, 2026-12-11)

- O filtro roda **na memória**, sobre as linhas que a view já devolveu: no máximo **16**, porque
  `game.v_character_equipment` filtra `slot BETWEEN 0 AND 15` (`crates/wyd-db/migrations/0029_views.sql`,
  linhas 48–59). Não há consulta nova no caminho do filtro.
- A categoria vem do **slot**, não do catálogo: `SLOT_GROUPS` em
  `wyd-portal/src/app/personagem/[id]/page.tsx`.
- `?categoria=` fora do mapa e `?texto=` vazio não filtram nada; o E2E reprova se o parâmetro errado
  esconder item (`wyd-portal/tests/e2e/planejamento.mjs`, bloco F7).
- Com filtro, o resumo diz quantos dos 16 slots casaram; sem resultado, a página responde `200` com
  estado vazio.

## 3. O mapa slot→categoria vigente

**Dono:** `WYDPOR-F7.md` §Filtro. A tabela abaixo é a leitura daquele bloco, que por sua vez descreve
`SLOT_GROUPS`; mudar um dos três é mudar o filtro do jogador.

| Categoria | Slots | Observação |
|---|---|---|
| `armadura` | 0 capacete, 1 armadura, 2 calça, 3 luva, 4 bota | 5 slots |
| `arma` | 5 arma, 6 escudo | 2 slots |
| `acessorio` | 7 capa, 8 anel, 9 colar, 10 brinco, 11 cinto, 12 orbe, 13 asa, 14 montaria | 8 slots |
| `especial` | 15 item especial | 1 slot; nomeado em 2026-12-11 |

Soma: 5 + 2 + 8 + 1 = 16 slots agrupados, nenhum fora. “Todas” mostra os 16.

## 4. Os itens sem `kind_slug` (`V`, 2026-12-11)

Medido no banco da stack:

```sql
SELECT coalesce(kind_slug, '(nulo)') AS kind, count(*) FROM content.item_catalog GROUP BY 1 ORDER BY 2 DESC;
```

| `kind_slug` | Itens |
|---|---:|
| *(nulo)* | **1532** |
| `weapon` | 371 |
| `armor` | 360 |
| `boots` | 194 |
| `gloves` | 179 |
| `helmet` | 117 |
| `cash` | 97 |
| `material` | 95 |
| `quest` | 64 |
| `consumable` | 62 |
| `accessory` | 46 |
| `container` | 38 |
| `cloak` | 25 |
| `shield` | 22 |
| `ammo` | 12 |
| `cosmetic` | 6 |
| **total** | **3220** |

Três fatos que pesam na decisão:

1. **1532 de 3220 itens (47,6%) não têm `kind_slug`.** Categoria por tipo deixaria quase metade do
   catálogo sem grupo.
2. **`kind_slug` não é slot.** O catálogo não tem coluna de slot: o slot mora em
   `game.character_item` (`pk_character_item (character_id, slot)`, `ck_character_item_slot` 0–79). Um
   `accessory` pode estar no slot 8 ou no 14; quem sabe onde o item está é a linha do personagem.
3. **`kind_slug` cobre coisa que não é equipamento:** `cash` 97, `material` 95, `quest` 64,
   `consumable` 62, `container` 38, `ammo` 12, `cosmetic` 6 — 374 itens que nunca ocupam slot de
   equipamento. Um mapa tipo→categoria precisa decidir o que fazer com eles.

## 5. O que a opção “sem categoria” faz

A resposta depende de qual fonte define a categoria.

| Definição | “Sem categoria” contém | Efeito na tela |
|---|---|---|
| **por slot** (adotada) | nada: os 16 slots têm grupo | a categoria “sem categoria” deixa de existir; todo item tem grupo pelo slot, mesmo com `kind_slug` nulo |
| **por `kind_slug`** | os **1532** itens de `kind_slug` nulo | o item equipado some de Armadura/Arma/Acessório e aparece só em “Sem categoria”; podem ser até 16 linhas |
| **por `kind_slug` com queda para o slot** | nada some por falta de tipo | cada item pode cair em grupo diferente do slot (um `accessory` no slot 5 aparece em Acessório) |

No E2E, o item 9003 do bloco F7 tem `kind_slug` nulo: sob a definição por tipo ele só apareceria em
“Sem categoria”, e três asserções atuais (`?categoria=armadura` devolver o slot 1, `?categoria=arma`
manter o item não catalogado) mudariam de resultado.

## 6. Opções e custo

Custo medido em arquivos tocados; o esforço é estimativa (`P`) para um par de horas de trabalho.

| Opção | Regra | “Sem categoria” | Arquivos e testes | Esforço (`P`) | Risco |
|---|---|---|---|---|---|
| **A. Manter o slot** e dar nome ao que está fora **(adotada)** | categoria = grupo de slot | vira a quarta opção “Item especial”, com 1 slot | `page.tsx` (1 opção no `select`, ~15 linhas) + E2E (~5 asserções) + `WYDPOR-F7.md` §Filtro | baixo | item em slot 15 deixa de ser invisível ao filtro; nenhuma regra nova |
| **B. Tipo primeiro, slot como queda** | `kind_slug` mapeado; nulo cai no grupo de slot | vazia, porque todo item cai em algum grupo | `page.tsx` (~30 linhas, mapa tipo→categoria + queda) + E2E (~10) + página F7 | médio | dois itens iguais com categorias diferentes conforme o tipo esteja ou não catalogado |
| **C. Só `kind_slug`, com “Sem categoria”** | `kind_slug` mapeado; nulo fica sem grupo | os 1532 itens de tipo nulo | `page.tsx` (~25 linhas) + E2E (~12, o fixture 9003 muda de grupo) + F7 | médio | esconde 47,6% do catálogo de qualquer categoria; `cash`/`material`/`quest` precisam de destino |
| **D. Dois eixos** (grupo de slot **e** tipo) | dois `select` combinados por `AND` | os dois eixos podem ser “sem” | `page.tsx` (~60 linhas) + E2E (~20) + F7 + `RF-POR-022` (entrada muda) | alto | formulário com dois filtros para 16 linhas; exige emendar o requisito |

Nenhuma opção pede migration, view nova ou mudança no BFF: `kind_slug`, `grade` e `name` já vêm na
consulta atual de `armaria.ts`.

## 7. Recomendação

**Opção A, adotada em 2026-12-11.** Motivos, na ordem que pesa:

1. O slot é o dado provado da colocação; `kind_slug` falta em 1532 itens (47,6%) e não descreve
   posição.
2. A tabela tem no máximo 16 linhas: um segundo eixo (D) ou um mapa tipo→categoria (B/C) não paga o
   custo.
3. A é aditiva: o filtro entregue continua igual, e o slot 15 ganha nome em vez de ficar fora do
   formulário sem explicação.
4. Se o dono quiser o tipo como eixo, o caminho é um segundo filtro declarado (D), não trocar a
   fonte da categoria existente — o que evita mudar o resultado das categorias já provadas no E2E.

## 8. Decisão

**Aceita em 2026-12-11: opção A.** O dono do produto decidiu nesta sessão, como instrução de
execução: o slot 15 deixa de ficar fora do formulário e passa a ser a quarta categoria, `especial`.

- **Implementado no PR #518:** `SLOT_GROUPS` em `page.tsx` ganhou `especial` com o slot 15, o `select`
  de categoria passou a mostrar “Item especial”, e o E2E F7 cria um item no slot 15, exige
  `?categoria=especial` devolvendo só ele, o resumo “1 de 16 slots” e o rótulo no formulário.
- **Por que A:** o slot é o dado provado da colocação, e `kind_slug` falta em 1532 itens (47,6%).
- **Alternativas recusadas:** B e C (categoria por tipo) escondem ou trocam de grupo itens que o dado
  não classifica; D (dois eixos) não paga o custo para 16 linhas e mudaria a entrada do requisito.
- **O que fica fora desta decisão:** se o tipo virar eixo, o caminho é um segundo filtro declarado,
  com emenda de requisito, e não a troca da fonte da categoria. Nada aqui está pendente de aprovação.

`WYDPOR-F7.md` §Filtro cita a opção adotada e continua dono do mapa.
