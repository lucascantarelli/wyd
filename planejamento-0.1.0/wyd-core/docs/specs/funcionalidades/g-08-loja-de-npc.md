# G-08 — Loja de NPC e diálogo no fio

> Pergunta: "de onde vêm o catálogo e o preço da loja, e como a compra não furta o jogador?"
> Público: Produto, arquitetura, desenvolvimento e QA
> Dono: `wyd-core` (regra) + `wyd-db` (catálogo)
> Base: `planejamento-0.1.0/wyd-core/lacunas.md` (`LCORE-13`); `planejamento-0.1.0/wyd-db/lacunas.md` §9; `planejamento-0.1.0/checklist-aceite-donos.md` §3
> Revisado em: 2026-12-27

**Estado:** aceito (revisado em 2026-12-21; regra de preço decidida em 2026-12-27). A decisão de
2026-12-06 (`LCORE-13`) fica **supersada quanto à fonte de dados**: valem `content.npc_shop_item`, `content.item_catalog.base_price` e
`game.item_price` (override global por item). A mesma revisão separa **exibição** de **compra/venda**:
`merchant = 1` abre lista tipo 1 e compra/vende; `merchant = 19` abre lista tipo 3, só para exibição,
sem compra/venda (V no OpenWYD); `merchant = 2` abre o baú da conta (`UpdateCargoCoin` + `SendItem`
com `inv_type = 2`, referência OpenWYD `openCargo`), também sem compra/venda. `game.npc_shop`, preço por
mercador, estoque por item e reposição por timer ficam rejeitados. Implementação em 2026-12-27: lista e
diálogo mínimo, `Buy`/`Sell` com preço e transação atômica e abertura do baú da conta (`wyd-server`,
`wyd-core` e `wyd-db`), com o que falta de captura marcado `H` em §5.

## 1. Escopo decidido

A oferta de cada NPC vem de `content.npc_shop_item` (V); o preço-base vem de
`content.item_catalog.base_price` (V) e `game.item_price` é somente override global por item, sem
`npc_id` (decisão de 2026-12-21; a forma atual da tabela em `0011` é anterior à decisão e será
remodelada em migração futura). Não há `game.npc_shop` nem estoque/reposição por timer no modelo
base (V na referência e no schema atual). A lista de loja é exibida para NPC com
`content.npc_definition.merchant IN (1, 19)`: `merchant = 1` abre lista tipo 1 e é o único que
compra/vende; `merchant = 19` abre lista tipo 3 apenas para exibição (V no OpenWYD); `merchant = 2` não
abre lista: envia a moeda e os itens do baú da conta para a janela de baú (`H` até a captura 7662). O
texto do diálogo vem do conteúdo e o servidor envia a string; validação de saldo no servidor com
transação atômica; `MSG_Shop*` e `MSG_Dialog*` mapeados de referência.

## 2. Requisitos

### RF-SHP-001 — Catálogo por NPC
- **Entrada:** NPC e item.
- **Saída:** oferta do slot (item, efeitos e quantidade do slot), sem preço nem estoque.
- **Aceitação:** só aparece o que `content.npc_shop_item` declara para aquele NPC. A lista de loja é
  servida para NPC com `content.npc_definition.merchant IN (1, 19)`: `merchant = 1` abre lista tipo 1;
  `merchant = 19` abre lista tipo 3, só para exibição, sem compra/venda (V no OpenWYD). Linha de
  `npc_shop_item` de outro NPC/monstro não é oferta de loja (V). Item fora do catálogo não é
  comprável; a curadoria das linhas sem catálogo ou com `base_price = 0` está registrada em
  `planejamento-0.1.0/wyd-db/lacunas.md` §9.

