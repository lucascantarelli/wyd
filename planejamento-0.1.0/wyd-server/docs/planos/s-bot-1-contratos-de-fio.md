# S-BOT-1 — contratos de fio por família (party, trade, guilda, loja pessoal, crafting/guerras)

> **Pergunta:** como cada família de convivência ganha payload, handler e prova no `wyd-server`
> antes de virar cenário no `wyd-bots`? **Público:** `wyd-server`, `wyd-protocol`, QA do
> `wyd-bots`. **Dono:** `wyd-server` + `wyd-protocol`; QA do `wyd-bots`; `wyd-db` quando houver
> persistência/migração. **Base:**
> [`populacao-de-bots-e-ia.md`](../../../wyd-bots/docs/planos/populacao-de-bots-e-ia.md) §5.3 e §8;
> [`lacunas.md`](../../lacunas.md) `LSRV-07`; [`lacunas.md`](../../../wyd-bots/lacunas.md) `LBOT-07`;
> [`lacunas.md`](../../lacunas.md) §48. **Revisado em:** 2027-01-01.
>
> **Estado: planejado (`P`), sem código alterado nesta rodada.** A ordem aceita é party → trade →
> guilda → loja pessoal → crafting/guerras. Nenhuma família vira cenário no `wyd-bots` antes da
> prova feliz/recusa/concorrência em loopback e, onde houver fio novo, do golden de captura.

## 1. Regra comum a todas as famílias

- **Não inventar layout.** `crates/wyd-protocol/src/payload/mod.rs` exige layout portado com fonte
  e mantém `UNVERIFIED` fora; `MSG_Trade` é hoje só candidato (`V`: `payload/comercio.rs`). Um
  pacote só entra depois de captura do cliente 7662 com segunda leitura ou de fonte documentada
  aceita pelo dono (`Basedef.h` sozinho não resolve divergência de tamanho).
- **Porta de fio primeiro, handler depois:** (1) captura/golden; (2) tipo em `wyd-protocol` com
  encode/decode e teste de bytes; (3) handler em `adaptador/entrada/cpsock/selecao/despacho.rs`
  chamando casos de uso existentes; (4) prova em loopback; (5) só então cenário no `wyd-bots`.
- **Loopback real:** dois ou mais sockets contra `wyd_server::adaptador::entrada::cpsock::atender`
  com `SessoesDoCanal` e repositório em memória determinístico; sem `sleep`, com barreira/timeout
  explícito. A prova de atomicidade em PostgreSQL real continua onde já existe
  (`tests/sistema/party_trade_pg.rs`) e cobre o que o dublê não cobre.
- **Recusa e concorrência são aceite:** cada família precisa provar caminho feliz, recusa por regra
  e uma disputa concorrente (dois pedidos/confirmações simultâneas, uma só conclui ou ambas são
  recusadas de forma explicada).
- **Limite de 300 linhas:** `despacho.rs`, `acoes.rs` e os módulos novos devem respeitar o teto do
  crate; handlers por família em módulos próprios dentro de `cpsock/`.
- **Limpeza no logout/desconexão:** hoje os casos de uso de party/trade existem, mas o caminho de
  logout/liberação do CPSock não chama `party_sair`/`troca_cancelar` (`V`). Cada handler novo
  inclui o gancho de limpeza e a notificação ao outro participante.

## 2. Situação das famílias

