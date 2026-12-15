# `object.bin` — 512 KiB contínuos, sem charset e sem tabela de nomes

> Pergunta: "`object.bin` é uma tabela de nomes de mapa com charset próprio, como o DoD supunha?"
> Público: pesquisa (RE), `wyd-client`, curadoria do `wyd-db` e QA
> Dono: equipe do `wyd-client`
> Base: `docs/specs/requisitos.md` (`RF-CLI-007`); `registro-do-cliente.md`; `docs/specs/formato-itemlist-e-itemname.md`
> Revisado em: 2026-12-03

**Estado:** proposto (2026-12-03) — medição (`V`) que **refuta** a premissa "nomes de mapa" do item
original do DoD. Nenhum byte ou imagem do cliente é copiado nesta página.

## 1. Identidade

| Medida | Valor | Prova |
|---|---:|---|
| Tamanho | **524.292 bytes** | `stat` |
| `sha256` | `525123610feee411f646302f0170c8780a0bb466e9d95f4111011e746eeee45b` | `sha256sum` (2026-12-03) |
| Dados contínuos | **524.288 bytes** | `512 × 1.024` = 512 KiB |
| Cauda | **4 bytes** | `524.292 − 524.288` |
| Cauda (raw) | `2d a2 63 a0` | valor little-endian `0xA063A22D`; papel não medido |

Não há cabeçalho de arquivo, tabela de offsets, terminador ou rodapé de texto antes da cauda. O bloco
de dados tem exatamente 512 KiB, uma potência de dois compatível com uma superfície de amostras
contínuas.

## 2. Testes de texto e charset

| Teste | Resultado |
|---|---|
| UTF-8 em 524.288 B | falha em `0xB1` na posição 0 |
| CP949 em 524.288 B | falha em `0xC9` na posição 6 |
| CP1252 em 524.288 B | falha em `0x8D` na posição 161 |
| Runs de `0x00` com 16 B ou mais | **0** |
| Valores de byte distintos | **256** (0…255) |
| Sequência de texto terminada em NUL | não encontrada |
| Nomes de mapa legíveis | não encontrados |

A ausência de runs de zeros e de uma sequência de texto decodificável exclui a leitura como tabela de
nomes; não há uma sequência de texto terminada em NUL. Os 256 valores de byte aparecem; o bloco é compatível com **amostras de 8 bits**,
não com um charset de texto.

## 3. Leitura como superfície

A visualização de um byte por amostra como **256 × 2.048** produz uma textura contínua; as divisões
**512 × 1.024** e **1.024 × 512** também são coerentes. Isso é compatível com um bitmap/atlas de 8 bpp,
mas **não prova** a largura, a altura nem a orientação: o arquivo não declara nenhuma das três. A única
medida fechada é o bloco contínuo de 524.288 B; a grade é uma hipótese de leitura, não um campo do
formato.

A cauda de 4 B não participa da superfície. Não há evidência de que seja checksum, tamanho ou versão;
por isso ela não recebe nome.

## 4. Consequência para o DoD

O item original pedia "`object.bin` (nomes de mapa) com codificação e charset provados". A medição
mostra que o arquivo **não é uma tabela de nomes** e **não tem charset**. O item foi corrigido para
registrar o que existe:

- **`V`:** 524.288 B contínuos, 4 B de cauda, ausência de texto decodificável e de terminador.
- **`H`:** a grade exata (largura × altura) e o papel da cauda; o que os nomes de mapa usam, se
  existirem em outro arquivo, não é respondido por esta página.
- **Não fazer:** inventar nomes, charset ou largura para "fechar" o item; repetir a busca de nomes em
  `object.bin`.

Se o produto precisar de nomes de mapa, a fonte tem de ser procurada em outro artefato do cliente ou
no protocolo; este arquivo não a fornece. Essa é uma correção de escopo, não uma lacuna de charset.

## 5. Reprodução

```sh
sha256sum wyd-client/files/client/object.bin
```

Os testes de decodificação e a contagem de bytes foram feitos sobre os primeiros 524.288 B; a cauda foi
lida separadamente. O hash e os limites acima são a prova (`V`) desta página.