### RF-SHP-002 — Preço de compra e venda
- **Entrada:** item e operação.
- **Saída:** valor debitado ou creditado.
- **Aceitação:** a fonte é `content.item_catalog.base_price`; havendo linha em `game.item_price` para
  o `item_index`, ela é o override global (sem `npc_id`). Só `merchant = 1` compra e vende;
  `merchant = 19` não transaciona (V no OpenWYD). O cálculo é único, no servidor, e o cliente não
  envia preço. **Decisão de 2026-12-27:** a fórmula adotada é a da referência OpenWYD, marcada `H`
  até a captura 7662 — compra cobra o preço global (`base_price` ou override); venda = `price/4`,
  depois `/2` se `>10000` ou `2/3` se `>5000`; item com `EF_VOLATILE` (poções) não é vendido a NPC.

### RF-SHP-003 — Estoque e reposição (supersado em 2026-12-21)
- **Decisão:** não há estoque por item nem reposição por timer. `content.npc_shop_item.quantity` é a
  quantidade do slot (pilha), não saldo de loja (V); a compra não reduz a oferta do NPC (V no
  OpenWYD). `game.npc_shop` e o timer de reposição do texto de 2026-12-06 ficam rejeitados. Se
  estoque limitado for desejado depois, é regra de produto nova, com tabela própria e fora deste
  modelo.

### RF-SHP-004 — Compra atômica
- **Entrada:** compra com saldo suficiente.
- **Saída:** ouro debitado e item entregue.
- **Aceitação:** a compra só é aceita para NPC com `merchant = 1` (V no OpenWYD); débito e entrega
  acontecem na mesma transação; sem saldo, nada muda; duas compras simultâneas não deixam saldo
  negativo.

### RF-SHP-005 — Diálogo no conteúdo
- **Entrada:** interação com o NPC.
- **Saída:** texto enviado pelo servidor.
- **Aceitação:** o texto vive no conteúdo; o cliente só renderiza e não decide a árvore de diálogo.

### RNF-SHP-001 — Preço não vem do cliente
- **Critério:** o payload de compra carrega item e quantidade; qualquer preço enviado pelo cliente é
  ignorado.

## 3. Dados

`content.npc_shop_item` (PK `(npc_id, slot)`, slot 0..26, item, efeitos e quantidade) é a única fonte
da oferta por NPC (V); `content.npc_definition` é a fonte do NPC, da posição/gerador e do código
`merchant` (V; `1` exibe lista tipo 1 e compra/vende, `19` exibe lista tipo 3 só para exibição);
`content.item_catalog.base_price` é o preço-base (V); `game.item_price` é o override
global por `item_index` (decisão de 2026-12-21; a PK composta `(item_index, npc_id)` de `0011` será
substituída em migração futura, sem semear a tabela antes disso). O texto do diálogo é conteúdo
versionado, não linha de banco (hoje `crates/wyd-server/assets/npc/loja_dialogo.tsv`, `H` até a
captura 7662). A migração nasce depois desta página.

## 4. Fio e payloads

`MSG_Shop*` e `MSG_Dialog*` do cliente 7662, com offsets de referência por ora. Na referência,
`MSG_ShopList` leva `ShopType=1` para `merchant=1` e `ShopType=3` para `merchant=19`; `MSG_Buy` e
`MSG_Sell` só aceitam `merchant=1` (V no OpenWYD). Para `merchant=2`, `_MSG_ReqShopList` abre o baú da
conta com `UpdateCargoCoin` (`0x0339`, 57 B, `Coin@12`) e `SendItem` (`inv_type=2`, slots 0..127), como
`openCargo` do OpenWYD. A movimentação usa `TradingItem` (`0x0376`), `Deposit` (`0x0388`) e `Withdraw`
(`0x0387`) de 16 B (`MSG_STANDARDPARM`, `coin i32@12`, C→S) e responde com eco + `UpdateCargoCoin` +
`UpdateEtc` (moeda) ou eco + `SendItem` origem/destino (item); recusa de cargo envia `CloseCargo`
(`0x019C`, `MSG_STANDARD` 12 B, `HEADER.ID=30000`). A validação por captura entra quando a captura A1
existir (`H`).

