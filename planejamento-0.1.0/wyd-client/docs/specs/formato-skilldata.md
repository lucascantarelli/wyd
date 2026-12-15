# `SkillData.bin` — 248 registros de 96 B (XOR `0x5A`)

> Pergunta: "qual é o layout medido de `SkillData.bin`, campo a campo, sem copiar o conteúdo do cliente?"
> Público: pesquisa (RE), `wyd-client`, curadoria do `wyd-db` e QA
> Dono: equipe do `wyd-client`
> Base: `docs/specs/requisitos.md` (`RF-CLI-007`); `registro-do-cliente.md`; `docs/specs/formato-itemlist-e-itemname.md`
> Revisado em: 2026-12-03

**Estado:** proposto (2026-12-03) — estrutura e domínios medidos (`V`). Nenhum byte, nome ou registro do
cliente é copiado nesta página; os exemplos são valores numéricos isolados usados para provar o domínio.

## 1. Identidade e contêiner

| Medida | Valor | Prova |
|---|---:|---|
| Tamanho | **23.812 bytes** | `stat` |
| `sha256` | `e25eb8ed6bdc7ddc7a4eaf883a0972d880e45854d6ff25cb98cba2e3b0e6a7d2` | `sha256sum` (2026-12-03) |
| Região codificada | **23.808 bytes** | `124 × 192` |
| Registros | **248 × 96 bytes** | `23.808 ÷ 96` |
| Cauda | **4 bytes** | `23.812 − 23.808` |
| Codificação | XOR `0x5A` nos 23.808 B de dados | os 248 registros decodificados têm domínios coerentes; a cauda não é XOR |

`23.808 = 124 × 192` e `192 = 2 × 96`. O arquivo é lido como **124 blocos de 192 B**, cada um com dois
registros de 96 B. A leitura alternativa (248 registros contíguos de 96 B) produz os mesmos limites;
o bloco de 192 B é a unidade que explica o total sem sobra.

## 2. Ocupação

| Medida | Valor |
|---|---:|
| Registros totais | 248 |
| Registros não vazios | **151** |
| Registros vazios | 97 |
| Blocos com dado | 76 de 124 |
| Blocos ocupados | 0–51 e 100–123 |
| Blocos vazios | 52–99 |

Um registro é "não vazio" quando pelo menos um dos 96 B decodificados é diferente de zero. O bloco 0
tem dado; não há cabeçalho de arquivo separado. Os dois registros de um bloco não são
necessariamente ambos não vazios.

## 3. Registro de 96 B

Todos os campos multibyte são **little-endian**. Os nomes `f00`… são posições medidas, não nomes de
domínio: esta página não atribui significado de negócio a nenhum campo.

### 3.1 Campos de 4 B em `@0..@44`

| Offset | Campo | Tipo | Não zero | Distintos | Domínio medido (não zero) | Exemplos |
|---:|---|---|---:|---:|---|---|
| 0 | `f00` | `u32` | 149 | 54 | 24…360 | 24, 48, 66, 84, 72, 81, 90, 224 |
| 4 | `f01` | `u32` | 54 | 6 | 1…6 | 3, 4, 1, 6, 2, 5 |
| 8 | `f02` | `u32` | 100 | 50 | 10…800 | 15, 20, 10, 105, 30, 53, 75, 140 |
| 12 | `f03` | `u32` | 98 | 22 | 1…1.200 | 3, 1, 5, 15, 25, 2, 4, 9 |
| 16 | `f04` | `u32` | 57 | 8 | 1…13 | 5, 3, 6, 1, 4, 2, 13, 8 |
| 20 | `f05` | `u32` | 51 | 11 | 1…12 | 4, 1, 3, 2, 8, 7, 6, 5 |
| 24 | `f06` | `u32` | 48 | 37 | 1…2.000 | 5, 13, 75, 190, 15, 40, 60, 1 |
| 28 | `f07` | `u32` | 9 | 7 | 3…46 | 17, 20, 22, 23, 12, 46, 3 |
| 32 | `f08` | `u32` | 9 | 7 | 2…160 | 75, 2, 10, 100, 160, 7, 50 |
| 36 | `f09` | `u32` | 52 | 38 | 1…48 | 1, 14, 13, 24, 36, 3, 7, 2 |
| 40 | `f10` | `u32` | 36 | 14 | 1…255 | 2, 10, 7, 60, 1, 15, 90, 3 |
| 44 | `f11` | `u32` | 64 | 12 | 1…600 | 3, 600, 2, 1, 60, 5, 30, 25 |

