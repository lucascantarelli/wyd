# Pauta de decisões pendentes — registro canônico

> Pergunta: "quais são as 7 pendências de execução abertas que ainda exigem evidência externa, o que cada uma bloqueia, e quais decisões do dono já foram registradas?"
> Público: dono do produto, arquitetura, `wyd-ops`, QA, `wyd-db`, `wyd-client`, `wyd-protocol`, `wyd-net`, `wyd-bots`, `wyd-portal`, revisão jurídica e agentes
> Dono: equipe do `wyd-ops` (consolidação); cada decisão pertence ao dono listado no item
> Base: `docs/lacunas.md` §4; `docs/pacote-aprovacao-o1-o5.md` §7; `docs/pacote-aprovacao-decisoes-fora-o1-o5.md` §7; ledgers `lacunas.md` dos sistemas; `docs/github-mapping.md` §7; `docs/arquitetura/adr/index.md` §2
> Revisado em: 2026-12-07

**Estado:** proposto (2026-12-06). A pauta está em execução: 7 pendências de execução abertas e 7 decisões registradas. Esta é a **página canônica** das decisões e pendências abertas. Ela não decide, não aprova e não envia mensagem: reúne o que falta, as opções e o critério de pronto, e aponta para o ledger e o documento dono de cada item. O estado de cada lacuna continua em `docs/lacunas.md` §4 e nos `lacunas.md` dos sistemas; os pacotes O1–O5 guardam os textos de origem. Não existe uma segunda pauta.

**Escopo:** 7 itens de execução abertos + 7 decisões do dono registradas no índice (19 registros, 5 fechados). `OPS-05` fechou em 2026-11-26 (121 issues e board de 121 itens) e fica nesta página apenas como histórico. `LCLI-06` e `LCLI-07` entraram em 2026-11-29; `LCLI-07` fechou em 2026-12-03 com `STRUCT_INITITEM`/`CreateItem` e `LCLI-06` fechou na mesma data com a política de `grade`/`unique`/nome; os dois saíram do índice de abertos. `OPS-04` fechou em 2026-12-06 por decisão de escopo: produção/deploy/VPS fora da 0.1.0. `LCLI-05` e `LBOT-03` fecharam em 2026-12-04 (decisão de uso e escopo de processo, respectivamente). A conta agora bate com as 7 pendências de execução restantes; as 7 decisões `GOV-01`–`GOV-07` foram respondidas pelo dono em 2026-12-06 e estão registradas nos itens e na §4.2. Decisões já respondidas e formalizadas — `OPS-03.1`–`OPS-03.5`, `D-06`, `Q-SERIE-1`, `Q-SEP-1`, `LCLI-02`, `LCLI-06`, `OPS-04` — não são reabertas aqui; o histórico está em `docs/lacunas.md` §4 e nos pacotes.

## 1. Como usar

| Elemento | Onde vive |
|---|---|
| Estado, dono e evidência da lacuna | `docs/lacunas.md` §4 e o `lacunas.md` do sistema |
| Pergunta completa e mensagem de origem | §7 do pacote O1–O5 ou do pacote fora de O1–O5 |
| Opções, recomendação e critério de pronto | item correspondente nesta página |
| Board e inventário de issues | `docs/github-mapping.md` §7 |

Status possíveis: **bloqueada** (sem decisão, evidência ou execução externa) ou **fechada** com a evidência registrada no ledger. Um "sim" dito no chat não fecha a linha: a resposta precisa ser registrada no ledger com data, dono e artefato.

## 2. Índice