## 5. Pendente de captura (`H`)

- Fórmula de compra/venda: regra OpenWYD adotada em 2026-12-27 (compra = preço global; venda
  `price/4`, `/2` se `>10000`, `2/3` se `>5000`; `EF_VOLATILE` não vendável), `H` no cliente 7662
  até a captura; offsets/ordem dos `MSG_Shop*` e `MSG_Dialog*` no cliente 7662.
- Lista tipo 3 para `merchant = 19` e recusa de compra/venda fora de `merchant = 1` no cliente 7662:
  `V` na referência OpenWYD; `H` no 7662 até captura.
- Lista de loja (`REQShopList`/`ShopList`) entregue em 2026-12-27: `quantity > 1` vira `EF_AMOUNT` (61)
  no primeiro par livre do `STRUCT_ITEM`, `slot` de `content.npc_shop_item` é o índice posicional de
  `MSG_ShopList` (0..26) e a fala mínima do NPC sai em `MessageChat` (`HEADER.ID` do NPC) com o texto
  do asset `assets/npc/loja_dialogo.tsv`; tudo `H` até a captura 7662.
- `Buy`/`Sell` entregues em 2026-12-27: respostas eco `Buy`/`Sell` (`ID 30000`), `UpdateEtc` (48 B,
  `Hold@12=0`, `Exp@16`, `Learn@24`, bônus, `Magic@38`, `Coin@40`), `SendItem` (`ID` do cliente) e
  `CloseShop` (`ID 30000`); slot posicional `0..26` da loja na compra (`my_inven_pos` carry `0..63`),
  `SendItem` de resync em slot ocupado, `Sell` com `my_type` equip `1..15`/carry `0..59`, itens proibidos
  `3193`/`3194`/`747`, volátil detectado pelo slug `ef_volatile` em `effect_names`, crédito saturado em
  `2_000_000_000`, `UpdateEquip` para equipar peça `< 8`, `cargo` e exceção Huntress; persistência com CAS
  de moeda/item (`SaveCharacterTrade`) e rollback em erro. Tudo `H` até a captura 7662 (layout/ordem de
  `UpdateEtc`, preço/override de venda, slot e `EF_VOLATILE` por slug).
- Baú da conta (`merchant=2`) entregue em 2026-12-27: `REQShopList` na vista envia `UpdateCargoCoin`
  (57 B, `Coin@12`, `HEADER.ID` do cliente) e depois `SendItem` (`inv_type=2`, slots 0..127) para cada
  item ocupado de `game.vault_item`; a moeda vem de `game.account_wallet.coin` (0 se ausente). Layout,
  offsets, `HEADER.ID`, `inv_type` e ordem das respostas são `H` até a captura 7662 (OpenWYD
  `openCargo`).
- Movimentação do baú entregue em 2026-12-27: `TradingItem` troca slots de equip (0..15), mochila (0..59)
  e cargo (0..127); cargo exige `class==3 && learned_skill_mask & 0x2000` ou NPC `merchant=2` na vista,
  e a recusa envia `CloseCargo` (`0x019C`, header-only 12 B, `HEADER.ID=30000`, wire cru — fora do enum
  congelado). A mesma regra vale para `Deposit`/`Withdraw`: sem HT nem NPC `merchant=2` na vista,
  respondem `CloseCargo` sem ler nem persistir (revisão de 2026-12-27). `Deposit`/`Withdraw` movem moeda em `0..=2_000_000_000`; `coin=0`, mesmo slot, vazio e
  fora da faixa silenciam; inválidos respondem painel com texto do asset (hoje 10 chaves, incluindo
  `sem_espaco` da quest) e overflow no
  destino usa `LimiteDeDoisBilhoes`. Sem fusão de pilhas; requisitos de equipamento no `TradingItem`
  ficam `H`. Respostas, layout/offsets, textos, ordem (`eco` + `UpdateCargoCoin` + `UpdateEtc`; `eco` +
  `SendItem` origem/destino) e `CloseCargo` são `H` até a captura 7662 (OpenWYD `cargo.go`/Go).
