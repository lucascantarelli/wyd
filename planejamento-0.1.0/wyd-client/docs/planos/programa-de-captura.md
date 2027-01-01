# Programa de captura do cliente 7662 — cenários e ordem

> Pergunta: "quais capturas do cliente 7662 existem, em que ordem, quem opera e o que cada uma prova?"
> Público: produto, operador da captura, QA da segunda leitura, `wyd-protocol` e `wyd-server`
> Dono: equipe do `wyd-client` (programa e cenários); procedimento de A1 é do [`roteiro-manual-de-captura-a1.md`](roteiro-manual-de-captura-a1.md); princípios são de [`como-capturar.md`](../../../../wyd-docs/docs/sistemas/wyd-protocol/goldens/como-capturar.md)
> Base: `lacunas.md` `LCLI-03`/`LCLI-04`/`LCLI-05`; `wyd-protocol-0.1.0.md` §9.1; `endpoint-de-captura.md`; decisões `D-CAP-1`, `D-CAP-3` e `D-CAP-5` de 2026-12-04
> Revisado em: 2026-12-30 (preparo das segundas leituras pendentes e das capturas `H` das
> implementações de 2026-12-27 a 2026-12-30; nenhuma captura aceita)

**Estado:** proposto (2026-12-04; revisado em 2026-12-30) — programa escrito; capturas reais
executadas em 2026-12-20/21 (A1 incompleta e completa, F-login/F-personagem/F-cena; `registro-do-cliente.md`
§7.3), **0 aceitas** (sem segunda leitura independente). Este documento não substitui o roteiro da A1
nem o processo de prova: ele diz **quais** capturas a série precisa, **em que ordem** e **o que cada uma
destrava**. As segundas leituras pendentes estão na §8 e as capturas `H` recentes na §9.

## 1. Situação

A `0.1.0` do `wyd-protocol` só fecha com o handshake medido (`LPRT-03`), e a `0.2.0` só entra depois
de encoding e terminador provados (`LPRT-06`). As famílias seguintes (`cena-e-mundo`, `movimento`,
`combate`, `inventario`, `comercio`, `quest-e-eventos`, `ui-e-chat`) não têm captura nem roteiro. O
`ECAP`, o peer A1 e a CLI `wyd-captura` existem; as capturas reais foram executadas em 2026-12-20/21,
mas falta a segunda leitura independente e a aceitação.

Em 2026-12-04 o dono decidiu: **o próprio dono opera a A1** e o dono do `wyd-protocol` assina a
segunda leitura (`D-CAP-1` = A); **guilda/guerra e habilidades ganham família própria** (`D-CAP-3` = A);
e as janelas do programa valem como alvo (`D-CAP-5` = aprovadas). Nenhuma dessas decisões executa a
captura: `LCLI-03` fechou em 2026-12-16 como decisão de escopo/registro; as capturas reais foram
executadas em 2026-12-20/21 (6 completas, 0 aceitas; `registro-do-cliente.md` §7.3) e a segunda leitura
independente segue pendente.

## 2. Princípios

O processo é o de `como-capturar.md` §2 e não é repetido aqui: uma sessão por cenário, os dois
sentidos, texto e bytes no mesmo registro, build identificada, bruto fora do repositório e segunda
leitura por quem não capturou. O que este programa acrescenta é o **recorte**: cada cenário existe
para uma família de payload ou para uma lacuna nomeada, e nenhum cenário serve a duas perguntas.

## 3. Matriz de cenários

