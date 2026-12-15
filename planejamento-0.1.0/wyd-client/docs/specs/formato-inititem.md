# `InitItem.bin` — layout e semântica provados (unidade de 8 B)

> Pergunta: "o que `InitItem.bin` guarda, com que codificação e qual é o papel de cada coluna?"
> Público: pesquisa (RE), arquitetura e curadoria do `wyd-db`
> Dono: equipe do `wyd-client`
> Base: `formato-itemlist-e-itemname.md` (faixa de slots); `../registro-do-cliente.md` §6.1 (evidência estática); `LCLI-07` (fechada em 2026-12-03)
> Revisado em: 2026-12-03

**Estado:** proposto (2026-11-27), medido e com semântica fechada (`V`, 2026-12-03) sobre o cliente
7662. A estrutura, a codificação e o papel das quatro colunas estão fechados: o servidor declara
`STRUCT_INITITEM` como `PosX`, `PosY`, `ItemIndex` e `Rotate`, e usa esses quatro valores para criar
itens no chão. A leitura anterior que tratou `c0`/`c1` como índices de item era **coincidência de
faixa** e está corrigida na §5. O único ponto que segue sem nome é o ângulo exato de `Rotate` para
`0…3`; ele não muda o papel da coluna nem bloqueia o seed de mundo.

## 1. Conta do arquivo

| Medição | Valor |
|---|---:|
| bytes | 768 |
| unidades de 8 B | **96** |
| resto (`768 mod 8`) | 0 |
| cabeçalho ou cauda | nenhum |

`768 = 96 × 8` fecha sem sobra e sem cabeçalho: a unidade de 8 B é a única divisão que explica o
arquivo inteiro.

## 2. Codificação: complemento byte a byte

O arquivo **não** é legível direto: cada byte está gravado como complemento (`byte ^ 0xFF`). Lido cru,
todo `u16` cai em `0xFF00…0xFFFF`; complementado, o mesmo `u16` cai em `0…4.103` — a faixa de slots do
`ItemList` (§3, `formato-itemlist-e-itemname.md`). A codificação é a mesma de `BASE_ReadInitItem` e
`BASE_WriteInitItem` no servidor (`Basedef.cpp:6507` e `:6536`).

## 3. Unidade de 8 B: quatro `u16`

Cada unidade entrega quatro `u16 LE` complementados, sem preenchimento e sem terminador.

| Coluna | Offset | Distintos | Mínimo | Máximo | Papel provado |
|---|---:|---:|---:|---:|---|
| `c0` | 0 | 49 | 64 | 4.061 | `PosX` |
| `c1` | 2 | 63 | 64 | 3.999 | `PosY` |
| `c2` | 4 | 26 | 457 | 4.103 | `ItemIndex` |
| `c3` | 6 | **4** | 0 | 3 | `Rotate` |

Fatos que fecham a leitura da unidade:

- **384 valores**, todos `< 6.500`; **nenhum** acima da faixa de slots do `ItemList`.
- **134 valores distintos** em `c0`…`c2` (49 + 63 + 26), mais os quatro de `c3`; 96 unidades, todas
  distintas entre si.
- `c2` tem nome em **96/96** linhas; é a única coluna que se comporta como índice de item.
- `c0`/`c1` ficam na faixa de coordenadas do mundo (`64…4.061` e `64…3.999`), não na faixa de slots
  de item; duas linhas nunca compartilham o mesmo par `(c0, c1)`.
- `c3` só assume `0, 1, 2, 3`; o servidor o chama de **`Rotate`** e o passa para `CreateItem`.

## 4. Ordem do arquivo

As linhas estão agrupadas por `c2`, não por `c0`: o valor 471 ocupa 12 linhas seguidas, depois 472
ocupa 2, 471 volta por 5, e então `1733`, `1734`, `1735` e `1736` ocupam 4 linhas cada. `c0` também
aparece em séries (217 e 161 por 6 linhas; 2.624 por 5). `c1` é quase sempre distinto de linha para
linha (91 séries em 96 linhas). Amostra das 12 primeiras unidades:

| Linha | `c0` PosX | `c1` PosY | `c2` ItemIndex | `c3` Rotate |
|---:|---:|---:|---:|---:|
| 0 | 217 | 215 | 471 | 1 |
| 1 | 217 | 221 | 471 | 1 |
| 2 | 217 | 227 | 471 | 1 |
| 3 | 217 | 151 | 471 | 1 |
| 4 | 217 | 157 | 471 | 1 |
| 5 | 217 | 163 | 471 | 1 |
| 6 | 161 | 215 | 471 | 1 |
| 7 | 161 | 221 | 471 | 1 |
| 8 | 161 | 227 | 471 | 1 |
| 9 | 161 | 151 | 471 | 1 |
| 10 | 161 | 157 | 471 | 1 |
| 11 | 161 | 163 | 471 | 1 |

O padrão dessas 12 linhas é um **produto cartesiano de duas coordenadas** (2 valores de `c0` × 6 de
`c1`) para o mesmo `c2`; é uma grade de posições, não uma tabela de combinação de itens.

## 5. O que o cliente mostra — e a correção de 2026-12-03

A medição de 2026-11-27 tratou `c0` e `c1` como índices de item porque muitos valores caem, por
coincidência, na faixa `0…6.499` do `ItemList`; a §5.7 antiga chegou a chamá-los de “equipáveis”. O
servidor mostra que essa leitura está errada:

| Teste antigo | Resultado | Leitura correta |
|---|---|---|
| `c0` resolvido contra `ItemList` | 63/96 com nome | `c0` é `PosX`; a resolução é coincidência de faixa |
| `c1` resolvido contra `ItemList` | 57/96 com nome | `c1` é `PosY`; idem |
| `c2` resolvido contra `ItemList` | **96/96** com nome | `c2` é `ItemIndex` |
| `c0` “equipável” | 58/96 | não é índice; a interseção não prova nada |
| `c1` “equipável” | 41/96 | idem |
| nomes iguais ao `minimap.dat` | 0 | o arquivo não é o registro do minimapa; é posição de item no chão |
| blocos `4 × 24` / `6 × 16` | todos distintos | não são grupos de classe; a ordem é por `c2` |

O que continua verdadeiro da medição anterior:

- `c2` é obrigatório e sempre nomeado; os 22 nomes distintos são estruturas de mapa (entrada de
  guilda, portas, canhão, torres, janela, runas, caça-níquel, etc.), coerente com itens de chão.
- `c2` não tem preço > 0 em 96/96; não é estoque de loja.
- `c3` tem distribuição 22 / 55 / 11 / 8; não é eixo de classe.
- as divisões `4 × 24` e `6 × 16` estão refutadas; a sequência por `c2` é a ordem do arquivo.
- `InitItem.bin` é espelho de `TMSRV/Run/InitItem.csv`, com quatro inteiros por linha (`%d %d %d %d`),
  como as strings do `WYD.exe` mostram na §5.1 anterior.

## 6. O que o servidor prova — `LCLI-07` fechada

A struct e o carregador do servidor estão no código legado de referência, mas o que se usa aqui é o
**nome e o caminho de uso** que o próprio servidor declara, não um valor de dado copiado:

| Fonte | O que declara |
|---|---|
| `deprecated/tmp/upstream/w2pp/Source/Code/Basedef.h:1188` | `STRUCT_INITITEM { short PosX; short PosY; short ItemIndex; short Rotate; }` |
| `deprecated/tmp/upstream/w2pp/Source/Code/Basedef.cpp:6507` | `BASE_WriteInitItem` grava `InitItem.bin` com XOR `0xFF` |
| `deprecated/tmp/upstream/w2pp/Source/Code/Basedef.cpp:6536` | `BASE_ReadInitItem` lê a cauda do `WYD.exe`, aplica XOR `0xFF` e para em `PosX <= 0` |
| `deprecated/tmp/upstream/w2pp/Source/Code/TMSrv/Server.cpp:7961` | para cada linha, copia `ItemIndex` para `Item.sIndex` e chama `CreateItem(PosX, PosY, &Item, Rotate, 1)` |

Consequência, toda `V`:

1. `c0` é **`PosX`** e `c1` é **`PosY`**; são coordenadas, não índices de item.
2. `c2` é **`ItemIndex`**; é o único índice de item da linha.
3. `c3` é **`Rotate`**; o servidor o entrega ao `CreateItem` como rotação do item no chão. O nome do
   campo está provado; o ângulo exato de cada valor `0…3` não é declarado nessa struct e fica aberto
   como detalhe visual, sem bloquear o seed.
4. As 96 linhas são itens de chão: cada linha é criada na posição `(PosX, PosY)` com o item `c2` e a
   rotação `c3`. Não é loja de NPC, inventário, classe nem registro de minimapa.

**`LCLI-07` fecha em 2026-12-03** com essa cadeia. O rótulo residual que a página anterior chamava de
“só o motor” está no próprio `STRUCT_INITITEM`; o único detalhe não nomeado é o ângulo de `Rotate`
`0…3`, que não altera o papel da coluna.

## 7. O que fica aberto (não bloqueia o seed)

| Ponto | Estado | Por quê |
|---|---|---|
| ângulo exato de `Rotate` `0…3` | `H` | a struct nomeia o campo, não a tabela de ângulos |
| mapa a que as coordenadas pertencem | `H` | o arquivo não carrega `map_id`; o servidor as usa no mapa em que sobe |
| se as 96 linhas são todas usadas no 7662 | `H` | o binário tem 96; o servidor lê até `PosX <= 0` e tem teto de 256 |
| origem editorial do CSV | `V` | o cliente é espelho de `TMSRV/Run/InitItem.csv`; o CSV não acompanha o cliente |

Nenhum desses pontos muda a semântica de `PosX`/`PosY`/`ItemIndex`/`Rotate` nem exige valor inventado
no seed de mundo.

## 8. Como reproduzir

1. Ler `wyd-client/files/client/InitItem.bin` e complementar cada byte (`^ 0xFF`).
2. Cortar em unidades de 8 B e ler quatro `u16 LE` por unidade (§3).
3. Conferir as contas: `768 = 96 × 8`; 384 valores, todos `< 6.500`; `c3 ∈ {0,1,2,3}`; 96 linhas
   distintas.
4. Conferir a semântica contra `STRUCT_INITITEM` e `CreateItem` nas fontes da §6.
5. Resolver `c2` contra os slots de `ItemList.bin` (§2 de `formato-itemlist-e-itemname.md`): 96/96
   nomeados; `c0`/`c1` são posições e não entram nessa resolução.

Nenhum conteúdo do cliente é copiado para o repositório além de exemplo pontual: a distribuição segue
congelada por decisão do dono em 2026-12-04 (`LCLI-05` fechada por uso, sem liberar distribuição). A
frente de decodificação fechou com `LCLI-06` e `LCLI-07` em 2026-12-03 (issue
[#230](https://github.com/lucascantarelli/wyd/issues/230), fechada); o requisito dono é
[`requisitos.md`](requisitos.md) (`RF-CLI-007`).