- Formato do texto de diálogo aceito pelo cliente.

## 6. Evidência

- Decisão do dono em 2026-12-21 registrada em `planejamento-0.1.0/wyd-core/lacunas.md` (`LCORE-13`)
  e em `planejamento-0.1.0/wyd-db/lacunas.md` §9, com as medições do PostgreSQL de dev e da
  referência OpenWYD.
- Decisão de 2026-12-06 preservada no que não foi supersado (diálogo, atomicidade, payloads).
- OpenWYD (`7404db3`): `Source/Code/TMSrv/_MSG_REQShopList.cpp:51-55` envia `ShopType=1` para
  `Merchant == 1` e `ShopType=3` para `Merchant == 19`; `SendFunc.cpp` (`SendShopList`, linhas
  1477-1520) preenche `MSG_ShopList` com `Carry[]` e `ShopType`; `_MSG_Buy.cpp:55-59` e
  `_MSG_Sell.cpp:105-109` rejeitam `Merchant != 1` (`V`).
- Prova futura: teste de compra/venda com saldo, de concorrência e de item fora do catálogo.
- Implementação de 2026-12-27: `wyd-core::aplicacao::comercio::salvar_comercio_personagem` com
  `Operacao::SaveCharacterTrade`; `wyd-db` lê `content.item_catalog.base_price` e o override global de
  `game.item_price` (linha mais recente por `updated_at DESC, npc_id` até a migração `0041`) e grava
  moeda e slot com CAS e rollback; testes de domínio, core e CPSock em loopback verdes (`wyd-server` lib
  398, contrato 21; `wyd-core` sessão 17; `wyd-protocol` lib 75). O teste PostgreSQL da UoW foi executado
  contra PostgreSQL 17 descartável (40 migrations como `wyd_migrator`): 1/1 verde em 2026-12-27, sem
  divergência. Na abertura do baú
  (`merchant=2`, 2026-12-27), `wyd-db::core_repository::bau_da_conta` lê `game.account_wallet` e
  `game.vault_item` em uma única consulta SQL (`LEFT JOIN`, mesmo snapshot) e `SessoesDoCanal::carregar_bau`
  chama `RepositorioSessao::carregar_bau` uma vez em `BauDeConta` para o CPSock; testes de loopback
  (`testes_visibilidade/loja_bordas.rs`) e sistema (`tests/sistema/npc_bau_pg.rs`, skip sem DSN; suíte
  `wyd-server` lib 404 + contrato 21, `wyd-protocol` lib 76 + contrato 34). Movimentação do baú
  (2026-12-27): `payload/bau.rs` (`Deposit`/`Withdraw`, 16 B; 40 layouts), `dominio::bau`,
  `Operacao::SaveCargoCoin`/`SaveCargoItem`, `wyd-db` transacional (`commit/bau.rs`/`personagem/bau.rs`),
  CPSock em loopback (`testes_visibilidade/{bau,bau_item}.rs`, 10 testes) e PostgreSQL
  (`bau_movimento_pg`, 3 testes); moeda e item incrementam `character.version` (`character_touch_version`).
  Depósito/saque validam quantia e saldo antes de ler e usam `carregar_moeda_do_bau` (só a moeda);
  `TradingItem` valida lugares/slots antes de `carregar_item_do_bau` (consulta só o slot de
  `game.vault_item` envolvido, sem moeda nem outros slots); a abertura usa `carregar_bau`/`bau_da_conta`
  em uma leitura só. O contrato de `CargoCoinSave`/`CargoItemMove` e de
  `Operacao::SaveCargoCoin`/`SaveCargoItem` (`wyd-core` e `porta/bau.rs`) declara o incremento de
  `game.character.version` e `ItemResumo.flags` no CAS/persistência, fora do fio. `bau_movimento_pg` cobre
  também CAS de moeda no saldo do baú e de item no destino com origem válida, no baú (flags) e no destino
  do baú, sempre com todos os campos do item (`qty`, `refine`, `ancient`, `gem_effect`, `gem_value` e
  `flags`) e `version` intactos. Contra PostgreSQL 17 descartável (40 migrations),
  `npc_bau_pg` + `bau_movimento_pg` passaram 4/4 (`npc_bau_pg` agora cobre `carregar_bau` combinado e
  `carregar_item_do_bau` por slot); suíte `wyd-server` lib 435 + contrato 21, `wyd-protocol` lib 77 +
  contrato 34, `wyd-core` 20 lib + 50 unidade, `wyd-db` lib 122 + guarda 3.
