# Programa de captura do cliente 7662 — cenários e ordem

> Pergunta: "quais capturas do cliente 7662 existem, em que ordem, quem opera e o que cada uma prova?"
> Público: produto, operador da captura, QA da segunda leitura, `wyd-protocol` e `wyd-server`
> Dono: equipe do `wyd-client` (programa e cenários); procedimento de A1 é do [`roteiro-manual-de-captura-a1.md`](roteiro-manual-de-captura-a1.md); princípios são de [`como-capturar.md`](../../../../wyd-docs/docs/sistemas/wyd-protocol/goldens/como-capturar.md)
> Base: `lacunas.md` `LCLI-03`/`LCLI-04`/`LCLI-05`; `wyd-protocol-0.1.0.md` §9.1; `endpoint-de-captura.md`; decisões `D-CAP-1`, `D-CAP-3` e `D-CAP-5` de 2026-12-04
> Revisado em: 2026-12-21 (estado medido das capturas reais: A1, F-login, F-personagem e F-cena;
> nenhuma aceita)

**Estado:** proposto (2026-12-04; revisado em 2026-12-21) — programa escrito; capturas reais
executadas em 2026-12-20/21 (A1 incompleta e completa, F-login/F-personagem/F-cena; `registro-do-cliente.md`
§7.3), **0 aceitas** (sem segunda leitura independente). Este documento não substitui o roteiro da A1
nem o processo de prova: ele diz **quais** capturas a série precisa, **em que ordem** e **o que cada uma
destrava**.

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
executadas em 2026-12-20/21 (4 completas, 0 aceitas; `registro-do-cliente.md` §7.3) e a segunda leitura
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
regras de captura em [`../referencia/captura-e-cliente-referência.md`](../referencia/captura-e-cliente-referência.md)
e o print da seleção de servidor em
[`../referencia/tela-01-selecao-de-servidor.md`](../referencia/tela-01-selecao-de-servidor.md). Elas são
`H` até a segunda prova em `crates/`; o programa continua sendo o dono do recorte.

## 8. O que esta página não faz

- não executa, não mede e não conclui byte: descreve o programa e o critério de aceite;
- não substitui o roteiro de `A1` nem o processo de `LPRT-10`;
- não aloca golden, issue, label ou milestone;
- não decide encoding, origem da `KeyWord` nem build-alvo;
- não promete data: a janela é a de `D-CAP-5`, aprovada em 2026-12-04 como alvo, não como contrato.
