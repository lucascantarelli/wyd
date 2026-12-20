# Captura e cliente — o que a referência já mediu

> Pergunta: "o que a documentação antiga de captura do cliente já provou, o que ela só supõe, e como esse
> acervo vira prova no código novo?"
> Público: pesquisa (RE), `wyd-protocol`, `wyd-server`, `wyd-client` e QA
> Dono: equipe do `wyd-client`
> Base: `referência do cliente 7662` (árvore local, fora do git), `referência do jogo` e `06`; `LPRT-03`, `LPRT-06`, `LPRT-10`; `registro-do-cliente.md`
> Revisado em: 2026-12-14

**Estado:** referência (`H`), 2026-12-14. Nada aqui é regra do código novo: é o acervo de referência, com o
que ele prova e o que só sugere. A regra de promoção está na §6.

## 1. Por que esta página existe

O repositório antigo deixou um dossiê do cliente com medição real: opcode, offset, formato e o resultado
de um diff de captura. Essa informação estava fora do repositório novo, em `referência do jogo`, e a pasta
`referência do jogo` é ignorada pelo git. Sem esta página, a próxima pessoa refaz a medição ou, pior, inventa.

A referência **inspira, não decide** (`AGENTS.md` §3, nível 4). Toda linha aqui entra como `H` até ser
reprovada ou confirmada na árvore nova.

## 2. Requisitos do cliente que a referência fixou

| Requisito | Conteúdo | Estado no projeto novo |
|---|---|---|
| build-alvo | `WYD.exe` build **7662**, `2.347.008` bytes, `sha256 04c9d2a1…` | decidido (`LPRT-09`, 2026-11-23) e medido de novo em `registro-do-cliente.md` §4 |
| identidade antes de comportamento | toda afirmação precisa de build + hash + endereço ou arquivo | vigente (`AGENTS.md` §5.4) |
| servidor é autoridade | nada que o cliente envia é confiável; offset ou hook nunca vira regra de jogo | vigente |
| anonimização | zero conta, nome, IP, chat ou PIN em artefato versionado | vigente (`LPRT-10`) |
| distribuição | o binário e os assets não entram no git | vigente; uso técnico autorizado, redistribuição congelada (`LCLI-05`) |
| nada de `serverlist.bin` alterado no git | o arquivo é copiado, alterado e restaurado | vigente |

## 3. Objetivos de captura, na ordem de referência

1. **Fechar os offsets de `STRUCT_SELCHAR` e `STRUCT_MOB`.** A tela de personagem não mostra dado real por
   falta de byte, não por falta de decisão.
2. **Saber quais mensagens o 7662 trata, emite e ignora.** Isso ordena a fila de implementação do servidor.
3. **Congelar o formato do `serverlist.bin`, do `sn.bin` e do `Config.bin`** para o launcher.
4. **Produzir `golden` versionado** de cada frame provado, com segunda leitura.

O objetivo 2 tem medição: a referência cruzou o catálogo de **198** opcodes com o binário e achou **103**
usados — **87** em cadeia `cmp reg, imm` e **16** em `cmp [mem], imm`. A classificação de canal ficou em
**13 `trata`**, **17 `emite`** e **73 `não`**. O número **91** das versões anteriores não é reproduzível
com o binário e o catálogo atuais, e não se usa.

## 4. O procedimento de captura que a referência escreveu

O roteiro de referência tem sete passos e continua válido como forma, não como ferramenta:

| Passo | O que faz |
|---|---|
| 1 | apontar o cliente para um proxy local (copiar `serverlist.bin` antes) |
| 2 | capturar o estado A: canal, login, senha numérica, tela de personagem, seleção |
| 3 | variar **um** campo no banco (`level`, `exp`, `hp`/`mp`, `class`, `citizen`, nome, guilda, posição) |
| 4 | capturar o estado B com a mesma sequência |
| 5 | fazer o diff dos frames pareados por direção, opcode e tamanho |
| 6 | ler a faixa que mudou: bate com a variação do banco = candidato forte; muda em vários frames = descartar |
| 7 | congelar o achado como fixture e promover para tipo Rust só depois do diff |

Regra de higiene que não muda: o corpo de `0x0FDE`/`0x0FDF` (senha numérica) é zerado na fixture, e
conta e senha só entram com os campos trocados por `GOLDEN`/zeros. `.pcap` e dump nunca entram no git.

**O que a referência mediu nesse roteiro.** Um diff real entre `level 41` e `level 42` produziu, num frame
`S2C 0x010A` de 592 B, duas faixas:

```
+34 (0x22) 1B  a=29  b=2a     # level (41 -> 42)
+76 (0x4c) 1B  a=10  b=11     # char_id (linha nova)
```

Lido contra o layout provisório de referência: `+34` = 12 de cabeçalho + 4 de `count`/versão + 18 de `level`
no registro; `+76` = 12 + 4 + 60 de `char_id`. O diff **confirma a álgebra do layout**, e não confirma os
offsets do 7662: ele rodou contra o layout do próprio servidor, não contra o frame do cliente.

## 5. Layout provisório do corpo de `CNFAccountLogin` (`H`)

A referência chamou este layout de `rust-v1`: são os offsets do servidor antigo, não do cliente.