| Família | Opcodes gerados (`V`) | Payload no `wyd-protocol` | Regra/caso de uso no core/server | Estado |
|---|---|---|---|---|
| Party | `SendReqParty 0x037f`, `AcceptParty 0x03ab`, `CNFAddParty 0x037d`, `RemoveParty 0x037e` | não portado | `GruposDeParty`, `SessoesDoCanal::party_*`, chat party já atualizado | contrato `H`; regra pronta |
| Trade entre jogadores | `Trade 0x0383`, `QuitTrade 0x0384` | `MSG_Trade` candidato 156 B × 154 B (não portado) | `Trocas`, `OfertaDeTroca`, `troca_*`, atomicidade `party_trade_pg` | contrato `H`; regra pronta |
| Guilda | `GuildDisable 0x03a4`, `GuildBoard 0x03a5`, `InviteGuild 0x03d5`, `GuildReport 0x0427`, `GuildZoneReport 0x080d`, `GuildAlly 0x0e12`, `GuildInfo 0x0e13` | não portado | só seed/guildas para chat/visibilidade; sem caso de uso/handler | `H`; falta regra, persistência e contrato |
| Loja pessoal | `SendAutoTrade 0x0397`, `ReqTradeList 0x039a`, `ReqBuy 0x0398`, `CreateMobTrade 0x0363`; `ShopList 0x017c`, `REQShopList 0x027b`, `CloseShop 0x0196` | `ShopList`/`REQShopList`/`Buy`/`Sell` portados (NPC); pacotes de loja pessoal pendentes | gate de canal em `acoes.rs` (`verde`); sem estado/handler de loja pessoal | `H`; falta regra/estado e contrato |
| Crafting/forja | nenhum opcode identificado no catálogo gerado | não portado | só refino em plano/fila; sem regra de fio | `H`/`P`; fora do recorte até proposta |
| Guerras | `SendWarInfo 0x03a8`, `War 0x0e0e`, `GuildAlly 0x0e12`, `GuildInfo 0x0e13` | não portado | sem regra de guerra no core/server | `H`/`P`; fora do recorte até proposta |

## 3. Party (primeira família)

**Situação verificada (`V`):** `crates/wyd-core/src/dominio/party/mod.rs` tem `GruposDeParty` e
`ErroDeParty` (até 8 membros, convite com validade de 30 s, líder, transferência, expulsão);
`crates/wyd-server/src/aplicacao/sessao_persistida/social/party.rs` expõe `party_convidar`,
`party_aceitar`, `party_recusar`, `party_sair`, `party_transferir_lider`, `party_expulsar`,
`party_de` e `membros_da_party`; `party_aceitar`/`party_sair`/`party_expulsar` já atualizam o chat
e a presença (`atualizar_party_no_chat`, `anunciar_entrada_no_party`) e `ataque.rs` consulta
`membros_da_party`. Os opcodes estão gerados, mas não há payload, handler nem rota em
`selecao/despacho.rs`; `/p` em produção responde `SemParty` porque o vínculo nunca é criado.

**Payloads a portar — dependem de captura/golden (`H`):**
`SendReqParty` (convite; C2S), `AcceptParty` (aceite/recusa; C2S), `CNFAddParty` e `RemoveParty`
(S2C; entrada/saída/expulsão). O layout de cada um (campos, tamanhos, `client_tick`, `key_word` e
checksum) é desconhecido no `wyd-protocol`; **não preencher corpo por analogia**. A captura deve
cobrir, com dois clientes 7662: convidar, aceitar, recusar, sair, expulsar, transferir liderança e
mensagem `/p` recebida por membros e não recebida por quem está fora. Sem captura, os quatro
opcodes continuam fora do `payload/mod.rs`.

**Handler proposto:**
- Novo módulo `crates/wyd-server/src/adaptador/entrada/cpsock/social/party.rs` (dividido se passar
  de 300 linhas), roteado em `selecao/despacho.rs` somente quando houver sessão em cena; resolver o
  alvo por personagem/sessão na cena (`CentralDeCena`/`SessoesDoCanal`), nunca por login cru.
- `SendReqParty` → `party_convidar`; `AcceptParty` aceite/recusa → `party_aceitar`/`party_recusar`;
  saída/expulsão conforme o corpo capturado → `party_sair`/`party_expulsar`/`party_transferir_lider`;
  respostas `CNFAddParty`/`RemoveParty` para todos os afetados; recusa de regra vira `MessagePanel`
  com texto definido pelo dono, sem payload cru no log.
- No logout/desconexão, chamar `party_sair` e notificar os membros restantes; a transferência de
  liderança já é feita por `party_sair`.
