# `Mixlist.bin` — duas tabelas: 100 × 2.656 B e 100 × 64 B

> Pergunta: "qual é o layout medido de `Mixlist.bin` e quais pares de ingredientes ele contém?"
> Público: pesquisa (RE), `wyd-client`, curadoria do `wyd-db` e QA
> Dono: equipe do `wyd-client`
> Base: `docs/specs/requisitos.md` (`RF-CLI-007`); `registro-do-cliente.md`; `docs/specs/formato-itemlist-e-itemname.md`
> Revisado em: 2026-12-03

**Estado:** proposto (2026-12-03) — duas tabelas medidas (`V`); a primeira tem payload e pares fechados,
a segunda tem registros medidos mas fronteiras de campo ainda abertas. Nenhum nome ou receita do cliente
é copiado: os exemplos são valores numéricos isolados.

## 1. Identidade e divisão

| Medida | Valor | Prova |
|---|---:|---|
| Tamanho | **272.000 bytes** | `stat` |
| `sha256` | `a8bc95db01691287534f8287fc5e8ea70fbb412558674da6c23a6fc980821992` | `sha256sum` (2026-12-03) |
| Tabela A | **100 × 2.656 = 265.600 B** | `0…265.599` |
| Tabela B | **100 × 64 = 6.400 B** | `265.600…271.999` |
| Total | **272.000 B** | `265.600 + 6.400` |

A divisão é exata e não deixa cauda. A tabela A é a lista de receitas; a tabela B é uma segunda tabela
de 100 registros de 64 B, tratada em §4. Não há cabeçalho de arquivo separado.

## 2. Tabela A — 100 registros de 2.656 B

Cada registro tem **96 B de payload** e **2.560 B de preenchimento** `0xCD` (byte de área não
inicializada). O `stride` de 2.656 B é o que explica o tamanho da região; o preenchimento não é dado.

| Medida | Valor |
|---|---:|
| Registros | 100 |
| Registros com início de payload | 1–43 |
| Registros com payload não vazio | **42** (1–4 e 6–43) |
| Registro totalmente vazio | 5 (todo `0xCD`) |
| Registro 0 | 524 B iniciais zero, seguido de `0xCD`; não é receita |
| Registros 44–99 | preenchimento |

O payload útil é `@0..@95`. O primeiro byte `0xCD` de um registro vazio aparece em `@0`; em um registro
comum, o primeiro `0xCD` aparece em `@96`, o que fixa o limite do payload em 96 B.

### 2.1 Cabeçalho de 32 B (`@0..@31`)

Estatísticas sobre os 42 registros com payload não vazio. Valores são `u32` little-endian; os nomes
`h00`… são posições medidas, não domínios de negócio.

| Offset | Campo | Não zero | Distintos | Domínio medido | Exemplos |
|---:|---|---:|---:|---|---|
| 0 | `h00` | 32 | 8 | 0…68 | 68, 56, 54, 55, 67, 66, 0, 1 |
| 4 | `h01` | 22 | 5 | 0…28 | 19, 28, 25, 0, 13 |
| 8 | `h02` | 22 | 4 | 0…24 | 15, 13, 24, 0 |
| 12 | `h03` | 42 | 42 | 679…171.774.004 | 679, 3.200, 10.000, 10.023, 10.024, 10.025 |
| 16 | `h04` | 2 | 2 | 0…2.621 | 2.621, 0 |
| 20 | `h05` | 0 | 0 | 0 | — |
| 24 | `h06` | 42 | 11 | 46.333.952…62.521.344 | 46.333.952, 47.382.528, 48.300.032 |
| 28 | `h07` | 24 | 3 | 0…2 | 1, 2, 0 |

`h03` tem 42 valores distintos, um por registro; `h06` tem valores altos e não é um índice pequeno.
Nenhum dos dois recebe nome de domínio nesta página.

### 2.2 Oito pares de ingredientes (`@32..@95`)