| Offset | Campo | Origem real |
|---|---|---|
| +0 | `name[16]` | `character.name` |
| +16 / +17 | `class` / `citizen` | `character.class` / canal + 1 |
| +18 / +20 | `level` / `exp` | `character.level` / `character.exp` |
| +24 / +28 | `hp` / `hp_max` | `character.hp` (o máximo espelha o atual) |
| +32 / +36 | `mp` / `mp_max` | `character.mp` (idem) |
| +40 | `gold` | sem coluna → 0 |
| +44 / +46 / +47 | `guild_id` / `slot` / `tier` | guilda 0 / `character.slot` / 0 |
| +48 / +52 / +54 | `pvp` / `pos_x` / `pos_y` | 0 / `character.pos_x` / `character.pos_y` |
| +60 / +68 | `char_id` / `account_id` | `character.id` / `character.account_id` |

O corpo é 4 × 144 B mais `count`/versão. O de `CNFCharacterLogin` é `STRUCT_MOB`, 256 B.

## 6. A regra da segunda prova

Esta é a regra que o dono fixou para todo o acervo: **nenhum dado de referência entra no código novo sem uma
segunda prova na árvore nova.** A segunda prova é uma destas, nesta ordem de preferência:

| Nível | Prova | Onde entra |
|---|---|---|
| 1 | captura datada do cliente 7662 com ficha de origem e segunda leitura | `golden` em `crates/wyd-protocol/tests/fixtures/` |
| 2 | leitura do binário reproduzível por comando, com endereço | página do `wyd-protocol` ou do `wyd-client`, com `V` e data |
| 3 | teste do crate novo que reproduz o número | teste com o número no nome ou na asserção |

O que **não** é segunda prova: copiar o número de referência, citar esta página, ou citar um documento que só
cita a referência. Sem prova de nível 1, 2 ou 3, o dado continua `H` e não vira constante, offset, DDL ou
coeficiente.

## 7. Cronograma que a referência deixou registrado

A referência não tinha calendário; tinha ordem de missão. A ordem que sobrou, e que o projeto novo adotou:

| Fase | Entrega | Estado em 2026-12-14 |
|---|---|---|
| M1 | inventário e hash do cliente | feito (`registro-do-cliente.md` §4) |
| M2 | análise estática (PE, strings, âncoras) | feito e datado (`registro-do-cliente.md` §6.1) |
| M3 | ferramenta de captura e proxy | feita no código novo: ECAP, peer A1 e CLI `wyd-captura` |
| M4 | captura real e diff | **não executada**; é a entrada aberta de `LPRT-03` |
| M5 | golden e tipo Rust com offset provado | bloqueada por M4 |

O caminho crítico é M4: sem sessão do cliente contra um peer que responda ao CPSock, não há byte novo.

## 8. Recursos necessários

| Recurso | Uso | Situação |
|---|---|---|
| máquina Windows com o cliente 7662 | executar o cliente | existe (estação do dono) |
| conta de teste e senha numérica em um peer que responda ao CPSock | produzir sessão capturável | **não existe configurada para A1**; a opção A foi escolhida e exige peer local que aceite login, conta sintética e decisão sobre a credencial no bruto — ver [`pacote-de-decisao-captura-a1.md`](../specs/pacote-de-decisao-captura-a1.md) §3.1 |
| operador nomeado na ficha de origem | assinar a captura | pendente (`LCLI-03`); o QA é Lucas Cantarelli e não é o operador |
| PostgreSQL de desenvolvimento | variar um campo entre A e B | existe (Compose) |
| `ECAP` e peer A1 em execução | receber a conexão | implementados; falta subir o `wyd-server` no Compose |
| disco local para captura crua | guardar o bruto fora do git | existe |

Nenhum recurso pago é necessário. O que falta é conta em peer, operador e janela de execução.

## 9. O que a referência deixou errado, e não se copia

| Item | Problema |
|---|---|
| `captura-handshake.json` de referência | tem `conexoes: []`, sem `frames` nem bytes, e registra `0.0.0.0:8281`; não comprova handshake e não é `golden` |
| fixtures sintéticas do conversor | o validador aceitou 5 de 5, mas fixture sintética não prova comportamento do cliente |
| `serverlist.bin` | 7.040 bytes, layout opaco: grupo, índice, IP e porta não foram provados por decodificação independente |
| `sn.bin` | o primeiro byte não foi explicado |
| primeiro byte de `sn.bin` e o `0xd6` | segue sem verificação |
| offsets de `STRUCT_SELCHAR`/`STRUCT_MOB` do 7662 | nunca foram confirmados; o layout `rust-v1` é do servidor antigo |
| contagem de opcode `91` | não é reproduzível com o binário e o catálogo atuais |

## 10. Onde continuar

| Assunto | Página dona |
|---|---|
| medição do cliente local e hash | [`../../registro-do-cliente.md`](../../registro-do-cliente.md) |
| procedimento de captura e ficha | [`../../lacunas.md`](../../lacunas.md) `LPRT-10` e `crates/wyd-protocol/` |
| estado das lacunas de captura | [`../../lacunas.md`](../../lacunas.md) `LPRT-03`, `LPRT-06`, `LCLI-03` |
| formato do `serverlist.bin` e do `Config.bin` | [`../specs/captura-da-lista-de-servidores.md`](../specs/captura-da-lista-de-servidores.md) |
| pacote de decisão da captura A1 | [`../specs/pacote-de-decisao-captura-a1.md`](../specs/pacote-de-decisao-captura-a1.md) |
