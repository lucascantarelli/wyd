# Pedido de medição no cliente 7662 — mapa 0, mapa de destino e rotas Armia↔Noatun

> Pergunta: "o que o operador/QA precisa medir no cliente 7662 para o recorte mínimo de mapas e rotas decidido em 2026-12-21, e em que formato a medição volta?"
> Público: Curadoria de conteúdo, operador/QA do cliente 7662 e equipe do `wyd-db`
> Dono: equipe do `wyd-db` com a curadoria de conteúdo
> Base: `planejamento-0.1.0/wyd-db/docs/proposta-decisoes-mapas.md` §6; `planejamento-0.1.0/wyd-db/lacunas.md` §10.3–§10.4; `crates/wyd-db/migrations/0019_content_maps.sql`; `planejamento-0.1.0/wyd-db/migrations/0019_content_maps.md`; `planejamento-0.1.0/wyd-db/ddl-confirmado.md` §5.24; `planejamento-0.1.0/wyd-db/pedido-de-curadoria-dos-seeds.md` §4; `planejamento-0.1.0/wyd/sistemas/mundo.md` §2
> Revisado em: 2026-12-22

**Estado:** pedido atendido em **2026-12-22** (`V`): a medição local do cliente 7662 entregou o
recorte mínimo e ele foi conferido e escrito em `crates/wyd-db/seeds/conteudo.sql` — **1** linha em
`content.map_definition` (`map_id = 0`, `Armia`), **2** linhas recíprocas em
`content.teleport_route` (`0:2116,2100 ↔ 0:1044,1724`), **2** linhas novas em `content.content_source`
(total 14) e `content_version = 8`. §1–§5 ficam como registro histórico do pedido; o resultado está
em §6.

## 1. O que este pedido cobre

Executa a decisão do dono de 2026-12-21 (opção A, recorte mínimo, ordem conteúdo→servidor —
`proposta-decisoes-mapas.md` §6; `lacunas.md` §10.4). A medição é do cliente 7662; o `wyd-db` confere
e escreve o seed à mão depois da entrega. A ponte `dev-only` de `mapa-trocado` continua recusada, e
`ReqTeleport`/teleporte no servidor só começam depois de o lote de mapas+rotas estar em conteúdo e de
nova aprovação.

O recorte pedido tem **dois datasets**:

| Dataset | Linhas pedidas | O que é |
|---|---:|---|
| `map_definition` | 1 ou 2 | `map_id = 0` (mapa inicial) e, **somente se a medição provar um segundo mapa**, a linha do mapa de destino do primeiro par de rota; se o destino for o mesmo `map_id = 0`, fica só a linha `0` e a rota é `0→0` |
| `teleport_route` | 2 | par recíproco **Armia→Noatun** e **Noatun→Armia**, com IDs de mapa e coordenadas medidos no cliente 7662 |

**Já medido ou decidido (não reabrir):**

- `content.map_definition` e `content.teleport_route` têm **0 linhas** no banco e **0 `INSERT`** nos
  seeds; `content_version = 7` (`V`, `lacunas.md` §10.1).
- `map_id = 0` é o único valor distinto em `content.npc_definition` (6.111 linhas) e o mapa do ponto
  inicial `2096/2096`; a escala 4096×4096 está medida (`Field1616.trn` em 2096/2096;
  `AttributeMap.dat` 1.048.576 B = 1024×1024×4) (`V`, `lacunas.md` §10.1 e §10.3;
  `wyd-server/lacunas.md` §39).
- **Nenhum artefato medido liga `map_id` a nome, região ou arquivo de mapa**; `object.bin` foi
  refutado como tabela de nomes (`V`, `lacunas.md` §10.3; `wyd-client/docs/specs/formato-object.md`).
  O formato/conteúdo de `.map`, `.trn`, `minimap.dat` e `AttributeMap.dat` para nomes ou IDs segue `H`.