- Bordas de `ShopList` e `npc_loja_pg` (2026-12-27): `testes_visibilidade/loja_bordas.rs` cobre 3
  bordas de `ShopList` em loopback (loja sem itens com 27 slots zerados; `quantity > 1` com os três
  efeitos ocupados não acrescenta `EF_AMOUNT`; `item_index=256` serializa `sIndex` em dois bytes), 3
  testes de abertura do baú e 1 teste de `Buy`/`Sell` com `merchant=2`
  (`buy_e_sell_com_merchant_2_recusam_com_painel_sem_persistir`: painéis de recusa de `merchant != 1`
  sem persistir e sem quadros extras; 7 testes no arquivo). O módulo `tests/sistema/npc_loja_pg.rs` (`--features pg`, 2 testes) passou 2/2 contra
  PostgreSQL 17.12 descartável (40 migrations como `wyd_migrator`, sete seeds, 6.704 linhas em
  `content.npc_shop_item` lidas como `wyd_game`, boot fail-closed com banco inexistente), sem
  divergência; antes estava só compilado/no caminho de skip. O filtro `bau` de `tests/sistema` também
  passou 4/4 (`npc_bau_pg` + 3 de `bau_movimento_pg`) contra PostgreSQL 17 descartável. O teste PostgreSQL
  da UoW de comércio em `wyd-db/tests/sistema/core_repository.rs` passou 1/1 no mesmo PostgreSQL 17
  descartável (40 migrations como `wyd_migrator`), sem divergência. O terceiro teste de
  `bau_movimento_pg` (`operacoes_do_bau_com_linha_ausente_esperam_o_lock_da_conta`) cobre a corrida de
  linha ausente: `travar_sessao_e_personagem` trava sessão, conta (`FOR NO KEY UPDATE`), personagem e
  depois carteira/slots; com a conta bloqueada em outra transação e `lock_timeout`, moeda e item
  devolvem `Unavailable { retryable: true }` sem criar carteira/slot nem alterar `character.version`, e
  concluem após o rollback.
- Leitura consistente e por slot do baú (2026-12-27): `AdaptadorCore::bau_da_conta` lê moeda e itens
  numa única consulta SQL com `LEFT JOIN` (mesmo snapshot; carteira ausente vira `0`, itens sem
  carteira continuam visíveis, baú vazio é `BauDeConta::default()`), chamada por
  `SessoesDoCanal::carregar_bau` via `RepositorioSessao::carregar_bau`. `carregar_itens_do_bau` e
  `itens_do_bau` foram removidos; `TradingItem` consulta só os slots `LugarDoItem::Bau` de origem/destino
  por `carregar_item_do_bau` → `AdaptadorCore::item_do_bau` (SELECT por slot, sem moeda nem outros slots).
  Protocolo (`TradingItem`, `UpdateCargoCoin`, `SendItem`, `CloseCargo`) inalterado. Loopback `bau_item`
  (7, incluindo bau↔bau lendo `[7, 9]`), `loja_bordas` (abertura com uma leitura combinada e nenhuma
  separada) e PostgreSQL `npc_bau_pg` (combinada, por slot presente/ausente, carteira sem itens, itens
  sem carteira e vazio). Suíte: `wyd-server` lib 435 + contrato 21, `wyd-protocol` lib 77 + contrato 34,
  `wyd-core` 20 lib + 50 unidade, `wyd-db` lib 122 + guarda 3; PostgreSQL 17 descartável (40 migrations)
  filtro `bau` 4/4. Sem migração nova, sem commit/push e sem alteração de CI.