| # | Item | Pergunta curta | Responde | Estado |
|---:|---|---|---|---|
| 1 | [`OPS-04`](#ops-04) | Provedor, VPS, backup e RPO/RTO | infra/owner | fechada (2026-12-06, fora de escopo da 0.1.0) |
| 2 | [`OPS-05`](#ops-05) | Board do GitHub Project | infra/owner | fechada (2026-11-26) |
| 3 | [`LPRT-03`](#lprt-03) | Origem da `KeyWord` e prova da captura A1 | runtime | bloqueada como prova |
| 4 | [`LPRT-06`](#lprt-06) | Encoding, tamanho e terminador de string | runtime | bloqueada como prova |
| 5 | [`LCLI-03`](#lcli-03) | Operador e primeira ficha de captura | infra/owner | bloqueada como evidência |
| 6 | [`LCLI-05`](#lcli-05) | Evidência do titular para distribuir o cliente | dono + titular | fechada (2026-12-04, uso autorizado; distribuição congelada) |
| 7 | [`LNET-01`](#lnet-01) | Limites de conexão, timeout e rate-limit medidos | runtime | bloqueada como medição |
| 8 | [`LBOT-03`](#lbot-03) | Limiar de carga dos bots medido | runtime | fechada (2026-12-04, escopo de processo; escada depende de LPRT-03/EPROD) |
| 9 | [`A11`](#a11) | Charset do `GameLogin` | runtime | bloqueada como medição |
| 10 | [`A20`](#a20) | MFA de staff antes do portal público | infra/owner | bloqueada por execução |
| 11 | [`M21`](#m21) | Telas e rotas do portal | infra/owner | bloqueada por execução |
| 12 | [`LCLI-06`](#lcli-06) | Semântica residual do `ItemList` | runtime + curadoria do `wyd-db` | fechada (2026-12-03) |
| 13 | [`GOV-01`](#gov-01) | ADR sucessor que ratifique a árvore após a rejeição do `ADR-OPS-0013` | dono + arquitetura | decidida (2026-12-06, A — ADR sucessor) |
| 14 | [`GOV-02`](#gov-02) | Ratificar `aceito (2026-12-06)` nos seis índices por sistema | dono + documentação | decidida (2026-12-06, A — ratificar) |
| 15 | [`GOV-03`](#gov-03) | `Q-LC-1`/`Q-LC-2`: legado de 2026-11-08 como exceção ou captura nova | dono do launcher | decidida (2026-12-06, B — captura nova) |
| 16 | [`GOV-04`](#gov-04) | `Q-LC-3`: `status_url` no cliente ou só no launcher/portal | dono do launcher | decidida (2026-12-06, A — só launcher/portal) |
| 17 | [`GOV-05`](#gov-05) | `Q-LC-4`: política de atualização do cache do launcher | dono do launcher | decidida (2026-12-06, A — TTL/gatilho/versão) |
| 18 | [`GOV-06`](#gov-06) | Manter a frente A como única ativa ou antecipar outra (B–D) | dono do produto | decidida (2026-12-06, B — wire-first) |
| 19 | [`GOV-07`](#gov-07) | Importar a issue #230 no board | dono + infra/owner | decidida (2026-12-06, A — importar) |

| 20 | `ORG-Q1` | `.cargo/config.toml` versionável? | infra | decidida (2026-12-07, A — versionado; `git ls-files.cargo` = 1) |
| 21 | `ORG-Q2` | Destino do `perf_budget.rs`? | infra | executada (2026-12-07, A — arquivo removido; medição 112–245 ns/iter, sem dado de CI) |
| 22 | `ORG-Q3` | pasta `unitario` (sob `wyd-ops/tests`) → `node`? | infra | executada (2026-12-07, A — pasta e citações atualizadas) |
| 23 | `ORG-Q4` | Pastas `tests/` do planejamento? | infra | executada com ajuste (2026-12-07: 12 vazias removidas; `wyd-db/tests` → `specs/`, a pedido da missão) |
| 24 | `ORG-Q5` | Remover `.gitkeep` com dono implementado? | infra | aberta (A pendente: `wyd-client/tools/.gitkeep` ainda existe) |
| 25 | `ORG-Q6` | `Cargo.lock` por crate na página de estrutura? | documentação | executada (2026-12-07, A — linhas 94/103/122 corrigidas para lock único) |
| 26 | `ORG-Q7` | O gate `frescor` entra no repositório? | infra | decidida (2026-12-07, A — 3 arquivos no índice; commit pendente) |
| 27 | `ORG-Q8` | Uma issue ou três? | infra | decidida (2026-12-07, A — 1 higiene + 1 frescor; issues não abertas por instrução) |
**Total do índice: 27 registros — 8 abertos (bloqueios de execução e `ORG-Q5`) + 14 decididos (`GOV-01`–`GOV-07` e `ORG-Q1`–`ORG-Q8`, 2026-12-06/07) + 5 fechados.**

## 3. Itens

### OPS-04

**O que é.** Aplicação da decisão `Q-OPS-2` = A: provedor de VPS, contrato, região, backup e RPO/RTO da hospedagem de produção. A forma já está em `ADR-OPS-0002`; falta o provisionamento e os valores operacionais. **Escopo (2026-12-06):** produção fica fora da `0.1.0`; o `ADR-OPS-0002` vale a partir da `1.1.0`.

**Por que está bloqueado e por quem.** O dono do produto adiou provedor, região, backup e RPO/RTO para depois do primeiro deploy interno e informou que não há valores definidos. Depende de produto + `wyd-ops`; não é decisão de arquitetura.

**Evidência/artefato que falta.** Custo mensal cotado, provedor e região escolhidos, contrato/credencial, destino de backup, RPO/RTO numéricos e um ensaio de restauração. Nada foi provisionado; não há custo, VPS ou backup medidos (`V`, 2026-11-25).

**Opções.**

| Opção | O que é | Custo/risco/esforço | Recomendação |
|---|---|---|---|
| **A** | Medir 2–3 alternativas de VPS com Compose, cotação, backup e RPO/RTO; decidir com esses dados e manter produção desligada até a aprovação | custo de cotação e tempo; risco de atraso; esforço médio | **recomendada** |
| B | Escolher um provedor agora, sem cotação, backup ou RPO/RTO definidos | custo desconhecido; risco de retrabalho e backup frágil; esforço baixo no papel, alto depois | não recomendada |
| C | Manter adiado até depois do primeiro deploy interno | custo zero agora; produção e backup continuam inexistentes; esforço zero | aceitável como estado atual, mas não fecha |

**Por que A.** É a única opção que produz os números que o dono pediu para decidir; evita escolher provedor por impulso e deixa o critério de backup verificável. O adiamento do dono continua respeitado: A prepara a decisão, não provisiona.

**Pronto quando.** O dono aprovar provedor, região, contrato, destino de backup e RPO/RTO numéricos; o ensaio de restauração passar; `ADR-OPS-0002` e o ledger registrarem data e evidência; a issue [#198](https://github.com/lucascantarelli/wyd/issues/198) for atualizada.

**Origem.** [`docs/lacunas.md` §4](lacunas.md); [`ADR-OPS-0002`](../../../wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/adr-ops-0002-hospedagem-producao.md); [`pacote fora de O1–O5` §7.1](pacote-aprovacao-decisoes-fora-o1-o5.md#71-produto-ops-04-ops-05-e-d-06); issue [#198](https://github.com/lucascantarelli/wyd/issues/198).

### OPS-05

**O que é.** Montagem do board do GitHub Project para as páginas/issues planejadas. As 61 fatias (#129–#189), 10 lacunas (#190–#199) e 10 `ADM` (#208–#217) já existem com labels `area/*`.

**Estado.** **fechada em 2026-11-26.** O board `WYD 1.0.0` nº 10 tem **121 itens** — todas as 121 issues —, 5 views (`Fila`, `Por sistema`, `Bloqueados`, `Minhas issues`, `Roadmap`) e os campos `Sistema`, `Status`, `Fase`, `Prioridade` e `Marco` preenchidos em 121/121. O estado medido é de `docs/github-mapping.md` §7; não há nova pergunta ao dono.

**Evidência.** 96 itens em Backlog, 24 em Bloqueado e 1 em Pronto; 0 itens sem `Sistema`. A importação foi feita a partir das labels e do sistema dono; nenhum segredo foi usado.

**Histórico.** A opção A foi a escolhida: um único Project, labels e milestones preservados. A criação de novas issues, labels ou views continua ato separado.

**Origem.** [`docs/lacunas.md` §4](lacunas.md); [`github-mapping.md` §5 e §7](github-mapping.md).

### LPRT-03

**O que é.** A origem da `KeyWord` usada na ofuscação do handshake. A política já foi decidida: o crate recebe a `KeyWord` do chamador e não assume origem; falta provar o byte no cliente 7662.

**Por que está bloqueado e por quem.** A captura A1 não foi executada: o `ECAP`/`PEER-A1` e a CLI existem (`ecap.rs`, `peer-a1.rs`, `wyd-client/tools`), mas não foram operados; falta a ficha, a captura e a segunda leitura. Depende de runtime/captura e da segunda leitura de QA; não é uma nova escolha de desenho.

**Evidência/artefato que falta.** `ECAP` e CLI implementados, captura A1 datada, frame anonimizado, golden com origem e segunda leitura assinada. Até lá a afirmação de byte fica `H`.

**Frescor (2026-12-07):** `test -f crates/wyd-server/src/bin/ecap/main.rs`, `peer-a1.rs` e `wyd-client/tools` = sim; o bloqueio é operador, captura A1 e segunda leitura.

**Opções.**

| Opção | O que é | Custo/risco/esforço | Recomendação |
|---|---|---|---|
| **A** | Implementar o `ECAP` + CLI já autorizados, capturar A1, fazer a segunda leitura e registrar o golden | custo de implementação e operação; risco de a captura revelar comportamento diferente do legado; esforço médio | **recomendada** |
| B | Capturar por ferramenta externa/proxy sem implementar o `ECAP` operado | custo menor inicial; risco de captura não reproduzível e fora do processo `LPRT-10`; esforço baixo/médio | não recomendada |
| C | Manter a validação permissiva e a prova como `H` até o loop jogável | custo zero agora; o handshake fica sem prova e bloqueia a onda C; esforço zero | não fecha a lacuna |

**Por que A.** É a execução já autorizada em 2026-11-23; produz golden reproduzível e satisfaz `LPRT-10`. B economiza implementação, mas não resolve o endpoint operado nem a segunda leitura.

**Pronto quando.** A captura A1 tiver ficha datada, frame anonimizado e golden; a segunda leitura independente estiver assinada; o comportamento da `KeyWord` estiver escrito com `V`; `LPRT-03` fechar no ledger do `wyd-protocol`.

**Origem.** [`wyd-protocol/lacunas.md` §2.2](https://github.com/lucascantarelli/wyd/blob/develop/planejamento-0.1.0/wyd-protocol/lacunas.md); [`endpoint-de-captura.md`](../../wyd-server/docs/specs/endpoint-de-captura.md); [`como-capturar.md`](../../../wyd-docs/docs/sistemas/wyd-protocol/goldens/como-capturar.md); [`proposta-decisoes-protocol.md` §6](../../wyd-protocol/docs/proposta-decisoes-protocol.md).

### LPRT-06

**O que é.** Encoding, tamanho e terminador das strings do fio. A política já foi decidida: o codec não transcodifica e a string é bytes de tamanho fixo declarado; falta medir encoding e terminador com texto acentuado.

**Por que está bloqueado e por quem.** Depende das capturas B/C com personagem sintético criado no servidor; o mesmo `ECAP`/`PEER-A1` de `LPRT-03` existe, mas não foi operado e não há runtime de jogo. Depende de runtime/captura e QA.

**Evidência/artefato que falta.** Capturas B/C com texto acentuado, seed sintético, frame anonimizado, golden e segunda leitura. Não há golden de string registrado no ledger.

**Frescor (2026-12-07):** `grep -R -n 'AccountLogin' crates/wyd-protocol/src crates/wyd-server/src/login` = codec/login existem; não há golden de string B/C.

**Opções.**

| Opção | O que é | Custo/risco/esforço | Recomendação |
|---|---|---|---|
| **A** | Depois de A1, executar B/C com personagem sintético e seed, registrar golden e segunda leitura | custo de mais capturas; risco de revelar encoding diferente do esperado; esforço médio | **recomendada** |
| B | Inferir encoding/terminador do legado ou de uma única captura | custo baixo; risco de generalizar sem `V` e corromper nome/chat; esforço baixo | não recomendada |
| C | Adiar até o loop jogável e manter `H` | custo zero agora; texto acentuado fica sem prova; esforço zero | não fecha |

**Por que A.** É a única opção que cobre texto real e o processo de golden; B repete a contaminação do legado que `AGENTS.md` §3 proíbe como fato.

**Pronto quando.** As capturas B/C tiverem ficha, frame e golden; encoding/tamanho/terminador estiverem provados com `V`; `LPRT-06` fechar no ledger.

**Origem.** [`wyd-protocol/lacunas.md` §2.2](https://github.com/lucascantarelli/wyd/blob/develop/planejamento-0.1.0/wyd-protocol/lacunas.md); [`como-capturar.md`](../../../wyd-docs/docs/sistemas/wyd-protocol/goldens/como-capturar.md); [`proposta-decisoes-protocol.md` §6](../../wyd-protocol/docs/proposta-decisoes-protocol.md).

### LCLI-03

**O que é.** O nome do operador da primeira ficha de captura e a assinatura da segunda leitura. Lucas Cantarelli (dono do produto) é o QA designado e não pode ser o operador; o nome do operador ainda não existe.

**Por que está bloqueado e por quem.** Falta a primeira ficha assinada; a captura A1 também não foi executada. Depende do dono do produto/QA e do operador nomeado.

**Evidência/artefato que falta.** Ficha com data, cenário, operador nomeado e assinatura da segunda leitura por pessoa diferente de quem capturou (D6).

**Frescor (2026-12-07):** `find. -iname '*captura*' -o -iname '*ficha*'` = sem ficha assinada; o bloqueio é o operador nomeado.

**Opções.**

| Opção | O que é | Custo/risco/esforço | Recomendação |
|---|---|---|---|
| **A** | Nomear um operador distinto do QA e assinar a ficha na primeira captura A1 | custo de coordenação; risco baixo; esforço baixo | **recomendada** |
| B | Usar o próprio QA como operador e revisor | custo zero; viola D6 e a independência da segunda leitura; esforço baixo | não recomendada |
| C | Deixar a ficha para depois da captura | custo zero agora; mantém LPRT-03/06 e A1 bloqueados; esforço zero | não fecha |

**Por que A.** Preserva a separação operador/revisor já decidida e é pré-requisito da prova de captura. B economiza uma pessoa, mas torna a aceitação inválida.

**Pronto quando.** A ficha da primeira captura tiver operador nomeado, data e assinatura de segunda leitura independente; `LCLI-03` fechar no ledger do `wyd-client`.

**Origem.** [`wyd-client/lacunas.md` §2 e §2.2](https://github.com/lucascantarelli/wyd/blob/develop/planejamento-0.1.0/wyd-client/lacunas.md); [`como-capturar.md`](../../../wyd-docs/docs/sistemas/wyd-protocol/goldens/como-capturar.md).

### LCLI-05

**O que é.** A evidência do titular sobre qual conteúdo do cliente e quais marcas podem ser copiados, modificados, publicados ou redistribuídos. A política e o responsável nominal estão definidos; a distribuição segue congelada.

**Fechada em 2026-12-04** por decisão do dono: responsabilidade nominal assumida, uso técnico do cliente 7662 autorizado e pedido formal encerrado. Não há evidência documental de terceiro; a distribuição de conteúdo continua congelada e exige decisão específica por artefato.

**Evidência/artefato que falta.** Pedido enviado e protocolado, resposta escrita do titular por classe de conteúdo, registro de evidência de `Q-IP-6` e atualização do inventário. Nenhum arquivo é liberado por presença local.

**Opções.**

| Opção | O que é | Custo/risco/esforço | Recomendação |
|---|---|---|---|
| **A** | Enviar o pedido já redigido, manter tudo congelado e liberar somente o que a resposta escrita autorizar, item a item | custo de revisão jurídica e espera; risco de resposta parcial; esforço médio | **recomendada** |
| B | Manter congelado sem enviar o pedido | custo zero; nenhum avanço e nenhuma evidência; esforço zero | não recomendada |
| C | Distribuir ou publicar por conta própria, sem evidência | custo zero aparente; risco jurídico e de retirada; esforço baixo | proibida |

**Por que A.** É o único caminho que produz evidência verificável sem presumir titularidade; B apenas posterga e C troca risco técnico por risco jurídico. A distribuição continua congelada até a resposta.

**Pronto quando.** O pedido estiver enviado e protocolado; a resposta do titular cobrir as classes inventariadas; `Q-IP-6` registrar a evidência por item; o ledger e a issue [#199](https://github.com/lucascantarelli/wyd/issues/199) refletirem o escopo liberado — e somente ele.

**Origem.** [`wyd-client/lacunas.md` §2](https://github.com/lucascantarelli/wyd/blob/develop/planejamento-0.1.0/wyd-client/lacunas.md); [`pedido-ao-titular.md`](../../wyd-client/docs/specs/pedido-ao-titular.md); [`propriedade-intelectual-e-distribuicao.md`](../../wyd-client/docs/specs/propriedade-intelectual-e-distribuicao.md); issue [#199](https://github.com/lucascantarelli/wyd/issues/199).

### LCLI-06 — fechada (2026-12-03)

**O que era.** A política residual do `ItemList`: o mapeamento de `grade`, a semântica de `unique`/`extra`
e qual nome vence quando `ItemList` e `Itemname` divergem. O layout, a ordem dos requisitos, o id de
efeito (`0`/`1…127`) e os bits de `pos` já estavam provados.

**Decisão.** `grade` copia `STRUCT_ITEMLIST.Grade` (`Basedef.h:1185`): `1=Normal`, `2=Mistico`,
`3=Arcano`, `4=Le`; `5..8` são o bloco de bônus de equipamento (`CMob.cpp:831-840`), `0` é sem grau e
`9+` fica inteiro opaco. `unique` é `nUnique`, código de comportamento, não raridade: `41..50`
condiciona `EF_DAMAGEADD`/`EF_MAGICADD` (`Basedef.cpp:1548`, `:1701`), `41..49` com `Extra > 0` é
extração (`GetFunc.cpp:94`), `42/43/46/48` são armas (`Basedef.cpp:3254-3267`) e `44/47` têm exceção
de slot (`Server.cpp:1908`, `:2107`). Nome vence por `ItemList.Name` (`Basedef.cpp:5741`); `Itemname`
não é lido pelo servidor e o nome não é chave (488 nomes repetidos em 1.367 slots). Seed `0017`
aplicado com essa política, sem coluna `unique`/`extra` inventada.

**Resíduo.** `unique` 145…148 e os blocos altos de `extra` não têm leitura no servidor; ficam opacos e
não são semeados. Evidência em `formato-itemlist-e-itemname.md` §2.9, §3.4 e §4; política no cabeçalho
do `0017`.

**Origem.** [`wyd-client/lacunas.md` §2](https://github.com/lucascantarelli/wyd/blob/develop/planejamento-0.1.0/wyd-client/lacunas.md); [`formato-itemlist-e-itemname.md`](../../wyd-client/docs/specs/formato-itemlist-e-itemname.md) §4; `planejamento-0.1.0/wyd-client/registro-do-cliente.md` §9.

### LCLI-07 (fechada em 2026-12-03)

**O que era.** O papel de cada coluna do `InitItem.bin` e o que o enum de valor `0…3` nomeia. A
estrutura, a codificação e a correspondência com os outros arquivos do cliente já estavam provadas;
faltava o rótulo do lado do servidor.

**Como fechou.** `STRUCT_INITITEM` (`deprecated/tmp/upstream/w2pp/Source/Code/Basedef.h:1188`) declara
`PosX`, `PosY`, `ItemIndex` e `Rotate`, e `CreateItem(PosX, PosY, &Item, Rotate, 1)`
(`TMSrv/Server.cpp:7961`) cria item de chão. `c0`/`c1` são coordenadas, não índices (a leitura anterior
era coincidência de faixa); `c2` é o item; `c3` é a rotação. O ângulo visual de `Rotate` `0…3` segue
aberto, sem bloquear o seed.

**Evidência.** [`formato-inititem.md`](../../wyd-client/docs/specs/formato-inititem.md) §5–§6; ledger
`LCLI-07` fechada (2026-12-03); DoD da `WYDCLI-F3` atualizado.

**Origem.** [`wyd-client/lacunas.md` §2](https://github.com/lucascantarelli/wyd/blob/develop/planejamento-0.1.0/wyd-client/lacunas.md); issue [#230](https://github.com/lucascantarelli/wyd/issues/230).

### LNET-01

**O que é.** Os valores medidos de limite por conexão, teto por IP, teto por shard, timeout de handshake, timeout ocioso e rate-limit. A política estrita (`Q-NET-1` = A) já está formalizada em `ADR-NET-0001`; falta o número.

**Por que está bloqueado e por quem.** A execução de prontidão encontrou `crates/wyd-net/Cargo.toml` e `TcpListener` em `transport/mod.rs`, mas cenário de carga. A medição foi autorizada, mas depende do `ECAP`/servidor mínimo e do CI efêmero; dono QA + `wyd-ops`, com arquitetura revisando.

**Evidência/artefato que falta.** Relatório datado da escada de carga com conexões aceitas/recusadas, recusas por motivo, timeouts e ambiente; valores aplicados no transporte e teste de recusa.

**Frescor (2026-12-07):** `test -f crates/wyd-net/Cargo.toml` = sim; `grep -R -l 'TcpListener' crates/wyd-net/src` = `transport/mod.rs`; falta a escada de carga.

**Opções.**

| Opção | O que é | Custo/risco/esforço | Recomendação |
|---|---|---|---|
| **A** | Executar a escada de carga e congelar valores absolutos após o relatório | custo de runtime/CI; risco de revelar limite abaixo do esperado; esforço médio | **recomendada** |
| B | Adotar política adaptativa por taxa de recusa | custo de implementação; comportamento imprevisível para jogador/teste; esforço alto | não recomendada |
| C | Fixar valores provisórios agora | custo zero; número sem fonte vira promessa; esforço baixo | não recomendada |

**Por que A.** `ADR-NET-0001` já fixou política estrita; o que falta é o valor que o teste de recusa consegue provar. B e C trocam medição por estimativa.

**Pronto quando.** O relatório de `medicoes-lnet-01-lbot-03.md` §4.6 estiver anexado com ambiente/data/commit; os valores estiverem aplicados e o teste de recusa por motivo passar; `LNET-01` fechar no ledger do `wyd-net`.

**Origem.** [`wyd-net/lacunas.md` §4](https://github.com/lucascantarelli/wyd/blob/develop/planejamento-0.1.0/wyd-net/lacunas.md); [`medicoes-lnet-01-lbot-03.md`](planos/medicoes-lnet-01-lbot-03.md); [`ADR-NET-0001`](../../../wyd-docs/docs/sistemas/wyd-net/arquitetura/adr/adr-net-0001-politica-de-limites.md).

### LBOT-03

**O que é.** O limiar de carga dos bots: conexões, duração, P50/P99, taxa de sucesso e o que reprova. A política (`Q-BOT-3` = A: medir, congelar, parar/drenar/reportar) foi decidida.

**Fechada em 2026-12-04 no escopo de processo:** execução de 64 conexões (P50 46 ms, P95 63 ms, P99 65 ms, 0 erros) e job de CI com piso P95 ≤ 500 ms. A escada de 1–200 conexões e as recusas por motivo continuam bloqueadas por `LPRT-03`/EPROD.

**Evidência/artefato que falta.** Cenário em degraus, relatório com P50/P99, taxa de sucesso e recusas por motivo; limiar congelado com ambiente/data e job que reprova abaixo dele.

**Opções.**

| Opção | O que é | Custo/risco/esforço | Recomendação |
|---|---|---|---|
| **A** | Medir em degraus, congelar o primeiro degrau de saturação e transformá-lo em gate | custo de runtime/CI; risco de o limite ser baixo; esforço médio | **recomendada** |
| B | Usar um teto provisório de infraestrutura | custo baixo; mede o processo, não o jogo; esforço baixo | não recomendada |
| C | Fixar conexões/latência alvo agora | custo zero; número sem fonte; esforço baixo | não recomendada |

**Por que A.** É a política já aprovada e a única que produz um gate com causa medida. B pode bloquear jogador legítimo; C inventa promessa.

**Pronto quando.** O cenário e o relatório de `medicoes-lnet-01-lbot-03.md` §4.6 existirem; o limiar estiver congelado com data/ambiente; o job reprovar abaixo dele; `LBOT-03` fechar no ledger do `wyd-bots`.

**Origem.** [`wyd-bots/lacunas.md` §2](https://github.com/lucascantarelli/wyd/blob/develop/planejamento-0.1.0/wyd-bots/lacunas.md); [`proposta-decisoes-bots.md` §4](../../wyd-bots/docs/proposta-decisoes-bots.md); [`medicoes-lnet-01-lbot-03.md`](planos/medicoes-lnet-01-lbot-03.md).

### A11

**O que é.** O charset aceito no `GameLogin` do cliente 7662. Até a captura, o campo fica permissivo (1..16, sem espaço nas bordas) e marcado `H`; a validação estrita não tem fonte.

**Por que está bloqueado e por quem.** Depende da captura do `GameLogin` e da leitura do cliente 7662; a frente `wyd-server` não tem runtime operado. Dono: frente `wyd-server`/`wyd-client` + QA.

**Evidência/artefato que falta.** Frame `GameLogin` capturado, charset e limites provados, golden e segunda leitura; depois, validação e testes no servidor.

**Frescor (2026-12-07):** `grep -R -n 'AccountLogin' crates/wyd-server/src/login` = decode existe; charset segue permissivo; falta a captura do `GameLogin`.

**Opções.**

| Opção | O que é | Custo/risco/esforço | Recomendação |
|---|---|---|---|
| **A** | Capturar o `GameLogin` com o mesmo `ECAP`/A1 e então restringir a validação ao charset provado | custo de captura; risco de rejeitar nome legítimo se a prova for incompleta; esforço médio | **recomendada** |
| B | Manter 1..16 permissivo indefinidamente | custo zero; aceita entrada não provada e mantém `H`; esforço zero | aceitável só como fallback |
| C | Restringir a ASCII agora, sem captura | custo baixo; pode recusar nome válido do cliente; esforço baixo | não recomendada |

**Por que A.** Troca a hipótese permissiva por uma regra com `V`; B não fecha e C arrisca compatibilidade. O fallback B continua válido até A produzir o golden.

**Pronto quando.** O frame e o golden estiverem registrados; charset/limites estiverem provados; a validação e os testes de aceitação/recusa passarem; `A11` fechar no ledger do `wyd-db`.

**Origem.** [`wyd-db/lacunas.md` §2.2](https://github.com/lucascantarelli/wyd/blob/develop/planejamento-0.1.0/wyd-db/lacunas.md); [`como-capturar.md`](../../../wyd-docs/docs/sistemas/wyd-protocol/goldens/como-capturar.md); [`endpoint-de-captura.md`](../../wyd-server/docs/specs/endpoint-de-captura.md).

### A20

**O que é.** O segundo fator obrigatório para staff (`admin`/`moderator`) antes de o portal ir a público. O escopo e o DDL de `portal.person_authenticator` no lote `0031` já estão decididos; falta implementar as telas/rotas e os testes.

**Por que está bloqueado e por quem.** A execução é da frente `wyd-portal` (fases de `planejamento-0.1.0/wyd-portal/docs/planos/reorganizacao-em-camadas.md`): sessão, middleware de papel e a tela `/admin/seguranca` com recuperação; o titular manteve a classificação `externa` até a execução. Depende do dono do portal + produto.

**Evidência/artefato que falta.** `/admin/seguranca` e o fluxo TOTP de staff implementados, recuperação de staff testada, testes de admissão/recusa e a condição de “portal público” ligada a esse gate.

**Frescor (2026-12-07):** `grep -n 'confirmStaffMfa' wyd-portal/src/auth/staff.ts` = 15; `grep -n 'path === "seguranca"' 'wyd-portal/src/app/admin/[[...secao]]/page.tsx'` = 42 (era 40 antes da divisão da rota em componentes, 2026-12-08); `grep -R -nE 'inscrever|confirmar|recuperar' wyd-portal/src/app/api/conta` = 0.

**Opções.**

| Opção | O que é | Custo/risco/esforço | Recomendação |
|---|---|---|---|
| **A** | Implementar o MFA de staff no `wyd-portal` e só abrir o portal público depois dos testes | custo de implementação; risco de atrasar o portal; esforço médio | **recomendada** |
| B | Abrir o portal público sem MFA de staff e adicionar depois | custo baixo agora; risco de conta privilegiada sem segundo fator; esforço baixo | não recomendada |
| C | Adiar o portal público até a fatia de segurança | custo de espera; risco de bloquear outras telas; esforço baixo | aceitável, mas A entrega o mesmo gate com escopo claro |

**Por que A.** A política e o DDL já existem; implementar antes da exposição é o único caminho que satisfaz a decisão sem aceitar risco de staff. B viola a condição registrada.

**Pronto quando.** A rota `/admin/seguranca` e o fluxo TOTP estiverem implementados; o ADR de MFA de staff estiver aceito; os testes de staff (adesão, login, recuperação e recusa) passarem; o portal público estiver condicionado a esse gate; `A20` fechar no ledger do `wyd-db`.

**Origem.** [`wyd-db/lacunas.md` §2.2](https://github.com/lucascantarelli/wyd/blob/develop/planejamento-0.1.0/wyd-db/lacunas.md); [`rotas-e-permissoes.md` §3](../../../wyd-docs/docs/sistemas/wyd-portal/arquitetura/rotas-e-permissoes.md); [`ddl-confirmado.md` §5.20](https://github.com/lucascantarelli/wyd/blob/develop/planejamento-0.1.0/wyd-db/ddl-confirmado.md).

### M21

**O que é.** A implementação das telas e rotas do portal: área pública e administrativa (NOC, jogadores/contas, economia, conteúdo/CMS, launcher, logs e segurança), com configuração do servidor, monitoramento e dashboards. O escopo e as rotas já estão planejados; falta executar as fases do plano de camadas do `wyd-portal`.

**Por que está bloqueado e por quem.** A execução é da frente `wyd-portal`; a classificação `externa` foi mantida pelo titular até a execução. Depende do dono do portal + produto.

**Evidência/artefato que falta.** Rotas e telas do §3 implementadas, testes de contrato/permissão, estados de erro e carregamento, e o critério de pronto das fases do plano de camadas.

**Frescor (2026-12-07):** `grep -c 'path ===' 'wyd-portal/src/app/admin/[[...secao]]/page.tsx'` = 12 rotas; falta aceite/E2E, não implementação do zero.

**Opções.**

| Opção | O que é | Custo/risco/esforço | Recomendação |
|---|---|---|---|
| **A** | Executar o escopo planejado do `wyd-portal`, priorizando segurança e operação | custo de implementação; risco de prazo; esforço alto | **recomendada** |
| B | Entregar um MVP com poucas telas e reclassificar o restante | custo menor; risco de mudar escopo já decidido; esforço médio | só com decisão explícita do dono |
| C | Manter apenas o planejamento e não implementar o portal | custo zero agora; portal e administração continuam inexistentes; esforço zero | não fecha |

**Por que A.** O escopo e as rotas já foram decididos e mapeados; executar o escopo evita reabrir a decisão. B é uma mudança de escopo, não uma opção de execução.

**Pronto quando.** As rotas/telas do §3 estiverem implementadas e testadas; as fases do [plano do portal](../../wyd-portal/docs/planos/reorganizacao-em-camadas.md) tiverem evidência de DoD; `M21` fechar no ledger do `wyd-db`.

**Origem.** [`wyd-db/lacunas.md` §2.3](https://github.com/lucascantarelli/wyd/blob/develop/planejamento-0.1.0/wyd-db/lacunas.md); [`rotas-e-permissoes.md`](../../../wyd-docs/docs/sistemas/wyd-portal/arquitetura/rotas-e-permissoes.md); [`plano do portal`](../../wyd-portal/docs/planos/reorganizacao-em-camadas.md).

### GOV-01

**O que é.** O `ADR-OPS-0013` foi rejeitado em 2026-12-06: a divergência do `ADR-0028` (ferramentas fora de `apps/`) não virou ADR aceito e o código ficou como está. A árvore atual (`apps/` ausente; CLI `wyd-captura` em `wyd-client/tools/`) segue sem decisão que a ratifique. A escolha é registrar um ADR sucessor que adote explicitamente essa árvore ou manter a rejeição sem sucessor.

**Por que está aberto e por quem.** Só o dono pode aceitar um ADR (`AGENTS.md` §5, item 3) e o agente não numera decisão futura. O código não está ambíguo; o registro está: a árvore existe, mas nenhum ADR vigente a adota.

**Evidência.** `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/adr-ops-0013-ferramentas-fora-de-apps.md` §Estado e §Decisão; `wyd-docs/docs/sistemas/wyd-ops/arquitetura/adr/index.md` §2.1 (linha `rejeitado (2026-12-06)`).

**Frescor (2026-12-07):** `test -d apps` = ausente; `git ls-files 'wyd-client/tools/*'` = 6 arquivos; a árvore é ratificada pelo `ADR-OPS-0020` (aceito, issue #417 fechada).

**Decisão do dono (2026-12-06):** A — ADR sucessor que ratifica a árvore atual.

**Opções.**

| Opção | O que é | Custo/risco/esforço | Recomendação |
|---|---|---|---|
| **A** | ADR sucessor que ratifica a árvore atual (sem `apps/`, CLI no dono) | registro novo e aceite; esforço baixo | **recomendada** |
| B | Manter a rejeição sem sucessor, com a divergência não ratificada | custo zero; a árvore fica sem ADR vigente que a sustente | aceitável se o dono aceitar o risco |
| C | Reverter a árvore para `apps/` | muda workspace e CI; contraria o código atual | não recomendada |

**Pronto quando.** O ADR sucessor estiver `aceito` com data e linha no índice, ou a decisão escrita de manter B estiver registrada no índice e no ledger.

**Origem.** `adr-ops-0013-ferramentas-fora-de-apps.md`; `adr/index.md` §2.1; `AGENTS.md` §5, item 3.

### GOV-02

**O que é.** Nesta rodada os seis índices por sistema passaram de `**Estado:** proposto (2026-11-25)` para `aceito (2026-12-06)`, para alinhar o `Estado` da página às linhas de ADR já aceitas. Isso mudou o censo (186/373 → 192/366 + 1 `rejeitado`) e a leitura de "índice aceito": o estado passou a significar "a página de índice acompanha os ADRs aceitos". Ratificar essa mudança de significado ou revertê-la.

**Por que está aberto e por quem.** Mudar o significado de estado editorial é decisão do dono (`AGENTS.md` §5, item 8); o agente não decide. A correção mecânica era o `Estado` não contradizer o corpo; o significado novo é escolha dele.

**Evidência.** `wyd-docs/docs/sistemas/wyd-{bots,db,launcher,ops,protocol,sim}/arquitetura/adr/index.md`, linha 7 ou 9 — `**Estado:** aceito (2026-12-06)`; `planejamento-0.1.0/GAP_INVENTORY.md:624` — censo `193 aceito · 366 proposto · 1 rejeitado` (2026-12-06, após o `ADR-OPS-0020`).

**Decisão do dono (2026-12-06):** A — ratificar `aceito (2026-12-06)` nos seis índices. **Aplicação (2026-12-06):** os seis índices foram ratificados; o `ADR-OPS-0020` acrescentou o 193º aceito e o censo ficou `193 aceito · 366 proposto · 1 rejeitado`.

**Opções.**

| Opção | O que é | Custo/risco/esforço | Recomendação |
|---|---|---|---|
| **A** | Ratificar `aceito (2026-12-06)` como estado dos índices que listam ADRs aceitos | nenhum código; fixa o significado | **recomendada** |
| B | Reverter os seis para `proposto (2026-11-25)` e devolver o censo a 186/373 | reprova `contagens` até o censo voltar; a página volta a contradizer o corpo | não recomendada |
| C | Criar um estado editorial próprio para páginas de índice | exige mudar `contagens` e o censo | só se A e B não servirem |

**Pronto quando.** A decisão escrita existir; se A, o estado atual fica ratificado; se B ou C, censo e `contagens` forem atualizados na mesma entrega.

**Origem.** Índices por sistema; `wyd-docs-0.1.0.md:624`; `wyd-ops/src/wyd_ops/gate/checks/contagens.py` (`CENSO_ESTADOS`).

### GOV-03

**O que é.** `Q-LC-1`/`Q-LC-2` (launcher): aceitar a medição de 2026-11-08 do `deprecated` como evidência de exceção ou exigir captura nova do cliente 7662.

**Por que está aberto e por quem.** A fonte da medição é nível 4 (`AGENTS.md` §3: inspira, não decide); aceitá-la como prova é decisão do dono do launcher. A página `lista-de-canais.md` fica `proposto` e a fatia F2 não começa enquanto a escolha não existir.

**Evidência.** `planejamento-0.1.0/wyd-client/docs/specs/captura-da-lista-de-servidores.md:212` (§11); `planejamento-0.1.0/wyd-launcher/docs/specs/lista-de-canais.md:114` (`Q-LC-1`) e `:115` (`Q-LC-2`).

**Decisão do dono (2026-12-06):** B — exigir captura nova do cliente 7662.

**Opções.**

| Opção | O que é | Custo/risco/esforço | Recomendação |
|---|---|---|---|
| **A** | Aceitar a medição de 2026-11-08 como exceção datada e fechar `Q-LC-1`/`Q-LC-2` sem captura nova | custo zero; evidência de nível 4 aceita por decisão | recomendada se o dono aceitar o risco |
| B | Exigir a captura nova do procedimento §4–§7 | uma sessão de captura + QA; evidência desta árvore | recomendada se não aceitar o legado |
| C | Adiar e manter a página `proposto` | custo zero; F2 não começa | não recomendada |

**Pronto quando.** A escolha estiver registrada no §11 do procedimento com data; `Q-LC-1`/`Q-LC-2` fechadas por captura ou por aceite explícito do risco.

**Origem.** `captura-da-lista-de-servidores.md`; `lista-de-canais.md` §6.

### GOV-04

**O que é.** `Q-LC-3` (launcher): o `status_url` (≤ 32 caracteres) vai para o cliente ou é só do launcher/portal?

**Por que está aberto e por quem.** Muda o formato do `serverlist.bin`; a página propõe só launcher, mas a escolha é do dono do launcher.

**Evidência.** `planejamento-0.1.0/wyd-launcher/docs/specs/lista-de-canais.md:116`.

**Decisão do dono (2026-12-06):** A — `status_url` só no launcher/portal.

**Opções.**

| Opção | O que é | Custo/risco/esforço | Recomendação |
|---|---|---|---|
| **A** | Só launcher/portal; o cliente não recebe `status_url` | mantém o formato sem célula nova | **recomendada** |
| B | Também no cliente | exige célula nova e muda o formato | só com consumidor medido |
| C | Declarar fora do escopo da 0.1.0 | custo zero; a pergunta sai do aceite | aceitável |

**Pronto quando.** A resposta estiver escrita na página e o DoD §7 marcado.

**Origem.** `lista-de-canais.md` §6.

### GOV-05

**O que é.** `Q-LC-4` (launcher): qual é a política de atualização do cache do `serverlist.bin` (TTL, gatilho, versão da lista)?

**Por que está aberto e por quem.** Sem política, a lista pode envelhecer sem ninguém notar; é decisão do dono do launcher e não bloqueia o byte.

**Evidência.** `planejamento-0.1.0/wyd-launcher/docs/specs/lista-de-canais.md:117`.

**Decisão do dono (2026-12-06):** A — definir TTL, gatilho e versão agora.

**Opções.**

| Opção | O que é | Custo/risco/esforço | Recomendação |
|---|---|---|---|
| **A** | Definir TTL, gatilho e versão agora | trabalho de especificação; evita lista velha | **recomendada** |
| B | Declarar fora do escopo da 0.1.0 | custo zero; o risco fica registrado | aceitável |
| C | Manter sem política | custo zero; lista pode envelhecer em silêncio | não recomendada |

**Pronto quando.** A resposta estiver escrita na página e o DoD §7 marcado.

**Origem.** `lista-de-canais.md` §6.

### GOV-06

**O que é.** O foco das frentes: `D-01` = A (finalizar o `wyd-db`) foi decidida em 2026-11-24 e a frente A começou em 2026-11-26 com `WYDDB-001` e `WYDNET-F0` aceitas. A pergunta é se o dono mantém A como única frente ativa ou antecipa outra (B–D).

**Por que está aberto e por quem.** Repriorizar sistemas ou trocar a ordem das frentes é decisão do dono do produto; a pauta registra, não reprioriza.

**Evidência.** `planejamento-0.1.0/wyd-ops/docs/prioridade-do-projeto.md:57` (§0.1, quadro canônico de decisões).

**Decisão do dono (2026-12-06):** B — antecipar o fio (wire-first); épica #416.

**Opções.**

| Opção | O que é | Custo/risco/esforço | Recomendação |
|---|---|---|---|
| **A** | Manter A (`wyd-db`) como única frente ativa | foco; mantém a fila atual | **recomendada** |
| B | Antecipar outra frente (B–D) em paralelo | divide esforço; depende de decisão de escopo | só com capacidade ociosa |
| C | Repriorizar a ordem inteira | retrabalho de planejamento | não recomendada agora |

**Pronto quando.** A escolha estiver escrita no §0.1 de `prioridade-do-projeto.md`, com data.

**Origem.** `prioridade-do-projeto.md` §0.1.

### GOV-07

**O que é.** A importação da issue [#230](https://github.com/lucascantarelli/wyd/issues/230) (`WYDCLI-F3`, entregue em 2026-12-03) para o board `WYD 1.0.0`. `OPS-05` fechou em 2026-11-26 com 121 itens; a #230 é a única issue aberta fora do board.

**Por que está aberto e por quem.** Importar issue no board é ato do dono (escrita no GitHub), não desta documentação (`AGENTS.md` §5, item 9).

**Evidência.** `planejamento-0.1.0/wyd-ops/docs/github-mapping.md:214`; `planejamento-0.1.0/status-planejamento.md:170`.

**Decisão do dono (2026-12-06):** A — importar a #230 no board.

**Opções.**

| Opção | O que é | Custo/risco/esforço | Recomendação |
|---|---|---|---|
| **A** | Importar a #230 e fechar a divergência do board | um ato no GitHub; board volta a 122 itens | **recomendada** |
| B | Manter a #230 fora do board e registrar o motivo | custo zero; a divergência permanece medida | aceitável |
| C | Fechar/arquivar a #230 | perde o vínculo da 62ª fatia | não recomendada |

**Pronto quando.** A #230 estiver no board ou a decisão de mantê-la fora estiver escrita com data.

**Origem.** `github-mapping.md` §7; `status-planejamento.md` §9.

## 4. Perguntas numeradas por respondedor

As perguntas abaixo são a forma curta de responder. Cada uma aponta para o item detalhado acima e para o ledger; a resposta só vale depois de registrada. São **7 pendências de execução abertas**; as 7 decisões `GOV-01`–`GOV-07` foram respondidas em 2026-12-06 e estão registradas abaixo. `OPS-05`, `OPS-04`, `LCLI-05` e `LBOT-03` já foram respondidos. O item `LCLI-05` (6b, resposta do titular) foi removido da pauta em 2026-12-06: a distribuição permanece congelada por decisão do dono, sem evidência de terceiro.

### Infra/owner

1. **`OPS-04`** — Você aprova medir 2–3 alternativas de VPS com cotação, backup e RPO/RTO antes de provisionar, em vez de escolher provedor sem esses dados? **Default recomendado: A (medir e decidir com dados; produção desligada até a aprovação).**
2. **`OPS-05`** — **já respondida em 2026-11-26:** o board único tem 121 itens e 5 views; não requer nova resposta.
3. **`LCLI-03`** — Você nomeia um operador distinto do QA para a primeira captura e assina a segunda leitura? **Default: A (nomear operador e assinar a ficha).**
4. **`A20`** — Você confirma o MFA de staff como condição para o portal público e autoriza implementá-lo no `wyd-portal`? **Default: A (implementar antes de abrir).**
5. **`M21`** — Você mantém o escopo completo das telas/rotas do portal e autoriza executar o escopo planejado do portal? **Default: A (executar o escopo planejado).**
6a. **`LCLI-05` — fechada em 2026-12-04:** uso técnico do cliente autorizado e pedido formal encerrado; a distribuição de conteúdo segue congelada. Não requer nova resposta.

### Runtime

7. **`LPRT-03`** — Você confirma a execução da captura A1 via `ECAP` + CLI, com segunda leitura e golden, para provar a origem da `KeyWord`? **Default: A (executar A1).**
8. **`LPRT-06`** — Você confirma as capturas B/C com personagem sintético e seed para provar encoding e terminador? **Default: A (executar B/C e registrar golden).**
9. **`LNET-01`** — Você autoriza executar a escada de carga e congelar os limites absolutos no relatório, sem valor provisório? **Default: A (medir e congelar).**
10. **`LBOT-03` — fechada em 2026-12-04 (escopo de processo):** medição de 64 conexões registrada e job de CI com piso P95 ≤ 500 ms; a escada de 1–200 conexões depende de `LPRT-03`/EPROD.
11. **`A11`** — Você autoriza capturar o `GameLogin` do cliente 7662 e só então restringir o charset, mantendo o fallback permissivo até a prova? **Default: A (capturar e provar).**

### Governança e aceite do launcher

12. **`GOV-01` — decidida em 2026-12-06: A (ADR sucessor).** O dono quer o ADR sucessor que ratifique a árvore atual.
13. **`GOV-02` — decidida em 2026-12-06: A (ratificar).** Os seis índices ficam com `aceito (2026-12-06)`.
14. **`GOV-03` — decidida em 2026-12-06: B (captura nova).** A medição de 2026-11-08 não é exceção; exigir captura do cliente 7662.
15. **`GOV-04` — decidida em 2026-12-06: A (só launcher/portal).** O cliente não recebe `status_url`.
16. **`GOV-05` — decidida em 2026-12-06: A (TTL/gatilho/versão).** Definir a política agora.
17. **`GOV-06` — decidida em 2026-12-06: B (wire-first).** Antecipar o fio; a épica é a #416.
18. **`GOV-07` — decidida em 2026-12-06: A (importar).** A #230 entra no board.

## 4.1 Frescor das premissas — grep datado (2026-12-06)

**Regra:** toda premissa desta página que diga “não existe código”, “não há listener” ou “falta implementar” precisa de um comando datado no próprio item. Cada linha da tabela abaixo carrega a **sua** data `(AAAA-MM-DD)`; se a árvore mudar, a linha precisa ser refeita antes de o dono decidir. O check `frescor` do gate reprova item de execução sem `**Frescor (...)**` e linha desta tabela sem data ou comando.

| Item | Premissa na pauta | Grep datado | Resultado | O que muda |
|---|---|---|---|---|
| `LPRT-03` | “ECAP/PEER-A1/CLI não existem” | (2026-12-07) `test -f crates/wyd-server/src/bin/ecap/main.rs`; `test -f crates/wyd-server/src/bin/peer-a1.rs`; `test -d wyd-client/tools` | `ecap=sim`, `peer=sim`, `cli=sim` | O código existe; o bloqueio é operador, captura A1 e segunda leitura. |
| `LPRT-06` | “depende de captura B/C” | (2026-12-07) `grep -R -n 'AccountLogin' crates/wyd-protocol/src crates/wyd-server/src/login` = 98 ocorrências | codec/login existem; golden de string não registrado | Falta captura B/C e golden, não codec. |
| `LCLI-03` | “operador não nomeado” | (2026-12-07) `find. -iname '*captura*' -o -iname '*ficha*'` | sem ficha assinada | Bloqueio de processo, não de código. |
| `LNET-01` | “0 Cargo.toml, 0 listeners” | (2026-12-07) `test -f crates/wyd-net/Cargo.toml`; `grep -R -l 'TcpListener' crates/wyd-net/src` | `Cargo.toml=sim`; `transport/mod.rs` | O transporte existe; falta a escada de carga e os valores. |
| `A11` | “capturar o `GameLogin`” | (2026-12-07) `grep -R -n 'AccountLogin' crates/wyd-server/src/login` = 24 ocorrências | decode existe; charset permissivo | Falta a captura do charset, não o decoder. |
| `A20` | “falta implementar as telas/rotas” | (2026-12-07) `grep -n 'confirmStaffMfa' wyd-portal/src/auth/staff.ts`; `grep -n 'path === "seguranca"' 'wyd-portal/src/app/admin/[[...secao]]/page.tsx'`; `grep -R -nE 'inscrever|confirmar|recuperar' wyd-portal/src/app/api/conta` | `staff.ts:15`; `page.tsx:42`; `0` inscrição/recuperação | Enforcement e rota existem; falta inscrição, recuperação e testes. |
| `M21` | “F0–F11 pendentes” | (2026-12-07) `grep -c 'path ===' 'wyd-portal/src/app/admin/[[...secao]]/page.tsx'` | 12 rotas | As telas existem; falta aceite/E2E, não implementação do zero. |
| `ADR-POR-0002` | “a web não escreve estado vivo” | (2026-12-07) `grep -n 'UPDATE game.server_channel' wyd-portal/src/bff/dominio/admin.ts` = 0; `grep -rn 'INSERT INTO game\.\|UPDATE game\.' wyd-portal/src --include='*.ts'` = 0 | `0` escritas do portal | Resolvido em 2026-12-07 no próprio ADR: o BFF chama `POST /accounts`/`PUT /channels/...`; a escrita é do `wyd-admin`. |
| `ADR-DB-0005` | “pool real e save fora do tick” | (2026-12-07) `grep -R -nE 'sqlx|PgPool|DATABASE_URL' crates/wyd-server/src`; `grep -n 'WYD_SERVER_ACCOUNTS' crates/wyd-server/src/main.rs` | `0`; `main.rs:55` | O servidor não tem DB; login lê arquivo texto. |
| `ADR-SIM-0003` | “RNG de paridade” | (2026-12-07) `grep -n 'fn proximo' crates/wyd-sim/src/scenario/mod.rs` | `scenario/mod.rs:131` (xorshift64) | Determinismo não é paridade com o `rand()` MSVC. |
| `ADR-SIM-0002` | “compatibilidade `lvdif` 2/3” | (2026-12-07) `grep -R -n 'lvdif' crates/wyd-sim/src` | `0` | Não implementado. |
| `main` × `develop` | “release pendente” | (2026-12-07) `git rev-list --left-right --count origin/main...origin/develop` | `84` só em `main`; `200` só em `develop` | A issue #294 está desatualizada; decidir a estratégia de release. |

**Consequência:** as premissas de `LPRT-03`, `LPRT-06`, `LNET-01`, `A20` e `M21` estavam vencidas e foram corrigidas. O custo real desses itens é captura/aceite, não implementação. A pauta continua sendo o registro canônico, mas a data de cada item é a fonte de frescor; quem for decidir deve repetir o comando do item e atualizar a data. Desde 2026-12-07 a data de cada linha é verificada pelo gate: uma linha sem `(AAAA-MM-DD)` reprova `make gate-fast`.

## 4.2 Decisões novas registradas em 2026-12-06

| ID | Decisão | Resposta do dono | Efeito |
|---|---|---|---|
| `D-08` | Produção entra na 0.1.0? | **A — produção fora; `ADR-OPS-0002` vale para a 1.1.0.** | `OPS-04` permanece fechada; o provisionamento fica para 1.1.0. |
| `D-09` | Como resolver `main` × `develop`? | **A — auditar os 84 commits de `main`, mergear e cortar a release branch.** | A #294 passa a ser a issue de execução; não é release direto de `develop`. |

## 4.3 Medição do fio (wire-first, 2026-12-07)

**O que é o fio hoje.** O caminho ponta a ponta é o login CPSock do `EPROD` passo 0: o processo
`wyd-server` abre `WYD_SERVER_CPSOCK_BIND` (padrão `127.0.0.1:8281`) e atende `_MSG_AccountLogin`.
Não existe seleção de personagem, cena nem mundo.

**Evidência de ausência (2026-12-07):** `test -d crates/wyd-server/src/mundo` = ausente;
`grep -c 'opcode != AccountLogin::OPCODE' crates/wyd-server/src/login/mod.rs` = 1 (só `_MSG_AccountLogin`);
`grep -R -nE 'sqlx|PgPool|DATABASE_URL' crates/wyd-server/src | wc -l` = 0.

**Medição por execução (2026-12-07).** Binário real, instância externa subida “como usuário”
(`WYD_SERVER_ACCOUNTS` com `teste01`; `WYD_SERVER_CPSOCK_BIND=127.0.0.1:18281`) e o teste
`crates/wyd-server/tests/e2e/login_do_binario.rs` anexado a ela (`WYD_E2E_ANEXAR=1`):

| Passo do fio | O que acontece | Número medido |
|---|---|---|
| bind | listener abre e anuncia `contas=1 versao=12000` | `127.0.0.1:18281` |
| senha errada | `_MSG_AlreadyPlaying` header-only, conexão fica aberta | **12 B**, `0x011C`, `ID=1` |
| conta inexistente | mesmos bytes da senha errada (o texto é do cliente) | **12 B**, idênticos |
| credencial certa | `_MSG_CNFAccountLogin` + corpo `MSG_DBCNFAccountLogin` | **2008 B** (12+1996), `ID=30002` |
| roster | `STRUCT_SELCHAR` de 840 B zerado, `Coin=0` | conta sem personagem |
| seleção | frame de seleção é lido e **não respondido** | **0 B** em 2 s; sessão aberta |
| testes | casos no binário próprio / anexado à instância externa | PASS em 8,36 s / 5,20 s |

**O que é estágio 0/mock.** A conta vem de arquivo texto `login:hash-argon2id`
(`WYD_SERVER_ACCOUNTS`; `contas.dev` é gitignored e se gera com `wyd-server --hash-senha`), não do
PostgreSQL: `grep -R -nE 'sqlx|PgPool|DATABASE_URL' crates/wyd-server/src | wc -l` = 0. O corpo do
`CNF` traz roster e cofre zerados e `Coin=0` — não há personagem, inventário nem sessão de jogo.

**O que quebra.** Depois do `CNF`, o cliente manda a seleção; `manter_sessao` consome o frame, loga
`result=tolerado camada=selecao` e não responde. O cliente não chega à tela de personagem nem ao
mundo: o `EPROD` não existe. O único opcode servido é `_MSG_AccountLogin`
(`crates/wyd-server/src/login/mod.rs:165`); qualquer outro encerra a conexão antes do login.

**Bloqueio de execução.** Nenhum: o binário sobe e o login roda com o arquivo de contas. Sem
`contas.dev`, o processo loga `motivo=contas... login nao publicado`, que é o comportamento
documentado; não é defeito.

**O que isso destrava.** A ordem wire-first: o fio para na seleção, não no banco. Expandir o DB
antes de a seleção existir otimiza o secundário; a próxima decisão é o passo 0 do esqueleto
(seleção + cena), usando a tabela acima como linha de base.

## 5. Manutenção

1. O dono responde na pergunta numerada ou na mensagem de origem.
2. A resposta é registrada no `lacunas.md` do sistema e em `docs/lacunas.md` §4, com data, dono e artefato.
3. Só então o estado muda nesta pauta; uma resposta verbal não altera o ledger.
4. Se a resposta for "não", a objeção volta ao dono e o item continua bloqueado.
5. Se um item fechar, ele sai do índice e permanece no histórico do ledger; esta página não mantém uma segunda cópia do estado.

## 6. Limites

- Não cria issue, board, commit, push, deploy, ADR ou mensagem; nada foi enviado.
- Não substitui o ledger nem os documentos donos: consolida a leitura e o critério de pronto.
- Não reabre decisão já fechada (`OPS-03.1`–`OPS-03.5`, `D-06`, `Q-SERIE-1`, `Q-SEP-1`, `LCLI-02`,
  `Q-SKILL-1` e `OPS-06`, as duas últimas de 2026-11-29).
- Não mantém item fechado no índice: `OPS-06` fechou sem ter entrado nele, e o estado das duas está
  em `docs/lacunas.md` §2 e §4 — esta página só registra que a decisão não volta.
- Não inventa provedor, custo, RPO/RTO, limite, charset ou data; onde o dado não existe, o critério de pronto exige a medição.

## 7. Itens do dono que não são lacuna de sistema (todos contados no índice)

`GOV-01`–`GOV-07` não têm linha em `lacunas.md` e **não ficam fora da contagem**: são as **7 decisões do dono** registradas no índice (§2), decididas em 2026-12-06; os **7 abertos** são bloqueios de execução. `GOV-06` (foco das frentes) e `GOV-07` (importar a #230) eram os dois itens que viviam nesta seção; entraram no índice em 2026-12-06 para não restar decisão do dono fora da contagem canônica.
## 8. Organização da árvore — medição de 2026-12-06

Medição da **árvore de trabalho** (não do `HEAD`: há alterações não commitadas), feita em 2026-12-06 e
remedida em 2026-12-07 com `git ls-files`, `git grep` e os comandos deste seção. Mesma regra da §4.1: item que afirma "não existe
arquivo" carrega o comando e a data. **Nada foi movido, renomeado ou versionado nesta rodada.**

### 8.1 Premissa refutada — "testes soltos na raiz"

| Premissa | Comando (2026-12-06) | Resultado |
|---|---|---|
| "há arquivos de teste na raiz" | `git ls-files \| awk -F/ 'NF==1' \| wc -l` e `git ls-files \| awk -F/ 'NF==1' \| grep -icE 'test\|spec'` | **16 arquivos na raiz, 0 de teste** (todos configuração: `Cargo.toml`, `Cargo.lock`, `Makefile`, Compose, `AGENTS.md`, `README.md`, `LICENSE`, `rust-toolchain.toml`, `.dockerignore`, `.gitattributes`, `.gitignore`, `.pre-commit-config.yaml`, `.env.example`) |
| "os testes não seguem a estrutura do código" | `git ls-files '*.rs' '*.py' '*.mjs' '*.ts' \| grep -iE '(test\|spec)' \| grep -vcE '(^\|/)tests?/'` | **2**, ambos falso positivo: `crates/wyd-db/src/provision/domain/spec.rs` (domínio, não teste) e `wyd-ops/src/wyd_ops/gate/checks/testes.py` (verificador). Todo arquivo de teste versionado mora em `<pacote>/tests/` do dono. |
| "falta pasta dedicada por dono" | `git ls-files 'crates/*/tests/**' 'wyd-ops/tests/**' 'wyd-portal/tests/**' 'wyd-client/tools/tests/**' \| wc -l` | **142** arquivos, todos sob `tests/` do crate/pacote/site: Rust por crate, Python espelhando `src/wyd_ops/`, Node em `tests/node/`, portal por categoria. |

A estrutura por dono já existe. O que existe de fato são marcadores e pendências de commit listados em §8.2.

### 8.2 Achados medidos

| Item | O que está errado | Comando (2026-12-06) | Resultado | Risco | Custo |
|---|---|---|---|---|---|
| `ORG-01` | fonte em língua errada na pasta de outro dono | (2026-12-07) `git ls-files 'crates/**/*.py' 'crates/*.py' \| wc -l`; `git ls-files 'wyd-ops/**/*.rs' 'wyd-portal/**/*.rs' \| wc -l`; `git ls-files 'crates/*/*.sh' 'crates/*/Makefile' 'crates/*/*.mjs' 'crates/*/*.py' \| wc -l` | **0, 0, 0** | nenhum medido | 0 |
| `ORG-02` | módulo órfão (arquivo `.rs` que nenhum `mod` referencia) | (2026-12-07) §8.3 `C1` (`git ls-files` + `grep`) | **0 de 185** arquivos de `crates/*/src` | nenhum | 0 |
| `ORG-03` | duplicação entre crates: `fnv1a` e `sondar` — **resolvido em 2026-12-09** | (2026-12-07) `git grep -n "fn fnv1a" -- crates`; `git grep -n "fn sondar" -- crates` | era `fnv1a` em `wyd-bots/src/reporting/mod.rs:136` e `wyd-sim/src/scenario/mod.rs:138`; `sondar` com a mesma assinatura `pub fn sondar(endereco: &str) -> std::io::Result<bool>` em `wyd-admin/src/http/mod.rs:819` (era 839 antes da fusão dos avaliadores em memória, 2026-12-08) e `wyd-server/src/health/mod.rs:150` (o terceiro `sondar`, `wyd-db/src/bin/wyd-db-boot.rs:139`, é outro). **Depois:** `fnv1a` existe uma vez, em `crates/wyd-sim/src/hash.rs`, e `scenario` e `crates/wyd-bots/src/reporting/mod.rs` a consomem (o `wyd-bots` ganhou a dependência `wyd-sim`); `sondar` e `status_ok` existem uma vez, em `crates/wyd-net/src/probe.rs`, e os dois serviços as publicam com `pub use`, sem mudar caminho nem assinatura (`crates/wyd-admin/src/http/mod.rs`, `crates/wyd-server/src/health/mod.rs`) | correção em uma cópia não chega na outra; teste de uma não cobre a outra | feito em 2026-12-09: `git grep -n "fn fnv1a" -- crates` acha **0** fora de `hash.rs`, `fn sondar(` só na `probe` e no `wyd-db` (outra função), e o teste `sondar_le_a_linha_de_status_do_proprio_processo` exercita a sonda comum |
| `ORG-04` | `.cargo/config.toml` versionado e não ignorado (premissa refutada) | (2026-12-07) `git ls-files.cargo \| wc -l`; `git check-ignore -v.cargo/config.toml` | **1**; não ignorado (exit 1) — resolvido em 2026-12-07 com `git add.cargo/config.toml` | `--remap-path-prefix /=/` e `SOURCE_DATE_EPOCH=0` valem só nesta máquina; clone e CI não reproduzem o build | minutos: versionar ou ignorar |
| `ORG-05` | `perf_budget.rs` não versionado e auto-descoberto — **resolvido por remoção em 2026-12-07** | (2026-12-07) `git ls-files crates/wyd-sim/tests/perf_budget.rs \| wc -l`; `test -f crates/wyd-sim/tests/perf_budget.rs` | **0**; arquivo ausente. Medição local antes da remoção, 5 corridas: `damage_chain` **112–245 ns/iter** (orçamento 500 ns) e `executar` **163–393 ms/10k** (orçamento 1 s); nenhuma medição de CI | orçamento de parede em runner compartilhado vira flake sem dado de CI; o teste nunca rodou no CI porque não era rastreado | 0 (removido) |
| `ORG-06` | 17 fixtures sem o nome citado em `.rs` — **refutado como defeito** | (2026-12-07) §8.3 `C3`; `git grep -n "read_dir" -- crates/wyd-db/tests \| wc -l` | 17; **6** chamadas de `read_dir` | nenhum: são lidas por diretório (`runner_pg.rs:65`, `contrato/contrato_migrations.rs:283`, `sistema/reversibilidade_pg.rs:75`) | 0 |
| `ORG-07` | `.gitkeep` em pasta que já tem dono | (2026-12-07) §8.3 `C2` (`git ls-files` + `ls`) | **35** marcadores; 3 convivem com conteúdo: `wyd-portal/src/admin` (1 versionado), `wyd-client/tools` (5 versionados) e `wyd-portal/tests/contrato` (1 não versionado) | marcador de "pasta vazia" mente em pasta implementada; a página de estrutura §2.4 diz que `.gitkeep` só fica em pasta reservada | 5 min |
| `ORG-08` | árvore documentada diverge da real | (2026-12-07) `git ls-files 'crates/*/Cargo.lock' \| wc -l` contra `estrutura-de-pastas-e-modulos.md:123` | **0** locks por crate (lock único na raiz, `ADR-OPS-0001`); a página afirma `Cargo.lock` dentro de cada crate | quem seguir a página recria lock por crate e quebra o `ADR-OPS-0001` | 1 linha |
| `ORG-09` | gate `frescor` existe só na árvore de trabalho | (2026-12-07) `git ls-files wyd-ops/src/wyd_ops/gate/checks/frescor.py wyd-ops/tests/test_frescor.py \| wc -l`; `git cat-file -e HEAD:wyd-ops/src/wyd_ops/gate/checks/frescor.py`; `git show HEAD:wyd-ops/src/wyd_ops/gate/registry.py \| grep -c frescor` | **0**; "não existe no `HEAD`"; **0** | `make gate-fast` local prova um domínio que o CI não roda; commitar o `registry.py` sozinho quebra o CI por import ausente | commitar os 3 arquivos juntos |
| `ORG-10` | pastas `tests/` do planejamento sem teste | (2026-12-07) `git ls-files 'planejamento-0.1.0/*/tests/.gitkeep' \| wc -l`; `git ls-files 'planejamento-0.1.0/*/tests/**' 'planejamento-0.1.0/*/tests/*' \| grep -c '\.md$'` | **12** `.gitkeep`, **13** `.md`, 0 executável | pasta chamada `tests` sem teste no planejamento é a origem provável da premissa de §8.1 | 10 min para decidir |

### 8.3 Comandos completos

`C1` — módulos órfãos (`0` é o esperado):

```bash
for f in $(git ls-files 'crates/*/src/*.rs' 'crates/*/src/**/*.rs'); do
  case "$f" in */lib.rs|*/main.rs|*/mod.rs|*/bin/*) continue;; esac
  b=$(basename "$f".rs); c=${f%%/src/*}
  grep -rqE "mod $b[[:space:]]*[;{]" "$c/src" || echo "ORFAO $f"
done
```

`C2` — `.gitkeep` e o que há ao lado:

```bash
git ls-files '*.gitkeep' | wc -l
for d in wyd-portal/src/admin wyd-portal/tests/contrato wyd-client/tools wyd-portal/public; do
  echo "$d versionados=$(git ls-files "$d" | grep -vc '\.gitkeep$') nao_versionados=$(git ls-files --others --exclude-standard "$d" | wc -l)"
done
```

`C3` — fixture sem referência nominal:

```bash
for f in $(git ls-files 'crates/*/tests/resources/**' 'crates/*/tests/fixtures/**'); do
  case "$f" in *.rs) continue;; esac
  git grep -q "$(basename "$f")" -- crates || echo "$f"
done | wc -l
```

### 8.4 Decisões do dono — perguntas fechadas

| # | Pergunta | Opções | Recomendação e motivo |
|---|---|---|---|
| `ORG-Q1` | O `.cargo/config.toml` é experimento local ou config de build versionável? | **A)** versionar; **B)** ignorar; **C)** manter solto | **A.** É config de reprodutibilidade (`--remap-path-prefix`, `SOURCE_DATE_EPOCH`), o `layout` já autoriza `.cargo` e custa 1 arquivo; mantê-lo solto faz o CI e o clone buildarem diferente. |
| `ORG-Q2` | Destino do `perf_budget.rs`? | **A)** remover; **B)** versionar com orçamento medido no CI e margem; **C)** job de benchmark fora do `cargo test` | **A executada em 2026-12-07:** arquivo removido. Cinco corridas locais deram 112–245 ns/iter em `damage_chain` (variância ~2,2×) e 163–393 ms/10k em `executar`, sem nenhuma medição em runner; sem esse dado não há base para congelar 500 ns. **C** volta quando existir job de benchmark com orçamento estável. |
| `ORG-Q3` | Renomear a pasta `unitario` (sob `wyd-ops/tests`) para `node`? | **A)** renomear; **B)** manter e documentar | **A executada em 2026-12-07:** pasta movida para `wyd-ops/tests/node`; atualizados `ci.yml`, plano de testes, `AGENTS.md` §9, o gate `testes` (`NODE`) e as demais citações que apontavam para o caminho antigo. O caminho agora diz o runtime. |
| `ORG-Q4` | Pastas `tests/` do planejamento (12 com `.gitkeep`)? | **A)** manter só `wyd-db` (tem página) e remover as 11 restantes; **B)** renomear todas para `specs/`; **C)** manter como estão | **A.** Marcador de pasta vazia chamado `tests` foi o que gerou a premissa falsa de §8.1; `wyd-db` fica porque tem `specs/` e `alvos/` reais. |
| `ORG-Q5` | Marcadores `.gitkeep` com dono implementado? | **A)** remover os 3 e manter só `wyd-portal/public` e pastas reservadas; **B)** manter todos | **A.** A página de estrutura §2.4 já diz que `.gitkeep` só fica em pasta reservada; o marcador em `src/admin` e `wyd-client/tools` contradiz a página. |
| `ORG-Q6` | Corrigir `estrutura-de-pastas-e-modulos.md:123` ("`Cargo.lock`" por crate)? | **A)** corrigir a linha; **B)** deixar | **A.** Custa 1 linha e a página é dona da árvore; hoje ela contradiz o `ADR-OPS-0001` (lock único). |
| `ORG-Q7` | O gate `frescor` entra no repositório? | **A)** commitar `frescor.py`, `test_frescor.py`, `registry.py` e o plano juntos; **B)** reverter o domínio | **A decidida em 2026-12-07:** os três arquivos foram para o índice juntos (`git ls-files --stage` = 3); o commit ainda não foi feito, então o `HEAD` segue sem o domínio. Sem o `registry.py` na mesma leva, o CI quebraria por import ausente. |
| `ORG-Q8` | Uma issue ou três? | **A)** 1 issue de higiene (Q1–Q6) + 1 issue para `frescor` (Q7); **B)** 1 issue única; **C)** 3 issues | **A.** `frescor` é código de gate com DoD próprio e risco de CI; o resto é higiene de minutos, sem dependência entre as partes. |

### 8.5 Limites desta seção

- Não move, renomeia nem versiona arquivo: registra o que os comandos mostram e pergunta ao dono.
- Não substitui a §4.1: o gate `frescor` continua olhando os 7 itens de execução; esta seção segue o
  mesmo formato por disciplina, não por exigência do check.
- A medição é da árvore de trabalho de 2026-12-06; `ORG-04`, `ORG-05` e `ORG-09` mudam de resultado no
  primeiro commit que tocar esses arquivos, e a linha precisa ser refeita antes de decidir.


## 9. Fronteira do portal `wyd_portal` × `game` (2026-12-07)

Medição datada do estado atual, com comando e resultado:

| Premissa | Comando (2026-12-07) | Resultado |
|---|---|---|
| o BFF do portal não escreve em `game.` | `grep -rn 'INSERT INTO game\.\|UPDATE game\.' wyd-portal/src --include='*.ts' \| wc -l` | **0** |
| o cadastro usa o comando do `wyd-admin` | `grep -rn 'adminPostServico("/accounts"' wyd-portal/src` | `conta.ts:74` |
| a escrita autorizada mora no `wyd-admin` | `grep -rn 'INSERT INTO game.account' crates/wyd-admin/src` | `banco/conta.rs:182` |
| não há função `SECURITY DEFINER` no `wyd-db` | `grep -rn 'SECURITY DEFINER' crates/wyd-db/migrations \| wc -l` | **0** |

Provas executáveis: `crates/wyd-admin/tests/sistema/conta.rs` (caminho autorizado cria conta e carteira com
`coin = 0` contra PostgreSQL) e `crates/wyd-db/tests/sistema/sistema_sessoes.rs::fronteira_por_papel`
(`wyd_portal` recebe `42501` em `INSERT INTO game.account`). Detalhe na seção “Fronteira demonstrável”
do `ADR-POR-0002`.

| # | Pergunta | Alternativas | Evidência | Estado |
|---|---|---|---|---|
| `POR-F1` | `GRANT` mínimo em `game.account`/`game.account_wallet` ao `wyd_portal` volta à mesa? | (a) manter o comando no admin; (b) conceder `INSERT` ao portal e apagar a rota | `grep... wyd-portal/src` = **0** (2026-12-07) | aberta; decisão do dono |
| `POR-F2` | Criar função `SECURITY DEFINER` no `wyd-db` para o cadastro? | (a) comando no admin; (b) função `SECURITY DEFINER` | `grep -rn 'SECURITY DEFINER' crates/wyd-db/migrations \| wc -l` = **0** (2026-12-07) | aberta; decisão do dono |