O payload fecha em **8 slots de 8 B**: em `@32 + 8k` há um `u32` e em `@36 + 8k` outro `u32`, para
`k = 0…7`. O primeiro é o identificador do ingrediente; o segundo é o valor associado. A semântica do
segundo valor não é afirmada — ele pode ser quantidade, chance ou outro parâmetro; a página mede o par.

| Medida | Valor |
|---|---:|
| Slots | 8 por registro |
| Slots totais | 336 (42 × 8) |
| Slots não vazios | **153** |
| Identificadores distintos | 64 |
| Faixa do identificador | 1…5.337 |
| Valores distintos do segundo campo | 3 |
| Faixa do segundo campo (não zero) | 1…50.000.000 |

Exemplos de pares medidos, sem interpretação: `(1, 1)`, `(2, 0)`, `(5, 1)`, `(29, 0)`, `(673, 0)`,
`(2.441, 0)`, `(5.135, 1)`. Um slot `(0, 0)` é ausência de ingrediente; um identificador pode repetir
no mesmo registro. O registro 5 não entra nas contagens porque é todo `0xCD`.

## 3. O que a tabela A prova

- **`V`:** limite de 96 B, `stride` de 2.656 B, 100 posições, 42 payloads não vazios, 8 pares de 8 B por
  payload, domínio dos dois `u32` de cada par e contagem de slots.
- **Não provado:** o significado de `h00`…`h07` e do segundo valor de cada par; se o par é
  `(item, quantidade)` ou `(item, chance)`. Não há nome de receita no arquivo; qualquer nome teria de vir
  de outra fonte, e não é inventado aqui.
- **Não usado:** o preenchimento `0xCD` e o registro 0 não são receitas.

## 4. Tabela B — 100 registros de 64 B (`265.600…271.999`)

Os registros 1–34 têm dado; o registro 0 é vazio e 35–99 são preenchimento. A tabela não é uma lista de
pares de ingredientes: ela tem campos próprios em offsets fixos, mas o `0xCD` aparece em `@20` de todos
os registros com dado, e há bytes de dado depois desse ponto (`@24…@36`, `@48`, `@52`). Por isso a
fronteira de struct **não está fechada**; a leitura abaixo é por offset, não por um `struct` completo.

| Offset | Tipo | Não zero | Distintos | Domínio medido | Observação |
|---:|---|---:|---:|---|---|
| 0 | `u32` | 34 | 26 | 441…484 | identificador pequeno; 34 registros |
| 4 | `u32` | 34 | 5 | 1…7 | enum/contagem pequena |
| 8 | `u32` | 25 | 16 | 0…4.197.122.048 | inclui valores altos; não é índice |
| 12 | `u32` | 0 | 0 | 0 | sempre zero |
| 16 | `u32` | 0 | 0 | 0 | sempre zero |
| 20 | — | — | — | `0xCD` | região de preenchimento intercalado; não usar como campo |
| 24 | `u32` | 14 | 12 | 0…5.334 | dado após o preenchimento |
| 28 | `u32` | 13 | 11 | 0…5.337 | dado após o preenchimento |
| 32 | `u32` | 7 | 6 | 0…4.043 | dado após o preenchimento |
| 36 | `u32` | 7 | 6 | 0…4.043 | dado após o preenchimento |
| 40 | `u32` | 0 | 0 | 0 | sempre zero |
| 44 | `u32` | 0 | 0 | 0 | sempre zero |
| 48 | `u32` | 2 | 2 | 0…1 | flag |
| 52 | `u32` | 2 | 2 | 0…1 | flag |
| 56 | `u32` | 0 | 0 | 0 | sempre zero |
| 60 | `u32` | 0 | 0 | 0 | sempre zero |

**O que falta na tabela B:** a fronteira exata do registro e a semântica dos campos de `@24…@52`.
A tabela A já satisfaz o layout e os pares do DoD; a tabela B fica declarada como região residual, sem
ser confundida com a lista de receitas nem usada para escrever seed.

## 5. Reprodução

```sh
sha256sum wyd-client/files/client/Mixlist.bin
```

A leitura foi feita em `100` registros de `2.656` B e `100` registros de `64` B, little-endian. O hash,
os limites e as contagens acima são a prova (`V`) desta página.