| Cenário | O que captura | Prova / lacuna | Versão que destrava | Pré-requisito | Ordem |
|---|---|---|---|---|---|
| **`build`** | nome, tamanho, SHA-256 e ponto da versão do `WYD.exe` | `LPRT-09` (leitura) | amarra todas | nenhum | 0 |
| **`A1`** | handshake, do primeiro byte ao fim, sem outra ação | `LPRT-03` | `0.1.0` | operador nomeado | 1 |
| **`A2`** | handshake e chegada ao mundo, sem outra ação | confirma `LPRT-03` no fluxo | `0.1.0`/`0.2.0` | `A1` | 2 |
| **`B`** | nome de personagem com acentuação | `LPRT-06` | `0.2.0` | `A2` + personagem sintético | 3 |
| **`C`** | chat com acentuação e campo cheio | `LPRT-06` | `0.2.0` | `B` | 4 |
| **`F-login`** | credencial, resposta e recusa | família `autenticacao` | `0.2.0` | `C` | 5 |
| **`F-personagem`** | lista, seleção e criação | família `personagem` | `0.2.0` | `F-login` | 6 |
| **`F-cena`** | entrada, troca de mapa e saída | família `cena-e-mundo` | `0.3.0` | `F-personagem` | 7 |
| **`F-movimento`** | andar, correr, colisão e teleporte | família `movimento` | `0.3.0` | `F-cena` | 8 |
| **`F-combate`** | ataque, dano, morte e respawn | família `combate` | `0.4.0` | `F-movimento` | 9 |
| **`F-habilidades`** | aprender, usar e cooldown | família `habilidades` (`D-CAP-3`) | `0.4.0` | `F-combate` | 10 |
| **`F-inventario`** | pegar, equipar, usar e dropar | família `inventario` | `0.5.0` | `F-combate` | 11 |
| **`F-comercio`** | compra, venda e troca entre jogadores | família `comercio` | `0.5.0` | `F-inventario` | 12 |
| **`F-quest`** | aceitar, progredir e concluir; evento de mundo | família `quest-e-eventos` | `0.6.0` | `F-comercio` | 13 |
| **`F-guilda`** | criar, convidar e guerra de guilda | família `guilda-e-guerra` (`D-CAP-3`) | `0.6.0` | `F-quest` + dois clientes | 14 |
| **`F-chat`** | canal geral, sussurro e party | família `ui-e-chat` | `0.7.0` | `C` | 15 |

Os fluxos internos `game ↔ db`, `db ↔ np` e `np` (`0.8.0`) **não são captura de cliente**: são golden
de servidor e ficam no `wyd-server`/`wyd-protocol`.

## 4. Guias

O passo a passo executável de cada cenário — comando exato, o que conferir na tela, saída esperada e
critério de aceite, separando passos automáticos de passos do operador — está em
[`guias-de-captura.md`](guias-de-captura.md), junto com o ensaio a seco e a saída real (§19). O preparo
e o encerramento de `A1` continuam no [`roteiro-manual-de-captura-a1.md`](roteiro-manual-de-captura-a1.md)
§2–§4. Os demais cenários usam o mesmo preparo e o mesmo encerramento (`start`, `mark`, `stop`, `verify`,
`restore`), trocando `--scenario` e o `--session-id`.

| Cenário | Ação na tela | Marcas | O que a ficha registra | Aceite |
|---|---|---|---|---|
| `build` | abrir as propriedades do `WYD.exe` | — | caminho, tamanho, SHA-256 e onde a versão aparece | registro datado citado pelo catálogo |
| `A1` | abrir o cliente e deixar conectar; marcar quando a tela sair da seleção de servidor | `handshake_end` | build, instante e estado da tela | `verify complete=true` + 2ª leitura + golden `G-wire-01` |
| `A2` | conectar, entrar e chegar ao mundo | `login`, `tela-personagens`, `mundo-carregado` | que o handshake se repete no fluxo | golden do fio com o fluxo completo |
| `B` | criar personagem com nome acentuado | `nome-digitado`, `nome-aceito` | texto literal, slot e instante | golden `G-text-01` |
| `C` | enviar chat com acento e campo cheio | `chat-enviado`, `chat-exibido` | texto literal, limite observado e instante | golden `G-text-01` |
| `F-login` | enviar credencial sintética; repetir com recusa | `credencial-enviada`, `resposta` | usuário sintético (nunca senha) e texto exibido | golden `autenticacao` com pergunta e resposta |
| `F-personagem` | abrir lista, selecionar e criar | `lista-aberta`, `personagem-escolhido`, `criacao-iniciada` | nome, slot e instante | golden `personagem` |
| `F-cena` | entrar, trocar de mapa e voltar | `cena-carregada`, `mapa-trocado` | mapa de origem/destino | golden `cena-e-mundo` |
| `F-movimento` | andar, correr, colidir e teleportar | `andar-inicio`, `correr`, `colisao`, `teleporte` | coordenada visível e instante | golden `movimento` |
| `F-combate` | atacar, sofrer dano, morrer e renascer | `ataque`, `dano-recebido`, `morte`, `respawn` | números visíveis e instante | golden `combate`, sem concluir fórmula |
| `F-habilidades` | usar habilidade, esperar cooldown e repetir | `skill-usada`, `cooldown-fim` | nome, custo/dano e instante | golden `habilidades` |
| `F-inventario` | pegar, equipar, usar e dropar | `item-pego`, `item-equipado`, `item-usado`, `item-dropado` | nome e slot | golden `inventario` |
| `F-comercio` | comprar/vender com NPC e trocar com outro cliente | `compra`, `venda`, `troca-inicio`, `troca-fim` | valores visíveis | golden `comercio` |
| `F-quest` | aceitar, matar o alvo e entregar | `quest-aceita`, `progresso`, `quest-concluida` | texto e contador | golden `quest-e-eventos` |
| `F-guilda` | criar, convidar e declarar guerra | `guilda-criada`, `convite`, `guerra` | nomes visíveis e instante | golden `guilda-e-guerra` |
| `F-chat` | falar no geral, sussurrar e formar party | `chat-geral`, `sussurro`, `party` | texto literal e instante | golden `ui-e-chat` |