### 3.2 Campos de 2 B em `@48..@62`

Os quatro primeiros offsets são dois pares de `u16`; `@52`, `@54`, `@60` e `@62` são zero em todos os
registros não vazios. A relação entre o primeiro e o segundo `u16` de cada par **não é uniforme**:
em 79 dos 151 registros não vazios o segundo valor não é o primeiro deslocado em 8 bits. Por isso a
página mede os dois valores, sem tratá-los como um único campo empacotado.

| Offset | Campo | Tipo | Não zero | Distintos | Domínio medido (não zero) |
|---:|---|---|---:|---:|---|
| 48 | `f12` | `u16` | 151 | 14 | 2…1.797 |
| 50 | `f13` | `u16` | 151 | 9 | 512…6.144 |
| 52 | — | `u16` | 0 | 0 | 0 |
| 54 | — | `u16` | 0 | 0 | 0 |
| 56 | `f14` | `u16` | 151 | 13 | 2…1.797 |
| 58 | `f15` | `u16` | 151 | 8 | 512…6.144 |
| 60 | — | `u16` | 0 | 0 | 0 |
| 62 | — | `u16` | 0 | 0 | 0 |

### 3.3 Campos de 4 B em `@64..@92`

| Offset | Campo | Tipo | Não zero | Distintos | Domínio medido (não zero) | Nota |
|---:|---|---|---:|---:|---|---|
| 64 | `f16` | `u32` | 29 | 4 | 1…4 | enum pequeno |
| 68 | — | `u32` | 0 | 0 | 0 | sempre zero |
| 72 | `f17` | `u32` | 48 | 1 | 1 | flag |
| 76 | `f18` | `u32` | 106 | 6 | 1…13 | enum pequeno |
| 80 | `f19` | `u32` | 6 | 1 | 1 | flag |
| 84 | `f20` | `u32` | 27 | 4 | 1…4 | enum pequeno |
| 88 | `f21` | `u32` | 50 | 1 | 1 | flag |
| 92 | `f22` | `u32` | 36 | 1 | 1 | flag |

"Enum pequeno" e "flag" descrevem apenas a cardinalidade medida; não atribuem nome ao domínio.

## 4. Cauda de 4 B

Os quatro bytes após `@23.808` são `40 3f 18 00` (raw; não passam pelo XOR). O valor little-endian é
`0x00183F40`. Não há evidência de que seja um campo de registro, um contador ou um checksum; a cauda
não é usada em nenhuma conclusão desta página e não foi incluída nos 248 registros.

## 5. O que esta página fecha e o que não fecha

- **Fecha (`V`):** tamanho, hash, XOR, 124 blocos de 192 B, 248 registros de 96 B, limites de todos os
  campos, domínio numérico e ocupação.
- **Não fecha:** o significado de negócio de `f00`…`f22`, a razão da cauda de 4 B e a relação entre os
  dois `u16` dos pares. Nenhum desses pontos é necessário para copiar o layout para o `wyd-db`; todos
  ficam sem nome de domínio em vez de receberem um nome inventado.
- **Fora de escopo:** escrever o seed `0017`; a decisão de seed está fechada em `LCLI-06`
  (2026-12-03) e não é antecipada por esta página.

## 6. Reprodução

```sh
sha256sum wyd-client/files/client/SkillData.bin
```

A leitura dos campos foi feita sobre os 23.808 B decodificados com XOR `0x5A`, em registros de 96 B,
com inteiros little-endian. O hash e as contagens acima são a prova (`V`) desta página.