- O painel do cliente exibe `Localização: Armia` (`V`, `registro-do-cliente.md` §7.3.4 e §7.3.6): é
  **pista**, não prova de qual `map_id` corresponde a esse nome nem do valor de `name`.
- As coordenadas OpenWYD `(2116,2100) ↔ (1044,1724)` e os rótulos de cidade OpenWYD (`0 Armia`, …,
  `4 Noatum`) são só pista `H` (`lacunas.md` §10.3). **Não entram em `content` sem medição no 7662.**

**Fora deste pedido:** outros mapas ou rotas; sinalizadores/região/campos de rota sem prova; os 49
`world_item_seed`; `map_id` de `npc_definition`, `quest_step` ou `game.city`; colisão `G-10`/`LCORE-15`;
`map_id` em `game.character`; `ReqTeleport`, `Action Effect=1` e teleporte no servidor; `db-init`,
`wyd-ops`, DDL, seed, `content_source` e `content_version` (ficam para a escrita depois da entrega).

## 2. O que medir no cliente 7662

O operador/QA mede no cliente 7662 e registra **como** cada valor foi lido (arquivo do cliente ou
sessão real). Um valor sem prova vai para `ausentes.tsv` (§3.3) — não se copia OpenWYD, referência,
`H`, média nem valor "parecido". Print de tela não substitui tabela.

### 2.1 `map_definition` — `map_id = 0` e destino

Colunas na ordem do DDL (`0019_content_maps.sql`):

| Campo | O que medir | Formato e aceite |
|---|---|---|
| `map_id` | `0` para o mapa inicial (fixado pela decisão); provar no cliente qual evidência identifica a cena inicial `2096/2096` como `map_id = 0`. Para o destino: o `map_id` medido no cliente depois da troca; se for igual a `0`, não há segunda linha | inteiro `0..32767`; PK única |
| `name` | nome do mapa como está no cliente 7662 (texto exibido ou decodificado de artefato do cliente), com a origem declarada | texto não vazio, `1..64` caracteres após `btrim`; sem tradução nem normalização; se houver conversão de codificação, declarar em `source.txt` e entregar o texto decodificado. **Sem nome medido, nenhuma linha de mapa/rota é aceita e o bloqueio continua** |
| `region_id` | só se a medição ligar o mapa a uma linha existente de `content.region` (52 linhas com `name`, `x1`, `y1`, `x2`, `y2`) | inteiro igual a `content.region.id`; sem prova, deixar vazio no TSV (`NULL`) e registrar em `ausentes.tsv`; não inventar id nem retângulo |
| `is_pvp` | só com prova no cliente; sem prova, usar `false` (default do schema) e registrar em `ausentes.tsv` | `true` ou `false` |
| `is_safe` | idem `is_pvp` | `true` ou `false` |
| `is_dungeon` | idem `is_pvp` | `true` ou `false` |

- Linhas: `map_definition.tsv` tem **1 linha** (`map_id = 0`) quando o destino é o mesmo mapa, ou **2
  linhas** (`0` e o destino) quando a medição provar um segundo `map_id`. Ordem: `0` primeiro; o
  destino depois.
- Se o destino for um segundo `map_id` sem `name` medido, não escrever a linha dele nem as rotas (as
  FKs de `teleport_route` exigem mapa de origem e de destino em `map_definition`); registrar em
  `ausentes.tsv`.

### 2.2 `teleport_route` — par Armia↔Noatun (2 linhas)

Colunas na ordem do DDL (`0019_content_maps.sql`); `id` é `IDENTITY` do banco e **não** entra no TSV:

| Campo | O que medir | Formato e aceite |
|---|---|---|
| `from_map_id`, `from_x`, `from_y` | mapa e ponto de origem em que o cliente 7662 dispara a rota (zona de teleporte em Armia; portal de retorno em Noatun) | `map_id` inteiro `0..32767`; `x`/`y` inteiros `0..32767`, na escala do cliente (a escala medida do mapa é `0..4095`; se um valor vier fora dela, registrar sem arredondar nem limitar) |
| `to_map_id`, `to_x`, `to_y` | mapa e ponto em que o personagem aparece depois da troca (Noatun no sentido Armia→Noatun; Armia no sentido Noatun→Armia) | idem; medir os dois sentidos separadamente — o ponto de chegada em Armia pode não ser o ponto de partida da ida |
| `npc_id` | id do NPC que oferece a rota, **somente** se for um NPC medido em `content.npc_definition`; para zona de mapa/portal sem NPC, deixar vazio (`NULL`) e registrar em `ausentes.tsv` | inteiro existente em `content.npc_definition.id`; sem prova, vazio + `ausentes.tsv` |
| `coin` | custo em ouro do personagem (`game.character.coin`), se o cliente cobrar; se não houver prova, usar `0` (default) e registrar em `ausentes.tsv` | inteiro `>= 0` |
| `req_level` | nível mínimo exigido pelo cliente, se houver; sem prova, usar `1` (default) e registrar em `ausentes.tsv` | inteiro `>= 1` |
| `req_item_index` | índice do item exigido, se houver; deve resolver em `content.item_catalog`; sem item ou sem prova, vazio (`NULL`) + `ausentes.tsv` | inteiro `0..32767` ou vazio |
| `enabled` | `true` quando a rota está ativa no cliente; se não houver prova, usar `true` (default) + `ausentes.tsv`; só `false` com prova de rota desligada | `true` ou `false` |

- Linhas: exatamente **2** — Armia→Noatun primeiro, Noatun→Armia depois. O par é recíproco, mas
  origem, destino e coordenadas de cada sentido são medidos por si.
- A chave natural única é `(from_map_id, from_x, from_y, to_map_id, to_x, to_y, npc_id)` com
  `NULLS NOT DISTINCT`: as duas linhas não podem repetir a mesma chave.
- As coordenadas OpenWYD são pista `H`; o ponto entregue é o medido no cliente 7662. Se o gatilho for
  uma área e não um ponto, registrar o ponto de ativação efetivamente medido e explicar a área em
  `source.txt` (`observacao=`); não usar o centro de região.

## 3. Formato de entrega

Segue `pedido-de-curadoria-dos-seeds.md` §4: **uma pasta por dataset**, fora do repositório, com
três arquivos. Estrutura planejada:

```text
mapas/
  map_definition/
    map_definition.tsv
    source.txt
    ausentes.tsv
  teleport_route/
    teleport_route.tsv
    source.txt
    ausentes.tsv
```

**Sem arquivo no repositório:** os seis arquivos acima — nenhum está versionado hoje; a entrega vem
da curadoria/operador para o `wyd-db`.

### 3.1 TSV

- UTF-8 sem BOM, LF, tab como separador, primeira linha = cabeçalho; uma linha por entidade.
- Campos sem aspas, sem tab e sem quebra de linha internos; inteiros sem separador de milhar;
  booleanos `true`/`false` em minúsculas.
- Campo vazio **só** onde o DDL admite nulo (`map_definition.region_id`, `teleport_route.npc_id`,
  `teleport_route.req_item_index`); os demais recebem o valor medido ou o default do schema com a
  ausência registrada em `ausentes.tsv`.
- `name` no texto exato do cliente 7662 (com acento/espaço como no cliente), sem tradução nem
  normalização.

`map_definition.tsv` — cabeçalho exato:

```tsv
map_id	name	region_id	is_pvp	is_safe	is_dungeon
```

`teleport_route.tsv` — cabeçalho exato:

```tsv
from_map_id	from_x	from_y	to_map_id	to_x	to_y	npc_id	coin	req_level	req_item_index	enabled
```

### 3.2 `source.txt`

Um por dataset, texto com uma chave por linha:

```text
path=<caminho do artefato do cliente 7662 que prova o dataset>
sha256=<64 hex do mesmo artefato>
size_bytes=<tamanho em bytes do mesmo artefato>
row_count=<linhas de dados do TSV, sem o cabeçalho>
medido_em=<data/hora UTC, ISO-8601>
medido_por=<operador/QA que mediu>
cliente=7662
regra_de_decodificacao=<regra aplicada ao texto; "nenhuma" quando não houver>
```

- `path` usa a raiz do inventário do cliente (`client/...`, mesmo formato de
  `planejamento-0.1.0/wyd-client/inventario-arvore-cliente.tsv`) ou o identificador do artefato
  medido; `sha256` e `size_bytes` são obrigatórios e serão recalculados na conferência.
- Se um dataset depender de mais de um artefato do cliente (por exemplo, nome em um arquivo e
  coordenadas em outro), declare um artefato principal em `path`/`sha256`/`size_bytes` e os demais
  em linhas `artefato_extra=<path>;<sha256>;<size_bytes>`; se a prova vier de sessão real, informe a
  sessão e a pasta de evidência em `observacao=` e o artefato do cliente usado nas chaves acima.
- `row_count` é o número de linhas de dados do TSV: `1` ou `2` em `map_definition`;
  `2` em `teleport_route`.
- `regra_de_decodificacao` é obrigatória quando houver conversão de codificação; o nome entregue é o
  decodificado. Use `observacao=` para o método de leitura (sessão, tela, arquivo), sem segredo nem
  dado de jogador.
- Se os dois datasets saírem do mesmo arquivo de origem, `sha256`/`size_bytes` se repetem e `path`
  diz qual é o arquivo (§4, regra 6, do pedido de curadoria).

### 3.3 `ausentes.tsv`

TSV com cabeçalho exato:

```tsv
chave	motivo
```

- Chaves: `map_definition:<map_id>.<campo>` ou `map_definition:<map_id>.linha` (linha inteira
  ausente); `teleport_route:<from_map_id>-><to_map_id>.<campo>` ou
  `teleport_route:<from_map_id>-><to_map_id>.linha`.
- Motivo curto e verificável: `não existe no cliente 7662: <o que foi checado>` ou
  `não medido nesta coleta: <o que falta>`. Não escrever `0` por suposição nem valor "parecido".
- Sem ausências, entregar o arquivo só com o cabeçalho.
- Casos que exigem linha aqui: `region_id` não ligado, sinalizadores sem prova, `npc_id` de
  zona/portal sem NPC ou sem prova, `coin`/`req_level`/`req_item_index`/`enabled` sem prova, e
  qualquer campo cujo nome/id de mapa não tenha sido medido (nesse caso, sem linha de mapa/rota e o
  bloqueio continua).

## 4. Como o `wyd-db` confere

| Passo | O que confere | Reprova se |
|---:|---|---|
| 1 | cabeçalhos exatos, contagem e `row_count`: `map_definition` com 1 ou 2 linhas (sempre `map_id = 0`; destino só se distinto e provado), `teleport_route` com 2 linhas recíprocas | linha faltando, sobrando ou com `map_id` de destino inventado |
| 2 | recalcula `sha256` e `size_bytes` do artefato e lê `medido_em`, `medido_por`, `cliente=7662` | hash/tamanho divergente, data ausente ou cliente diferente de 7662 |
| 3 | chaves: todo `from_map_id`/`to_map_id` existe em `map_definition.tsv` entregue; `region_id` vazio ou existente em `content.region`; `npc_id` vazio ou existente em `content.npc_definition`; `req_item_index` vazio ou existente em `content.item_catalog` | chave órfã fora de `ausentes.tsv` |
| 4 | faixas e unicidade: `map_id >= 0`, `name` `1..64` após `btrim`, coordenadas `0..32767`, `coin >= 0`, `req_level >= 1`; `map_id` único; chave natural da rota única (`NULLS NOT DISTINCT`) | valor fora de faixa, nome vazio, `map_id` ou rota repetida |
| 5 | `ausentes.tsv` cobre todo campo sem prova; nenhum default foi usado como se fosse medido | ausência silenciosa ou valor estimado |
| 6 | só depois: o `wyd-db` escreve a seção de mapas/rotas em `crates/wyd-db/seeds/conteudo.sql`, a linha de `content.content_source`, a mudança de `content_version` de 7 para 8 e os documentos citados na decisão (plano em `lacunas.md` §10.6) | qualquer passo anterior falhar |