**Regra de aceite comum:** toda captura só conta como prova com `verify` `complete=true`, ficha
datada e assinada, segunda leitura por quem não capturou, frame anonimizado versionado e golden
citado pela página dona (`LPRT-10`). Falta um: é registro, não prova.

## 5. Papéis

| Papel | Quem | Faz | Não faz |
|---|---|---|---|
| Dono do produto | Lucas Cantarelli | opera a captura (`D-CAP-1` = A), decide bloqueio novo | assinar a segunda leitura de captura que operou |
| QA da segunda leitura | dono do `wyd-protocol` (`D-CAP-1` = A; suplente previsto em D6) | refaz a medição e assina a ficha | capturar |
| `wyd-client` | equipe do sistema | mantém este programa e a CLI | decidir semântica de byte |
| `wyd-protocol` | equipe do sistema | valida golden e escreve a página dona | operar o cliente |
| `wyd-server` | equipe do sistema | mantém `ECAP` e peer A1 | interpretar payload |

**`LCLI-03`** fechou em 2026-12-16 como decisão de escopo/registro; a captura A1 completa foi obtida
em 2026-12-21 (`a1-7662-2026-12-21-01`), mas a primeira ficha com segunda leitura assinada segue
pendente. `LCLI-04` já está fechada pela CLI e pelo adaptador. A troca de
assinante da A1 é a decisão `D-CAP-1` = A, registrada em 2026-12-04; ela não altera a regra de que quem
captura não assina.

## 6. Ordem e dependência

A ordem é a da tabela §3 e não pode ser paralelizada antes de `A1`: `B`/`C` precisam de personagem
sintético e de mundo; `F-*` precisam de um cliente que já entra. Cada versão do `wyd-protocol` só
fecha com o golden da sua família, e o golden só existe depois da segunda leitura.

O programa é a fonte do recorte; a sequência de versões é de `wyd-protocol-0.1.0.md` §9.1 e a
distribuição por issue está no GitHub. Mudar a ordem de um cenário exige atualizar as
duas páginas na mesma entrega.

## 7. Referência medida do cliente

Duas páginas guardam o que foi medido no cliente 7662 e não é programa: o inventário de referência e das
regras de captura em [`../referencia/captura-e-cliente-legado.md`](../referencia/captura-e-cliente-legado.md)
e o print da seleção de servidor em
[`../referencia/tela-01-selecao-de-servidor.md`](../referencia/tela-01-selecao-de-servidor.md). Elas são
`H` até a segunda prova em `crates/`; o programa continua sendo o dono do recorte.

## 8. Fila de segundas leituras pendentes (preparo 2026-12-30)

O procedimento e o modelo copiável de `segunda-leitura.md` são os de
[`pacote-de-decisao-captura-a1.md`](../specs/pacote-de-decisao-captura-a1.md) §4.7–§4.8: o QA trabalha
numa cópia, confere `capture.sha256`, roda `verify`, confere as marcas e as imagens contra a ficha e
assina o bloco de segunda leitura, sem editar `capture.wydcap` nem `originais/`.

**Fila das 6 sessões completas de 2026-12-20/21 (`verify` exit 0; `registro-do-cliente.md` §7.3.3–§7.3.4):**

