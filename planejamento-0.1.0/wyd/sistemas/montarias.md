# Montarias — catálogo observado, sistema e hipóteses

> Pergunta: "quais montarias existem no cliente 7662, como o sistema funciona e o que está provado
> contra o que é hipótese?"
> Público: produto, `wyd-db`, `wyd-server`, `wyd-client` e QA
> Dono: `wyd` (catálogo e hipóteses); a regra de jogo é de
> [`g-13-montaria.md`](../../wyd-core/docs/specs/funcionalidades/g-13-montaria.md); o uso de item é de
> [`itens.md`](../itens.md)
> Base: `ItemList.bin` e `Itemhelp.dat` do cliente 7662, `crates/wyd-db/seeds/conteudo.sql` e banco
> local; sem fonte web (ver §5)
> Revisado em: 2026-12-30

**Estado:** proposto. O catálogo abaixo foi medido no cliente e no banco local. O sistema de jogo
(montar, status, durabilidade) segue a spec `G-13`; os valores de dano e dano mágico por montaria
**não** existem em nenhum arquivo local e ficam como **`H`**.

**Velocidade (`V`, 2026-12-30):** com montaria no `equip[14]`, o nibble baixo do `attack_run`
passa a `6` (ex.: `0x52` → `0x56`), o teto da referência OpenWYD `item.go:2560-2586` (montaria 6,
limite 1..6); o nibble alto é preservado. A regra está em `dominio/velocidade.rs`
(`VELOCIDADE_MONTADO = 6`, `attack_run_com_montaria`), é aplicada na seleção
(`resposta_selecao.rs`) e no mundo (`sessao_persistida/mundo.rs`).

## 1. O que existe no cliente e no banco

Cada montaria é um item de equipamento com `pos 0x4000` (slot 14) e efeitos
`ef_class`, `ef_grid` e, nas temporárias, `ef_notrade`. O `ItemList.bin` **não** guarda dano nem
dano mágico por montaria; os únicos valores próprios são `ef_class` (classe permitida), `ef_range`
(2 em terra, 5 nos dragões) e o nível de requisito.

### 1.1 Montarias permanentes e de evento (índices do `ItemList`)

| Índice | Nome | Nível | `ef_class` | `ef_range` | Observação |
|---:|---|---:|---:|---:|---|
| 315 | Porco | 0 | 22 | 2 | base |
| 316 | Javali_Doméstico | 72 | 22 | 2 | |
| 317 | Lobo_Doméstico | 96 | 27 | 2 | |
| 318 | Dragão_Menor | 96 | 16 | 2 | |
| 319 | Urso_Doméstico | 120 | 28 | 2 | |
| 320 | Dente_de_Sabre | 138 | 35 | 2 | |
| 321–330 | Cavalos (`Cavalo_*`, `Andaluz_*`, N/B) | 156–240 | 43 | 2 | linhas por reino |
| 331 | Fenrir | 240 | 42 | 2 | |
| 332 | Dragão | 240 | 16 | 5 | |
| 333 | Grande_Fenrir | 240 | 42 | 2 | |
| 334 | Tigre_de_Fogo | 306 | 51 | 2 | |
| 335 | Dragão_Vermelho | 306 | 52 | 5 | |
| 336–338 | Unicórnio, Pégasus, Unisus | 262 | 43 | 2 | |
| 339–341 | Grifo, Hipogrifo, Grifo_Sangrento | 306 | 53 | 2 | |
| 342–345 | Shire, Thoroughbred, Klazedale, Gullfaxi | 0 | 43 | 2 | cavalos de qualidade |
| 346 | Helriohdon | 138 | 35 | 2 | |

### 1.2 Itens vendidos, temporários e de criação

- **Temporárias por dias** (todas com `ef_notrade`): Shire `3980/3983/3986`, Thoroughbred
  `3981/3984/3987`, Klazedale `3982/3985/3988` para 3/15/30 dias.
- **Permanentes/evento**: `3989 Gullfaxi(30dias)`, `3990 Tigre_de_Fogo`, `3991 Dragão_Vermelho`,
  `3992 Dragão_Menor`, `3993 Dragão_Akelo`, `3994 Dragão_Hekalo`.
- **NPCs**: `Montarias_2` vende `3980`–`3992`; `Perzen_Normal`, `Perzen_Mistico` e `Perzen_Arcano`
  vendem `3981/3984/3987` (Thoroughbred) e `3982/3985/3988` (Klazedale) junto das esferas
  `4128/4129/4130 Esfera_da_Sorte(N/M/A)`. `Perzen_Mistico` liga `3988 Klazedale(30dias)` a
  `4129 Esfera_da_Sorte(M)`.
- **Crias e ovos**: `2300`–`2349` (`Cria_de_*`, `Ovo_de_*`), com incubação por `_MSG_UseItem`
  (`refino-auditoria.md`, `_MSG_UseItem.cpp:890-951`); ovos `2300`–`2329` (referência de incubação
  em +30).
- **Âmagos e ração**: âmagos `2390`–`2410` (sobem nível da montaria); ração `2395`–`2420`; poção de
  vida útil de montaria tipo cavalo `3315`/`3318` (+1, teto 60, `Itemhelp.dat`).

## 2. Regra de jogo (G-13, `H` até captura)

- Montar exige montaria equipada e viva; desmontar é sempre permitido; morte desmonta.
- A montaria pode ser usada em combate e aplica status pela cadeia de affects, sem tabela paralela
  de dano.
- O item tem durabilidade; durabilidade zero mata a montaria e impede novo equipar até recuperar.
- A montaria equipada persiste; a aparência vem do item.
- `MSG_Mount*` do cliente 7662 ainda não tem offsets mapeados (`g-13-montaria.md` §5).

## 3. O que o seed de dev faz hoje

`crates/wyd-db/seeds/personagens.sql` grava uma montaria no slot 14 de cada personagem oficial:

- `admin1` Mortal: `3988 Klazedale(30dias)` (temporária comprada com `Esfera_da_Sorte(M)` no
  `Perzen_Mistico`); o Arch de `admin1` **não** herda o item, porque o Arch nasce como outro
  personagem e não copia inventário (`banco_de_arch`).
- `3991 Dragão_Vermelho` em Foema/BeastMaster e `3990 Tigre_de_Fogo` em TK/Huntress.

A escolha por classe é **provisória (`H`)**: não há fonte local nem web com dano e dano mágico por
montaria. O seed serve para exercitar o slot 14; não afirma que essas são as "melhores" montarias.

## 4. O que falta implementar

- Handler de `MSG_Mount*` e montar/desmontar no servidor.
- Status da montaria na cadeia de affects e durabilidade/morte.
- `kind_slug` de montaria no catálogo (hoje `NULL` em `content.item_catalog`; ver
  `plano-seeds-dev.md`: não há onde gravar o tipo).
- Captura real de `F-montaria` depois do handler; hoje montaria não é cenário capturável
  (`programa-de-captura.md` §9.7).

## 5. Pesquisa externa em 2026-12-30

As tentativas de busca web (`web_search` e agente `researcher-web`) retornaram
`Web search is temporarily unavailable`. Não há fonte externa verificada nesta data. Os dados das
§1–§2 vêm do cliente 7662, do banco local e das referências `g-13-montaria.md`, `itens.md`,
`ongame-guia.md`, `quests.md` e `refino-auditoria.md`.