Se o `name` de um mapa não tiver fonte medida, nenhuma linha de mapa/rota é escrita e o bloqueio
continua (`proposta-decisoes-mapas.md` §6, item 2). A entrega não autoriza, por si, `ReqTeleport` nem
teleporte no servidor: isso exige o lote em conteúdo e nova aprovação.

## 5. O que este pedido não faz

- Não mede o cliente 7662, não entrega TSV/`source.txt`/`ausentes.tsv` e não escreve seed,
  `content_source`, migration, código ou teste.
- Não amplia o recorte: outros mapas, outras rotas, os 49 `world_item_seed`, `map_id` de NPC/quest/
  cidade, colisão `G-10`/`LCORE-15` e `map_id` em `game.character` ficam fora.
- Não altera `content_version`, `seeds/conteudo.sql`, `db-init`, `wyd-ops` nem CI; não reabre a opção
  B `dev-only` nem a ponte de `mapa-trocado`.
- Não decide `ReqTeleport`, `Action Effect=1` nem teleporte no servidor; esses ficam para depois do
  lote em conteúdo e de nova aprovação.
- Não faz commit nem push.

## 6. Resultado da medição (2026-12-22, `V`)

- **Mapa:** `content.map_definition` tem 1 linha: `map_id = 0`, `name = 'Armia'`, `region_id` nulo,
  `is_pvp`/`is_safe`/`is_dungeon` `false`. Nome medido em `client/UI/UIString.txt` (sha256
  `1906ca236025755a7647ce1fa42c1cce037c5d060ad443272e2514fa03d7e2cd`, 3.890 B; linha 27
  `Localização`, linha 37 `Armia`), confirmado por `client/UI/strdef.txt` (`_NN_Armia`) e pelo HUD
  da captura real `teleporte-012615`.
- **Rotas:** `content.teleport_route` tem 2 linhas recíprocas `0:2116,2100 ↔ 0:1044,1724`, com
  `npc_id`/`req_item_index` nulos, `coin = 0`, `req_level = 1` e `enabled = true`. Zonas medidas em
  `client/minimap.dat` (sha256 `76b9a9d9a4615ffbcb5e3efff879db8fda653eba2050e068006c54ec479037d2`,
  4.058 B: `Zona_de_Teleporte(Noatun)` em 2117/2101 e `Zona_de_Teleporte(Armia)` em 1045/1725);
  coordenadas do disparo/destino confirmadas nas capturas reais `teleporte-012615`
  (Noatun→Armia) e `teleporte-085843` (Armia→Noatun).
- **Sem segundo `map_id`:** o cliente usa um grid global 4096×4096; não foi medido outro `map_id`,
  por isso as duas rotas são `0→0` e os campos opcionais sem prova ficaram em default/NULL,
  registrados em `ausentes.tsv`.
- **Procedência e seed:** `content.content_source` tem 14 linhas (as 12 anteriores mais
  `client/UI/UIString.txt` e `client/minimap.dat`, `row_count` 1 e 2); o seed está na seção de
  mapas/rotas de `crates/wyd-db/seeds/conteudo.sql` e `content_version = 8`. Em PostgreSQL 17
  descartável, `seeds_pg` passou **7/7** e o alvo `sistema` **75/75** (0 falhas); a execução e os
  documentos atualizados estão em `lacunas.md` §10.6 e `docs/planos/registro-de-execucao.md`.