| Sessão | Cenário | Operador | QA designado | Estado da segunda leitura |
|---|---|---|---|---|
| `captura-login-2026-12-20-13` | F-login | Lucas Cantarelli | Lucas Cantarelli (QA, não pode assinar captura que operou) | pendente; exige QA diferente do operador |
| `captura-personagem-2026-12-20-14` | F-personagem | Lucas Cantarelli | Lucas Cantarelli (QA, não pode assinar captura que operou) | pendente; exige QA diferente do operador; falta `CharacterLogin` no bruto (coberto pela sessão 16) |
| `captura-cena-2026-12-20-15` | F-cena | Lucas Cantarelli | Lucas Cantarelli (QA, não pode assinar captura que operou) | pendente; exige QA diferente do operador; sem `cena-carregada`/`mapa-trocado` (coberto pela sessão 17 para a cena) |
| `a1-7662-2026-12-21-01` | A1 | Automacao Dev | Lucas Cantarelli | pendente; QA diferente do operador confirmado; bruto local com credencial sintética exige anonimização aprovada |
| `captura-personagem-2026-12-21-16` | F-personagem | Lucas Cantarelli | Lucas Cantarelli (QA, não pode assinar captura que operou) | pendente; exige QA diferente do operador |
| `captura-cena-2026-12-21-17` | F-cena | Lucas Cantarelli | Lucas Cantarelli (QA, não pode assinar captura que operou) | pendente; exige QA diferente do operador; `mapa-trocado` segue não observado |

**Procedimento por sessão (QA):**

1. copiar a pasta da sessão para fora do repositório e marcar bruto/originais como somente leitura;
2. rodar `wyd-captura verify --capture <sessão>/capture.wydcap` e guardar a saída (exit 0);
3. conferir `sha256sum capture.wydcap` contra `capture.sha256` e o SHA-256 de `originais/` contra
   `originais/sha256.txt`;
4. abrir `ficha.md`, `events.jsonl` e as marcas; repetir a leitura dos bytes descrita em §7.3.3–§7.3.4
   (frames, `KeyWord`, checksum, sentidos e contagem) sem transcrever corpo de credencial;
5. decidir **concorda**, **discorda** ou **inconclusivo** e escrever `segunda-leitura.md` na pasta da
   sessão com o modelo de §4.8, datado e assinado pelo QA;
6. registrar o hash de `segunda-leitura.md` e o veredito na `ficha.md`; só com **concorda** a sessão
   segue para anonimização aprovada e golden.