- Não persistir party em banco nesta fase: o estado é o de `SessoesDoCanal` (memória do canal),
  como já ocorre nos casos de uso; a prova de banco existente continua sendo a de sessão/party.

**Provas em loopback:**
1. Feliz: sessões A e B em cena, convite A→B, aceite de B, ambos recebem `CNFAddParty`; A sai e B
   recebe `RemoveParty`; `/p` de A chega a B e não a C fora do grupo.
2. Recusa: convite a sessão inexistente/fora de cena, aceite sem convite, convite expirado (30 s
   com relógio falso do caso de uso), nono membro, expulsão por não líder — respostas tipadas ou
   `MessagePanel`, sessão continua viva.
3. Concorrência: dois convites/aceites simultâneos para o mesmo alvo com barreira; o estado final
   é consistente (um grupo, membros únicos) e nenhuma sessão fica travada.
4. Limpeza: logout de um membro no fio encerra a participação e notifica o outro; conectar de novo
   com a mesma conta depois do logout funciona.

**Dependência de captura/golden:** captura real dos quatro opcodes + `/p`; golden de bytes no
`wyd-protocol` antes de qualquer handler ser mesclado. Sem isso, a regra pura pode ser testada,
mas o cenário de party no `wyd-bots` permanece bloqueado.

## 4. Trade entre jogadores (segunda família)

**Situação verificada (`V`):** `crates/wyd-core/src/dominio/troca/` tem `Trocas` (pedido, sessão,
expiração), `OfertaDeTroca` (slots 0–63 + moeda) e `montar_troca` atômico;
`SessoesDoCanal` expõe `troca_pedir`, `troca_recusar`, `troca_aceitar`, `troca_ofertar`,
`troca_confirmar`, `troca_cancelar`, `moeda_reservada`; `troca_confirmar` grava pela porta
`aplicar_troca_entre_jogadores` e sincroniza a cena; `tests/sistema/party_trade_pg.rs` prova
sucesso, rollback, CAS divergente e duas tentativas simultâneas no PostgreSQL real. `payload/comercio.rs`
tem só o candidato de `MSG_Trade` (156 B, `Basedef.h:2435-2445`) contra 154 B do porte Go, marcado
não portado/`UNVERIFIED`; `comercio.rs` do servidor também o mantém fora.

**Payloads a portar — dependem de captura/golden (`H`):**
- `Trade 0x0383` (`MSG_Trade`, provável C2S/S2C de pedido, oferta e confirmação) — o layout
  candidato de 156 B não é portado; a captura precisa decidir 156 × 154, campos, ordem, `id`,
  `client_tick` e se o mesmo opcode carrega lados distintos.
- `QuitTrade 0x0384` — candidato a cancelamento/fechamento; confirmar no fio se é header-only 12 B
  ou tem corpo, e quem o envia em cada etapa.
- `SendAutoTrade 0x0397` fica na família loja pessoal (gate de `acoes.rs`), não em trade entre
  jogadores; não misturar os dois fluxos.
A captura mínima é de dois clientes 7662: abrir pedido, aceitar, ofertar item, mudar oferta,
confirmar dos dois lados, cancelar/`QuitTrade`, fechar janela e reabrir; guardar também o caso de
recusa (item inexistente/ocupado, moeda insuficiente, segundo pedido no mesmo alvo). Sem captura,
`MSG_Trade`/`QuitTrade` continuam sem tipo portado.

**Handler proposto:**
- Novo módulo `crates/wyd-server/src/adaptador/entrada/cpsock/social/trade.rs`, roteado em
  `selecao/despacho.rs` para sessão em cena; leitura do corpo só pelos tipos portados, nunca por
  offsets locais no handler.
- `troca_pedir`/`troca_recusar`/`troca_aceitar` na abertura; `troca_ofertar` com `OfertaDeTroca`
  montada a partir do payload (slots validados por `montar_troca`); `troca_confirmar` nos dois
  lados, tratando `Aguardando` e `Efetivada`; `troca_cancelar` em cancelamento e saída.