- Repetição e concorrência do baú/comércio (2026-12-27): depois de `VersionConflict` ou
  `Unavailable { retryable: true }`, a cena é ressincronizada por
  `selecao/resync.rs::recarregar_apos_conflito` (`SessoesDoCanal::recarregar_personagem` +
  `CentralDeCena::sincronizar_inventario`) em moeda, item, compra e venda. Loopback cobre `Buy` repetido
  no mesmo slot (reenvia `SendItem` sem novo débito), `Sell`/`TradingItem` repetidos sem segundo efeito e
  a tentativa seguinte à ressincronização; PostgreSQL concorrente confirma um vencedor e um
  `VersionConflict` em compra, depósito e movimento, sem saldo negativo, item duplicado ou `version`
  extra. Repetições de `Deposit`/`Withdraw` e troca entre slots ocupados continuam indistinguíveis de
  comando legítimo porque o protocolo não tem request id; o CAS limita o efeito, sem mudar o fio.
- **Decisão — CAS como única proteção contra repetição (2026-12-27, `V`):** manter o CAS no
  servidor sem heurística de deduplicação no CPSock. `Deposit`/`Withdraw` (16 B) levam só o header de
  12 B e `coin: i32`; `TradingItem` (20 B) leva `dest_place`, `dest_slot`, `src_place`, `src_slot` e
  `warp_id`; nenhum dos dois carrega request id, sequência ou estado esperado, e `Header.id`/`key_word`
  são índice de conexão/ofuscação, não sequência (`payload/bau.rs`, `payload/inventario.rs`,
  `modelo/cabecalho.rs`). O TCP entrega cada pacote uma vez; um pacote que chega duas vezes foi enviado
  duas vezes pelo cliente, e as respostas (`UpdateCargoCoin`, `UpdateEtc`, `SendItem`) não têm confirmação
  de recebimento. Guardar o último comando e ignorar repetição quebraria comandos legítimos: dois
  depósitos iguais seguidos são válidos enquanto houver saldo, e `TradingItem` entre slots ocupados é
  swap, então o mesmo pacote repetido restaura o estado original, indistinguível de um swap de volta
  deliberado. Cache por janela de tempo é critério arbitrário e rejeita comandos legítimos. Deduplicar
  com segurança exige o cliente enviar id de requisição, o que muda o CPSock e fica fora desta frente;
  até lá o CAS garante consistência (uma gravação vence, conflito não aplica nada, cena ressincronizada)
  e não promete execução única para repetições sequenciais.
- **Ordem dos comandos por sessão (revisão de 2026-12-27, `V`):** o CPSock atende uma conexão por
  thread e `selecao::manter` lê e processa um frame por vez; não existe trava extra por `SessionId` (a
  versão anterior com `ComandosDaSessao` foi removida na revisão por ser redundante). O estado
  compartilhado entre sessões continua protegido pelos locks de `CentralDeCena` e pelo CAS do banco.
  Testes de loopback já enviam comandos em sequência e conferem o estado resultante; `wyd-server` lib
  462 e contrato 21 verdes.