**Capturas perdidas e refeitas em 2026-12-30 (`V`):** as 34 sessões de 2026-12-20/21 foram
perdidas na limpeza do disco e não existem em `%LOCALAPPDATA%\WYD`, `D:\` nem `C:\Users\Canta`; a
fila antiga desta §8 não tem mais bruto para reler. A execução recomeçou em `D:\WYD\capture`, com
binários em `D:\WYD\bin` e evidências em `D:\WYD\evidencias`. Em 2026-12-30 o `login fluxo` da
automação gerou quatro sessões completas (`verify` exit 0, `complete=true`, `client_changed=false`,
`restore` exit 0, operador `Automacao Dev`): `captura-login-2026-12-30-02` (F-login),
`captura-personagem-2026-12-30-01` (F-personagem), `a1-7662-2026-12-30-01` (A1) e
`a2-7662-2026-12-30-01` (A2). Em 2026-12-30 o `captura executar` da automação gerou mais cinco
sessões completas (`verify` exit 0, `complete=true`, `client_changed=false`, `restore` exit 0): `captura-login-recusa-2026-12-30-05` (F-login com
recusa de senha), `captura-cena-2026-12-30-03` (F-cena, `cena-carregada`, portal alcançado, três
teleportes recusados pelo servidor com `motivo=rota_ausente` — o seed só tem rotas `0→0`; `mapa-trocado`
não observado), `captura-movimento-2026-12-30-02` (F-movimento, 4 `result=passo`),
`captura-habilidades-2026-12-30-01` e `captura-guilda-2026-12-30-01` (evidência negativa de famílias sem
payload/handler). Em 2026-12-30 a sessão `captura-cena-2026-12-30-10` repetiu `F-cena` com troca de mapa observada
(`mapa-trocado`, Armia → Noatum) e entrou na fila. Também em 2026-12-30 o `captura executar` gerou
onze capturas base de login+cena para os cenários em aberto (`F-cidade`, `F-combate`,
`F-inventario`, `F-comercio`, `F-quest`, `F-chat`, `F-treino`, `F-regeneracao`, `F-gm`, `F-arch`,
`F-pvp`), todas com `verify` exit 0 e `complete=true`; a ação de mundo de cada um ainda exige operador.
Assim são **21 sessões completas** (as 10 antigas com segunda leitura `concorda` registrada na ficha;
as 11 novas com QA pendente) em `D:\WYD\capture`
(índice em `D:\WYD\capture\LEIAME.md`); sete pastas parciais/falhas foram movidas para
`D:\WYD\capture-incompletas` (quatro de cenário e três rodadas interrompidas do ajuste de recusa). Os cenários que exigem passos manuais no mundo (`B`, `C`, `F-combate`
em diante e os `H` da §9), exceto os cinco cobertos pelo `captura executar`, seguem sem sessão nova.

**Tentativa de captura de party/trade em 2027-01-01 (`V`):** a automação instalada em
`D:\WYD\automacao-venv` (wheel de 2026-12-30) não tem roteiro para `F-party` nem `F-troca`:
`captura executar --scenario F-party --sessao ...` e `captura executar --scenario F-troca --sessao ...`
terminaram com exit 2 e `cenario sem roteiro automatico` (a lista de suportados não contém os dois);
`tests/unidade/test_roteiro_captura.py` fixa que `F-troca` é desconhecido (`8 passed`). Os cenários
existentes `F-comercio` e `F-chat` têm `acoes=()` (só login+cena) e não exercitam party/trade.
Nenhuma sessão nova foi criada em `D:\WYD\capture`. Party e trade seguem bloqueados por falta de
handler CPSock (`MSG_Party*`/`MSG_Trade`) e de roteiro na automação; nenhum layout foi implementado.

## 9. Capturas `H` das implementações de 2026-12-27 a 2026-12-30 (preparo 2026-12-30)

Cada linha corresponde a uma implementação com comportamento marcado `H` até a captura real do cliente
7662. Os guias passo a passo estão em [`guias-de-captura.md`](guias-de-captura.md) §21; os cenários
respeitam a regra de uma sessão por pergunta e a ordem abaixo, depois de `A1` aceita e das famílias
básicas (`F-login` → `F-cena` → `F-inventario`).

| Ordem | Cenário | Implementação / lacuna `H` | Prova pedida | Pré-requisito |
|---:|---|---|---|---|
| 16 | **`F-cidade`** | cidade viva: spawn de NPC em Armia, `REQShopList`/`ShopList`, `Buy`/`Sell` e baú `merchant=2` (`TradingItem`/`Deposit`/`Withdraw`/`CloseCargo`) (`lacunas.md` §45) | layout dos frames de NPC/loja/baú, preços, recusa sem ouro, ordem `Buy`/`UpdateEtc`/`SendItem` e moeda do baú | `F-inventario`; servidor com `wyd_test`/seeds atuais e NPCs do mapa 0 |
| 17 | **`F-treino`** | Campo de Treinamento: diálogo dos treinadores/chefe (`merchant` 36/40/41/100), quest de 4 etapas e recompensa (`lacunas.md` §45) | literal do diálogo, aceite/progresso/conclusão e estado de `character_quest` como segunda leitura | `F-cidade`; personagem Aprendiz no Campo |
| 18 | **`F-regeneracao`** | regeneração natural de HP/MP, poções 400–409 e familiares 753/769/1726 (`lacunas.md` §47) | valores de tela de HP/MP, `SetHpMp`/`UpdateScore`, `SendItem` da poção, Nyerds sem `RemoveMob::DEATH` | `F-combate`; itens de poção e familiar no inventário; `PotionDelay` observável |
| 19 | **`F-gm`** | comandos de GM por sussurro (`/gm move x,y`, `/gm goto`, `/gm set`, `/gm item`, `/gm heal`, `/gm notice`, `/gm save`) e `MessagePanel` (`lacunas.md` §48) | `MessageWhisper` ao alvo `gm`, respostas de cena e persistência; flag `WYD_SERVER_GM_COMMANDS=1` e conta `moderator`/`admin`; ações automáticas `gm_comandos`, `gm_recusa` (flag/papel), `gm_save`/`gm_relogin` e `gm dois-clientes` (`move`/`notice`/`goto` entre A/B) | `F-cena`; servidor com a flag ligada; conta admin oficial (`Aegis` na vaga 0); segundo cliente `client-b` (`Sylph` na vaga 0) |
| 20 | **`F-arch`** | fluxo Mortal→Arch: Oráculo (`merchant=131`), Rei (`merchant=132`), quests `a_procura_da_vida_eterna`/`um_novo_comeco`, Pedra 1742, Sephirot 1760..1763 e refresh `CNFNewCharacter` (`lacunas.md` §49) | `_MSG_Quest` com `confirm=0`/`confirm!=0`, fala pelo `mob_id`, `SendItem` do consumo, Arch na vaga 1 e lista atualizada sem novo login | `F-treino`; personagem Mortal com os itens de objetivo e de criação; NPCs 6312/6313 no seed |
| 21 | **`F-pvp`** | PvP em cidade/Arena_PvP, morte, `Restart` e chaos (`lacunas.md` §46) | `Attack` em `Arena_PvP` de Armia, `RemoveMob::DEATH`, tela de morte, `Restart` com penalidade e `Action Effect=1` | `F-combate`; dois clientes em canais/loopbacks distintos; personagens no respawn oficial `(2096,2096)` e teleporte GM para a arena |
| — | **`F-troca`** / **`F-party`** | fio de `MSG_Trade` e `MSG_Party*` (`G-04`/`G-06`, `lacunas.md` §48) | **bloqueado**: o domínio/sessão e a persistência existem, mas o handler de fio/frames não está implementado; não há passo executável no cliente e a automação recusa os dois nomes (tentativa de 2027-01-01; ver §8) | captura/layout `H` e handler CPSock antes de abrir guia; guilda segue igualmente sem handler |

**`F-gm` — pendências `H` de 2026-12-31 fechadas (`V`):** `captura-gm-recusa-flag-2026-12-31-01`
(sessão 123, `motivo=flag_desligada`), `captura-gm-recusa-papel-2026-12-31-01` (sessão 124,
`motivo=sem_permissao`), `captura-gm-dois-clientes-2026-12-31-01` (A=125/B=126, `notice` com
`destinos=2` visível em B e `goto Sylph` em `2135,2147`), `captura-gm-save-2026-12-31-03`
(sessão 130, `level=399`, `pos=2145,2147`, `version=114`) e
`captura-gm-relogin-2026-12-31-03` (sessão 131, `em_cena` em `2096,2096`, tela com `Nv 399 Aegis`,
restauração para `level=400`/`2096,2096`/`version=117`) fecharam `ok=true`,
`arquivos_originais=true`, `verify=0`, `restore=0`. Em seguida,
`captura-gm-save-2026-12-31-04` (sessão 135) salvou `level=399`/`pos=2145,2147`/`version=124`, o
setup local ajustou `last_city=4` (Noatum legado) e `captura-gm-relogin-2026-12-31-04` (sessão 136,
`--relogin-entrada 2145,2147`) confirmou `em_cena` em `pos_x=2145 pos_y=2147`, com restauração
para `level=400`/`pos=2096,2096`/`last_city=0`/`version=127` (`ok=true`, `arquivos_originais=true`,
`verify=0`, `restore=0`). Fica registrada a regra de entrada: `last_city=0` → spawn `(2096,2096)` e
`last_city=4` legado → posição salva (`posicao_de_entrada`); o aceite/golden e a segunda leitura
seguem pendentes.

**`F-habilidades` — pendência `H` fechada em 2026-12-31 (`V`):** `skillmaster-2026-12-31-05`
(`F-habilidades`, `sessao_servidor=134`) abriu os 4 Skillmasters reais de Armia e enviou `ApplyBonus`
tipo 2 pelo relay dev-only: sucesso no `Cap.Cavaleiros` (`detail=5000`, `skill_bonus=873`,
`learned_skill_mask=127`, `coin=1000000000`) e recusas `ja_aprendida` (repetição do 5000) e
`classe_diferente` (`detail=5024/5048/5072` nos outros 3). Fechou `ok=true`,
`arquivos_originais=true`, `verify=0`, `restore=0`; telas em
`D:/WYD/evidencias/captura-skillmaster-2026-12-31-05`. Quatro Skillmasters duplicados fora de Armia
(ids 37, 263, 464 e 2843) foram removidos do seed e do banco; uso/cooldown de skill seguem `H` e a
segunda leitura está preparada em `D:/WYD/capture/skillmaster-2026-12-31-05/segunda-leitura.md`,
aguardando a assinatura do QA.

**Fora de escopo desta rodada:** os `H` de montaria, refino (`EF_SANC`/fila de entrega), `SameClan`/`Guilty`/
guerra de PvP e progressão do Arch além da ficha base (`+8`/nível 370) não têm caminho implementado no
servidor ou no cliente; continuam registrados nas lacunas e não geram captura até a implementação.

## 10. O que esta página não faz

- não executa, não mede e não conclui byte: descreve o programa e o critério de aceite;
- não substitui o roteiro de `A1` nem o processo de `LPRT-10`;
- não aloca golden, issue, label ou milestone;
- não decide encoding, origem da `KeyWord` nem build-alvo;
- não promete data: a janela é a de `D-CAP-5`, aprovada em 2026-12-04 como alvo, não como contrato.