- Depois de `Efetivada`, reutilizar a persistência atômica e `sincronizar_troca_na_cena` já feitos
  em `social/troca.rs`; reservar moeda via `moeda_reservada` (já usado por
  `validar_moeda_nao_reservada`), sem novo estado de saldo.
- Respostas `Trade`/`QuitTrade` aos dois participantes conforme o layout capturado; recusa de regra
  vira `MessagePanel`; nunca logar itens, moeda ou payload cru; erro fecha a janela dos dois com
  `QuitTrade` quando a captura confirmar esse uso.
- No logout/desconexão, chamar `troca_cancelar` e notificar o outro lado; o `troca_cancelar` já
  devolve o outro participante para notificação.

**Provas em loopback:**
1. Feliz: A e B em cena com itens/slots e moeda no repositório em memória; pedido A→B, aceite,
   ofertas dos dois lados, confirmação de A (`Aguardando`) e de B (`Efetivada`), itens e moeda
   trocados no estado da cena e ambos recebem a resposta de fechamento.
2. Recusa: auto-pedido, alvo inexistente/fora de cena, sessão de troca inexistente, slot inválido,
   oferta após o outro cancelar, moeda reservada/insuficiente; nenhum item é movido.
3. Concorrência: duas tentativas simultâneas sobre o mesmo item (barreira) — uma conclui e a outra
   é recusada sem corromper oferta/saldo; duas confirmações simultâneas caem no CAS/rollback já
   coberto pelo `party_trade_pg`.
4. Limpeza: logout/desconexão de A durante a troca cancela e notifica B; reconexão não vê sessão
   órfã.

**Dependência de captura/golden:** captura e golden de `Trade`/`QuitTrade` resolvendo 156 × 154 B;
teste de bytes no `wyd-protocol`; a prova de atomicidade real continua em `party_trade_pg` (sem
`WYD_SERVER_TEST_URL`/DSN, o teste de sistema retorna sem rodar, então o loopback é a prova do fio
e o PG é a prova da transação). Até a captura, o cenário de trade no `wyd-bots` não existe.

## 5. Guilda (terceira família)

**Situação verificada (`V`):** o seed tem guildas para chat/visibilidade; os opcodes
`GuildDisable`/`GuildBoard`/`InviteGuild` existem gerados, mas não há payload, handler, caso de uso
em `SessoesDoCanal` nem persistência de membro/cargo no servidor. Só há leitura de seed.

**Próximo passo antes de código:** decisão de produto para o mínimo da família (por exemplo,
convidar, aceitar/recusar, sair, expulsar, transferir liderança, board e chat de guilda) e captura
com dois clientes 7662 de cada fluxo. Guildas podem exigir migration em `wyd-db` (membros, cargos,
convite pendente, líder); o dono do DDL é `wyd-db`, não o handler.

**Payloads/handlers propostos:** portar `InviteGuild`/`GuildBoard`/`GuildDisable` (e os de
relatório/info que forem usados no mínimo) após captura/golden; criar domínio puro de guilda em
`wyd-core`, casos de uso em `SessoesDoCanal` (ou módulo próprio) e handler
`cpsock/social/guild.rs`; respostas aos membros com o mesmo cuidado de notificação do party.

**Provas em loopback (depois do gate):** convite→aceite com `InviteGuild`/board; recusa de
não líder/não membro; saída/expulsão e transferência com notificação; concorrência de dois
convites/aceites para o mesmo alvo; logout remove presença sem deixar membro fantasma; chat de
guilda só para membros. **Dependência:** captura/golden + decisão de produto + possível migration
`wyd-db`; enquanto faltar qualquer uma, a família fica `H` e sem cenário no `wyd-bots`.

## 6. Loja pessoal (quarta família)