- **Contadores e logs de CAS (2026-12-27):** `MetricasDeOperacoes` (`infra/metricas_operacoes.rs`) publica
  no `/metrics` `wyd_server_cas_conflicts_total`, `wyd_server_cas_resync_failures_total` e
  `wyd_server_cas_retries_total`, todos com o label `operacao` (`moeda`, `item`, `compra`, `venda`).
  `recarregar_apos_conflito` conta `VersionConflict`, loga `result=operacao_version_conflict` e, após
  qualquer erro transitório, marca a sessão e a operação; a próxima tentativa da mesma operação que
  chega à persistência conta `retries` e loga `result=operacao_retentativa` com `personagem`. Falha ao
  reler ou sincronizar a cena conta `resync_failures` e mantém os logs
  `result=personagem_resync_ausente`/`result=personagem_resync_recusado` com `motivo`, `personagem` e
  `operacao`. `ServiceMetrics` compartilha o mesmo registro com `RedeCpsock`; 3 testes unitários em
  `metricas_operacoes.rs` (retry por operação e limpeza por sessão) e 1 asserção em `metricas.rs`;
  `wyd-server` lib 449 e contrato 21 verdes.
- **Painel de CAS (2026-12-27):** o painel Grafana provisionado `wyd-cas-operacoes`
  (`wyd-ops/scripts/monitoring/grafana/provisioning/dashboards/wyd-cas-operacoes.json`) mostra três
  séries de taxa por `operacao` em janela de 5 min: `sum by (operacao) (rate(wyd_server_cas_conflicts_total[5m]))`,
  `sum by (operacao) (rate(wyd_server_cas_resync_failures_total[5m]))` e
  `sum by (operacao) (rate(wyd_server_cas_retries_total[5m]))`. O contrato `monitoramento` confere que
  as consultas usam métricas publicadas; `wyd-server` lib 449 e contrato 21 verdes.
- **Alertas Prometheus de CAS (2026-12-27):** `wyd-ops/scripts/monitoring/prometheus/alerts.yml`
  define `WydCasResyncFalhasSustentadas`
  (`sum by (operacao) (rate(wyd_server_cas_resync_failures_total[5m])) > 0`, `for: 15m`) e
  `WydCasPicoDeConflitos`
  (`sum by (operacao) (rate(wyd_server_cas_conflicts_total[5m])) > 0.1`, `for: 5m`), ambos com
  `severity: warning` e o label `operacao` no agrupamento. O contrato `monitoramento` confere as duas
  expressões no arquivo de regras; `wyd-server` lib 449 e contrato 21 verdes.
- **Propriedades de baú e comércio (2026-12-27):** `tests/sistema/bau_propriedade_pg.rs` gera
  sequências pseudoaleatórias determinísticas (3 sementes × 30 passos; gerador local, sem dependência
  nova) de `MoedaDoBau`, `MovimentoDoBau` e `TrocaDePersonagem` (compra/venda) contra PostgreSQL 17
  real e confere, a cada passo, que moeda total, multiconjunto de itens e `character.version` não
  perdem nem duplicam valor. Na variante com expectativa obsoleta, `VersionConflict` não altera estado
  nem versão e a versão final é a inicial mais um por operação aceita. `bau_propriedade_pg` 2/2 em
  PostgreSQL 17 descartável (40 migrations); `wyd-server` lib 449 e contrato 21 verdes.
- **Queda depois de persistir, antes da resposta (2026-12-27):** `testes_visibilidade/falha_bau_comercio.rs`
  e os filhos `repo.rs`, `bau.rs` e `comercio.rs` injetam `escritor_falho()` nos handlers
  `selecao::bau::tratar` e `selecao::comercio::tratar` depois da persistência e da atualização da cena:
  depósito, `TradingItem`, `Buy` e `Sell` persistem uma vez no `RepoDeFalha` (CAS real em memória com
  `version`/operações). A ordem seguinte por escritor saudável recupera o estado persistido; depósito e
  `Buy` também reconectam por novo login/sessão em loopback (novo `client_id`), leem a moeda persistida e
  continuam sem duplicar efeito, com moeda total e itens conservados. 4 testes; `wyd-server` lib 449 e
  contrato 21 verdes. Sem mudança de protocolo, migração, CI ou commit/push.