**Situação verificada (`V`):** `acoes.rs` já aplica gate por papel do canal para
`SendAutoTrade`/`ReqTradeList`/`ReqBuy`/`CreateMobTrade` (loja pessoal só em canal `verde`, com
`MessagePanel` fora dele), mas não há handler nem pacote para esses quatro opcodes. `ShopList`,
`REQShopList`, `Buy`, `Sell` e `CloseShop` portados atendem a loja NPC; não são a loja pessoal.

**Próximo passo antes de código:** definir a regra mínima (abrir loja com itens/ofertas, listar,
comprar, fechar, limite de itens/moeda, taxa/expiração, concorrência de compra do mesmo item) e
capturar/golden dos quatro opcodes com dois clientes 7662, mais a prova do gate em canal normal.
**Payloads/handlers propostos:** portar os quatro opcodes após captura; criar domínio/estado de
loja pessoal (provavelmente em memória do canal, com persistência de item só via transação
atômica existente) e handler `cpsock/social/loja_pessoal.rs`; compra concorrente do mesmo item
usa CAS/transação atômica e devolve recusa clara ao perdedor.

**Provas em loopback (depois do gate):** abrir/listar/comprar/fechar feliz; recusa em canal
normal; compra sem saldo/item inexistente; duas compras simultâneas do mesmo item (uma conclui);
logout fecha a loja e libera o item. **Dependência:** captura/golden + decisão de produto +
prova de persistência atômica; sem isso, fica `H`.

## 7. Crafting/forja e guerras (quinta família)

Não há regra de fio nem handler no CPSock atual; crafting/forja não tem opcode identificado no
catálogo gerado, e guerras tem apenas opcodes gerados (`SendWarInfo`, `War`, `GuildAlly`,
`GuildInfo`) sem domínio no core/server. As duas entram no escopo aceito de longo prazo, mas
**não fazem parte do primeiro corte de `S-BOT-1`**: precisam de proposta de regra/produto,
captura/golden e, para guerras, provavelmente DDL/agendamento em `wyd-db`/`wyd-ops`. Até existir
essa proposta, permanecem `H`/`P`, sem cenário no `wyd-bots`, conforme a decisão registrada em
`populacao-de-bots-e-ia.md` §4.

## 8. Ordem, critérios de aceite e portas de passagem

1. **Party** — captura/golden → payload portado → handler + limpeza → loopback feliz/recusa/
   concorrência; atualizar `LSRV-07` com a evidência. Só então o cenário de party no `wyd-bots`.
2. **Trade** — captura/golden resolvendo `MSG_Trade` e `QuitTrade` → payload portado → handler +
   limpeza → loopback + `party_trade_pg` verde; só então o cenário de trade.
3. **Guilda** — decisão de produto e DDL (se preciso) → captura/golden → payload/handler/provas;
   só então cenário.
4. **Loja pessoal** — decisão de regra → captura/golden → payload/handler/provas; só então
   cenário.
5. **Crafting/guerras** — proposta separada; não contam como entregues em `S-BOT-1` até haver
   regra, captura/golden e prova.

**Captura em 2027-01-01 (`V`):** a tentativa pela automação de captura não gerou sessões de
party/trade: `F-party` e `F-troca` não têm roteiro automático (exit 2) e os cenários existentes não
exercitam os opcodes. O resultado e a evidência ficam em
[`programa-de-captura.md`](../../../wyd-client/docs/planos/programa-de-captura.md) §8; party e trade
seguem sem captura/golden e sem layout implementado.

Critério de aceite de cada família: `cargo test -p wyd-protocol` e `cargo test -p wyd-server`
verdes com os testes de bytes, handler, recusa e concorrência; `cargo test -p wyd-server --features
pg` verde quando houver persistência/troca; nenhum layout `UNVERIFIED` promovido sem captura;
`selecao/despacho.rs` e `acoes.rs` sem estourar o teto de linhas; nenhum payload/segredo em log;
`LSRV-07` atualizada com a evidência da família e o cenário correspondente só é aberto no
`wyd-bots` depois dessa atualização.
