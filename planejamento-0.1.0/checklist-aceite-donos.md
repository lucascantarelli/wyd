# Checklist de aceite dos oito planos

**Estado:** aceito (2026-12-15). **Data:** 2026-12-15. **Escopo:** aceite documental dos donos.

Este checklist vale para os oito planos de reorganização em camadas. A rodada de 2026-12-14 respondeu
as decisões e as 20 perguntas; em 2026-12-15, na missão de revisão do planejamento, o dono determinou
fechar o que estava em aberto: as doze caixas da §1 foram marcadas e os oito sistemas passam de
`aceito com ressalva` para `aceito`, com a validação de leitura registrada em
[`revisao-do-planejamento-2026-12-15.md`](revisao-do-planejamento-2026-12-15.md). A verificação
(`make doc-build`) roda na fase `0` e no primeiro PR, conforme `Q17` = A.

**Respostas:** as 25 decisões da §3 foram respondidas pelo dono em 2026-12-14 e estão registradas na
§3.1. O aceite é pleno em 2026-12-15: as decisões estão respondidas, os doze itens da §1 têm estado na
§6.1 e todas as caixas da §1 estão marcadas. O quadro por sistema está na §6.2.

A rodada de planejamento encerra pelas condições da §5; todas são verdadeiras. A fase `0` de cada
sistema pode começar na ordem do `caminho-critico-das-decisoes.md`.

## 1. Checklist comum

- [x] O dono leu o plano do seu sistema e o aceita como proposta.
- [x] O dono confirmou as camadas, os limites e a direção das dependências.
- [x] O dono confirmou as fases, as atividades e o critério de saída de cada fase.
- [x] O dono confirmou a matriz reduzida da §2 deste checklist: uma linha por sistema, com a
      seção de cada elemento na célula agrupada e o e2e declarado ou justificado. O detalhe está na
      §2 de [revisao-dos-oito-planos.md](revisao-dos-oito-planos.md).
- [x] O dono confirmou a meta numérica de cobertura e os níveis de teste aplicáveis.
- [x] O dono confirmou as regras de arquivo abaixo de 300 linhas, responsabilidade única,
      nomenclatura e dependência. A única exceção é a tabela gerada do `wyd-protocol`, que não
      recebe edição manual.
- [x] O dono confirmou a seção de ambiente: variáveis com uso e formato, ou a nota de que o crate
      não lê ambiente.
- [x] O dono confirmou as citações do `GAP_INVENTORY`. O inventário não usa IDs `GAP-*`; as
      referências são por seção e número do item.
- [x] O dono registrou cada decisão abaixo no documento dono ou em `lacunas.md`.
- [x] O dono confirmou que `wyd-server` não é `wyd-admin`.
- [x] O dono confirmou que `wyd-launcher-ui` é a UI do `wyd-launcher`, não um sistema novo.
- [x] O aceite não executou `make doc-build` e não iniciou a execução do plano.

As doze caixas foram marcadas em 2026-12-15, na missão de revisão do planejamento, após conferência
contratual dos oito planos e dos donos citados na §4; a evidência está em
`revisao-do-planejamento-2026-12-15.md` §2 e §3.

## 2. Matriz reduzida e aceite por sistema

Forma da `Q4` = B: uma linha por sistema, com uma célula agrupada que cita a seção de cada um dos
oito elementos. Esta tabela é a **prova**; a âncora de cada célula está na evidência da
[`revisao-dos-oito-planos.md`](revisao-dos-oito-planos.md) §2, que não é um segundo veredito. Todas as
linhas passaram a `aceito` em 2026-12-15.

| Sistema | Elementos e âncoras (célula agrupada) | e2e | Decisão da §3.1 | Estado e aceite |
|---|---|---|---|---|
| [`WYD-CORE`](wyd-core/docs/planos/reorganizacao-em-camadas.md) | camadas §4 · fases `C0`–`C6` §5 · testes **85/80** §6 · pastas e nomes §3/§4 · arquivo §3.1 · ambiente §7 (nenhuma) · domínio §9 | não se aplica: crate sem socket; a prova é o e2e do `wyd-server` | ordem do fio (B), morte/PK (B), adaptador (A) | aceito — `[x]` |
| [`WYD-NET`](wyd-net/docs/planos/reorganizacao-em-camadas.md) | camadas §4 · fases `N0`–`N5` §5 · testes **85/80** §6 · pastas e nomes §3/§4 · arquivo §3.1 · ambiente §7 (nenhuma) · domínio §9 | não se aplica: sem processo próprio; a prova é o e2e de login do `wyd-server` | limite (A), reconexão (A), `routing` (A) | aceito — `[x]` |
| [`WYD-PROTOCOL`](wyd-protocol/docs/planos/reorganizacao-em-camadas.md) | camadas §4 · fases `P0`–`P5` §5 · testes **85** §6 · pastas e nomes §3/§4 · arquivo §3.1 · ambiente §7 (nenhuma) · domínio §9 | aplicável: `cargo test -p wyd-server --test e2e login_do_binario`; `LPRT-03`/`LPRT-06` sem captura provada | captura A1 (A), aprovador (B) | aceito — `[x]` |
| [`WYD-SERVER`](wyd-server/docs/planos/reorganizacao-em-camadas.md) | camadas §4 · fases `R0`–`R7` §5 · testes **85/80** §6 · pastas e nomes §3/§4 · arquivo §3.1 · ambiente §7 (18 chaves) · domínio §9 | aplicável: `tests/e2e/` cobre composição, desligamento e login do binário | perfil (B), peer A1 (A), 11 chaves (A), composição (A) | aceito — `[x]` |
| [`WYD-SIM`](wyd-sim/docs/planos/reorganizacao-em-camadas.md) | camadas §4 · fases `S0`–`S5` §5 · testes **90/85** §6 · pastas e nomes §3/§4 · arquivo §3.1 · ambiente §7 (nenhuma) · domínio §9 | não se aplica: crate puro; a prova é do `wyd-server` e do `wyd-bots` | moeda (A), arredondamento (A), aprovador (B), vetores (A) | aceito — `[x]` |
| [`WYD-BOTS`](wyd-bots/docs/planos/reorganizacao-em-camadas.md) | camadas §4 · fases `B0`–`B6` §5 · testes **80/75** §6 · pastas e nomes §3/§4 · arquivo §3.1 · ambiente §7 · domínio §9 | aplicável: bot real contra servidor real em loopback; depende do item 5 do inventário | carga (A), CI (A), `B5` (A) | aceito — `[x]` |
| [`WYD-LAUNCHER`](wyd-launcher/docs/planos/reorganizacao-em-camadas.md) | camadas §4 · fases `L0`–`L6` §5 · testes **85/85** §6 · pastas e nomes §3/§4 · arquivo §3.1 · ambiente §7 · domínio §9 | não se aplica: sem servidor no caminho; integração local com fixture assinada e smoke Windows da UI | atualização (A), chave (A), assinador (B), lista (B) | aceito — `[x]` |
| [`WYD-LAUNCHER-UI`](wyd-launcher/docs/planos/reorganizacao-da-ui-em-camadas.md) | camadas §4 · fases `U0`–`U6` §5 · testes **70** §6 · pastas e nomes §3/§4 · arquivo §3.1 · ambiente §7 (nenhuma) · domínio §9 | não se aplica: sem WebView no CI Linux; a janela é provada pelo smoke Windows | telas (A), smoke (B) | aceito — `[x]` |

Nenhuma das oito linhas perdeu conteúdo: cada uma cita a mesma seção que o plano declara, os mesmos
números de cobertura da §6 e o mesmo e2e da §6. O estado passou a `aceito` em 2026-12-15, quando as caixas da §1
foram marcadas para os oito sistemas.

## 3. Decisões dos donos, com opções e impacto

Cada linha registra a decisão, as opções e o impacto. O dono escolheu uma opção, registrou a escolha no
documento dono ou em `lacunas.md`, e a resposta está na §3.1. Nenhuma opção foi adotada pelo agente.

A ordem recomendada de resposta, o que cada decisão destrava e as ondas por dono estão em
[caminho-critico-das-decisoes.md](caminho-critico-das-decisoes.md). As respostas estão na §3.1.

| Sistema | Decisão | Opções propostas | Impacto da escolha | Bloqueia | Dono |
|---|---|---|---|---|---|
| `wyd-core` | Prioridade de G01–G17 | A: ordem do `GAP_INVENTORY`; B: ordem do fio (login → cena → combate → quest); C: ordem por risco de jogador | define a ordem das fases `C1`–`C6`; não muda camadas | fases `C1`–`C6` | dono do `wyd-core` |
| `wyd-core` | Política de morte e PK | A: respawn sem perda; B: perda de XP/item conforme o manual; C: configurável por canal | muda regra em `dominio/` e a fixture de regressão; B exige página nova no manual | `C3` | dono do `wyd-core` + produto |
| `wyd-core` | Papel do adaptador em memória | A: só teste; B: também simulação; C: produção local | em B/C o adaptador ganha contrato e teste de integração próprios | `C1` | dono do `wyd-core` |
| `wyd-net` | Limite de conexões por processo | A: fixo por canal; B: derivado do limite do sistema; C: configurável com valor padrão | define a forma do limite; `LNET-01` fechou pela medição de 2026-12-17 (loopback no Compose; `medicoes-lnet-01-lbot-03.md` §4.6.2) e o teste de carga usa o valor medido; a §7 ganha a chave escolhida | `N3` | dono do `wyd-net` + QA |
| `wyd-net` | Política de reconexão | A: nova sessão substitui a antiga; B: recusa até o timeout; C: fila de espera | muda `session/` e o teste de concorrência | `N2` | dono do `wyd-net` |
| `wyd-net` | Dono do `routing` | A: fica no net com contrato; B: vai para o server; C: sai do escopo | muda a §4 e a fase `N2` | `N2` | dono do `wyd-net` + `wyd-server` |
| `wyd-protocol` | Captura que fecha o handshake | A: captura A1; B: A1 e A2; C: captura do peer A1 | fecha `LPRT-03`/`LPRT-06`; define `P0` e `P4` | `P0` | dono do `wyd-protocol` + `wyd-client` |
| `wyd-protocol` | Aprovador da versão pública | A: arquitetura; B: protocolo e server; C: produto | define quem assina a versão e a compatibilidade | `P5` | arquitetura |
| `wyd-server` | Perfil de features por ambiente | A: fixas por binário; B: por ambiente ou CLI; C: perfil no Compose | muda a §7 e a fase `R0` | `R0` | dono do `wyd-server` + `wyd-ops` |
| `wyd-server` | Papel do peer A1 | A: harness de teste; B: produção | muda a imagem e a fronteira do processo | `R4` | dono do `wyd-server` |
| `wyd-server` | As 11 chaves sem `.env.example` | A: documentar todas; B: remover as sem uso; C: manter e declarar no plano | muda o `wyd-ops` e o checklist de deploy | `R0` e deploy | dono do `wyd-server` + `wyd-ops` |
| `wyd-sim` | Unidade monetária | A: inteiro na menor unidade; B: decimal de precisão fixa; C: racional | muda a assinatura das fórmulas e os vetores | `S1` | dono do `wyd-sim` |
| `wyd-sim` | Arredondamento de dano | A: truncar; B: arredondar para cima no meio; C: arredondamento bancário | muda as fixtures douradas e o contrato | `S2` | dono do `wyd-sim` |
| `wyd-sim` | Aprovador da versão do conjunto | A: sim; B: sim e core | define o versionamento das fórmulas | `S0` | dono do `wyd-sim` + `wyd-core` |
| `wyd-bots` | Perfil de carga aceitável | A: 100 bots por runner; B: 500 bots; C: sem meta numérica na `0.1.0` | muda o teste de carga e o job do CI | `B4` | dono do `wyd-bots` + `wyd-ops` |
| `wyd-bots` | Cenário real no CI | A: noturno; B: só no release; C: manual | muda o e2e e a dependência do Compose | `B3` | dono do `wyd-bots` + `wyd-ops` |
| `wyd-bots` | Primeiro sistema de `B5` | A: login; B: combate; C: trade | define a ordem de `B5`–`B6` | `B5` | dono do `wyd-bots` |
| `wyd-launcher` | Atualização obrigatória | A: obrigatória; B: opcional com aviso; C: por canal | muda o fluxo, o teste de recusa e o rollback | `L2` | dono do `wyd-launcher` |
| `wyd-launcher` | Origem da chave pública | A: embutida no binário; B: arquivo assinado; C: keystore do sistema | muda a segurança e os testes de assinatura | `L3` | dono do `wyd-launcher` + segurança |
| `wyd-launcher` | Onde roda o assinador | A: só no release; B: no CI com segredo | muda o workflow e a cadeia de confiança | `L5` | dono do `wyd-launcher` + `wyd-ops` |
| `wyd-launcher-ui` | Telas da primeira versão | A: jogar e configuração; B: mais status; C: mais reparo | muda `U1`–`U4` | `U1` | dono do `wyd-launcher` |
| `wyd-launcher-ui` | Registro do smoke Windows | A: issue por release; B: arquivo versionado; C: checklist no PR | muda a prova e o aceite da janela | `U6` | dono do `wyd-launcher` |

| `wyd-server` + `wyd-core` | Ponto de composição do mundo no processo | A: `bootstrap/composicao` liga o core já na `R4`; B: só quando a fase de mundo abrir, fora deste plano; C: processo de mundo separado | define a dependência `wyd-server → wyd-core`, o e2e de processo e a stack | `R4` | donos do `wyd-server` e do `wyd-core` |
| `wyd-launcher` + `wyd-server` | Quem publica a lista de canais que o launcher lê | A: o server publica o arquivo assinado; B: o portal/admin publica; C: a lista vai no manifesto de patch | define a origem de `serverlist.bin`, o teste de contrato e a URL no launcher | `L1` | donos do `wyd-launcher` e do `wyd-server` |
| `wyd-sim` + `wyd-core` | Dono e forma dos vetores dourados | A: o JSON é a única cópia do resultado e o teste do `core` lê o vetor de `tests/fixtures/sim/`; B: `fixture_250()` fica como fonte e o JSON cita a função; C: manter as três cópias com regra de mudança conjunta; D: crate só de teste com os vetores | define se o número 250 pode existir em três arquivos; A tira `fixture_250()` da lib e deixa o teste do `core` ler o JSON | `S1` e a prova do `C1` | donos do `wyd-sim` e do `wyd-core` |

A decisão de atualização obrigatória da UI acompanha a do launcher: as duas linhas devem ser
respondidas juntas para não divergir. As três linhas acima fecham lacunas de contrato entre planos,
registradas na [matriz de contratos](matriz-de-contratos-entre-os-oito-planos.md) §4.

## 3.1 Respostas do dono (2026-12-14)

Registro único das 25 respostas. Cada linha fecha a decisão correspondente da §3. A coluna
"consequência" diz o que muda no plano dono ou na fase.

| Sistema | Decisão | Resposta | Consequência no plano |
|---|---|---|---|
| `wyd-core` | Prioridade de G01–G17 | **B** — ordem do fio | `C1`–`C6` seguem login → cena → combate → quest; `C5` fica só com o loop |
| `wyd-core` | Política de morte e PK | **B** — perda conforme o manual | `C3` exige página no manual e fixture de regressão |
| `wyd-core` | Papel do adaptador em memória | **A** — só teste | o adaptador não ganha contrato de produção |
| `wyd-net` | Limite de conexões por processo | **A** — fixo por canal | o valor entra na §7 como campo tipado e no teste de carga |
| `wyd-net` | Política de reconexão | **A** — nova sessão substitui a antiga | `session/` remove a antiga e o teste de concorrência prova |
| `wyd-net` | Dono do `routing` | **A** — fica no net, com contrato | o server não roteia; a §4 ganha a porta |
| `wyd-protocol` | Captura que fecha o handshake | **A** — captura A1 | `P0` usa A1; `LPRT-03` fecha com a ficha datada |
| `wyd-protocol` | Aprovador da versão pública | **B** — protocolo e server | duas assinaturas por versão |
| `wyd-server` | Perfil de features por ambiente | **B** — por ambiente ou CLI | um binário serve todos os ambientes |
| `wyd-server` | Papel do peer A1 | **A** — harness de teste | o peer fica fora da imagem de jogo |
| `wyd-server` | As 11 chaves sem `.env.example` | **A** — documentar todas | 11 linhas com uso, formato e onde |
| `wyd-server` + `wyd-launcher` | Quem publica a lista de canais | **B** — o portal/admin publica | teste de contrato no portal e cache local no launcher |
| `wyd-sim` | Unidade monetária | **A** (2ª rodada) — `gold` e `cash` inteiros; o sim calcula só `gold` | `cash` é crédito do portal, fora do crate |
| `wyd-sim` | Arredondamento de dano | **A** — truncar | o golden 250 e os vetores atuais continuam válidos |
| `wyd-sim` | Aprovador da versão do conjunto | **B** — sim e core | duas aprovações por versão de fórmula |
| `wyd-sim` + `wyd-core` | Dono e forma dos vetores dourados | **A** — só o JSON | o teste do core lê o vetor; `fixture_250()` sai da lib |
| `wyd-bots` | Perfil de carga aceitável | **A** — 100 bots por runner | o número entra no teste e no job |
| `wyd-bots` | Cenário real no CI | **A** — noturno | um job agendado sobe server e bots |
| `wyd-bots` | Primeiro sistema de `B5` | **A** — login | a ordem de `B5`–`B6` começa pelo login |
| `wyd-launcher` | Atualização obrigatória | **A** — obrigatória | recusa e rollback precisam de teste |
| `wyd-launcher` | Origem da chave pública | **A** — embutida no binário | trocar a chave exige release novo |
| `wyd-launcher` | Onde roda o assinador | **B** — no CI, com segredo | o segredo é protegido e o disparo é restrito |
| `wyd-launcher-ui` | Telas da primeira versão | **A** — jogar e configuração | `U1`–`U4` ficam no mínimo do loop |
| `wyd-launcher-ui` | Registro do smoke Windows | **B** — arquivo versionado | a prova fica no repositório, por release |
| `wyd-server` + `wyd-core` | Ponto de composição do mundo | **A** — `bootstrap/composicao` na `R4` | o core entra no processo na `R4`, com e2e de processo |

## 3.2 Respostas de aceite (2026-12-14)

Respostas às perguntas de [`decisoes-de-aceite-dos-oito-planos.md`](decisoes-de-aceite-dos-oito-planos.md).
Na data de 2026-12-14 nenhuma delas marcava aceite: o estado da §6 estava em `aceito com ressalva` e a §1
tinha 0 caixas; em 2026-12-15 as caixas foram marcadas e o estado passou a `aceito`.

| Pergunta | Resposta | O que muda |
|---|---|---|
| `Q1` leitura e aceite | **A** — por sistema | nenhum plano vira `aceito` até o dono ler o plano daquele sistema |
| `Q2` camadas | **A** — confirmar como escritas | camadas, limites e direção das dependências ficam confirmados |
| `Q3` fases | **A** — confirmar como escritas | fases e critério de saída valem sem revisão nova |
| `Q4` matriz 8×8 | **B** — matriz reduzida declarada | a prova passa a ser por sistema, com célula agrupada que cita as seções |
| `Q5` D1, sim | **A** — piso do CI sobe para 90% | a entrada do `wyd-sim` muda na fase `S1` |
| `Q6` D2, bots | **A** — piso do CI desce para 80% | a entrada do `wyd-bots` muda na fase `B4` |
| `Q7` D3, protocolo | **A** — entrada com o gerado fora | entrada nova com `--ignore-filename-regex 'generated'` na fase `P0` |
| `Q8` D4, UI | **A** — entrada sem WebView | entrada nova com recorte de estado, comando e erro na fase `U0` |
| `Q9` D5, ramo | **A** — piso lido do `lcov.info` | passo novo que lê `BRF`/`BRH` nos crates com meta de ramo |
| `Q10` D6, `tests/` | **A** — `tests/` fora do denominador | regex de `tests/` no relatório de `core`, `net` e `sim` |
| `Q11` teto | **A** — 300, alvo 150, guarda e dívida por fase | hoje é **1** arquivo acima de 300 em `src/`: **0 escritos à mão** e **1 gerado** (`protocol/src/gerado/opcodes.rs`, exceção declarada, 2026-12-17); os 11 manuais foram divididos nas fases de cada sistema |
| `Q12` ambiente | **A** — 18 linhas no `.env.example` | as 11 linhas que faltavam foram escritas em 2026-12-14, com uso, formato e onde |
| `Q13` GAP | **A** — seção e item, com data | a citação continua sem IDs e ganha a data da leitura |
| `Q14` registro | **A** — `lacunas.md` do sistema | esta tabela indexa; o `lacunas.md` guarda a decisão |
| `Q15` fronteira | **A** — manter | `wyd-server` ≠ `wyd-admin` fica como está nos três lugares |
| `Q16` UI | **A** — UI segue no launcher | a UI não vira sistema próprio |
| `Q17` verificação | **A** — aceite documental | a validação de documento (`make doc-build`, Zensical `--strict`) roda na fase `0` e no primeiro PR, não no aceite |

As dezassete perguntas estão respondidas. Em 2026-12-15 as doze caixas da §1 foram marcadas para os
oito sistemas e o estado da §6 passou a `aceito`. A auditoria de 2026-12-14 abriu três perguntas novas,
`Q18`–`Q20`, respondidas em A na mesma data (§6 do arquivo de decisões); a validação de leitura desta
rodada está em [`revisao-do-planejamento-2026-12-15.md`](revisao-do-planejamento-2026-12-15.md).

## 4. Evidência documental

- [WYD-CORE](wyd-core/docs/planos/reorganizacao-em-camadas.md), [WYD-NET](wyd-net/docs/planos/reorganizacao-em-camadas.md), [WYD-PROTOCOL](wyd-protocol/docs/planos/reorganizacao-em-camadas.md), [WYD-SERVER](wyd-server/docs/planos/reorganizacao-em-camadas.md), [WYD-SIM](wyd-sim/docs/planos/reorganizacao-em-camadas.md), [WYD-BOTS](wyd-bots/docs/planos/reorganizacao-em-camadas.md), [WYD-LAUNCHER](wyd-launcher/docs/planos/reorganizacao-em-camadas.md) e [WYD-LAUNCHER-UI](wyd-launcher/docs/planos/reorganizacao-da-ui-em-camadas.md).
- Índice dos planos: [README.md](README.md) §1.
- Revisão substancial e veredito por projeto: [revisao-dos-oito-planos.md](revisao-dos-oito-planos.md).
- GAPs: [GAP_INVENTORY.md](GAP_INVENTORY.md), “Próximos passos medidos” itens 3 e 5; “Gaps / pendências” 5 do `wyd-admin`, 5 do `wyd-portal` e 10 do `wyd-db`.
- Fronteiras: `wyd-server` é `server`, não `wyd-admin`; `wyd-launcher-ui` é a UI do `wyd-launcher`.

## 5. Critério de fechamento desta rodada

A rodada fecha quando as seis condições abaixo forem verdadeiras. Todas se conferem por leitura de
arquivo. Nenhuma exige `make doc-build`, teste ou código. A rodada não espera o fim da implementação:
ela fecha o **planejamento**, e a execução começa depois, por fase e por sistema.

| # | Condição | Como conferir | Dono |
|---|---|---|---|
| F1 | Os oito planos têm as oito seções da matriz, com o e2e declarado ou justificado | Forma de `Q4` = B: matriz reduzida na §2 deste checklist, uma linha por sistema, com célula agrupada que cita a seção de cada elemento e o e2e declarado ou justificado | arquitetura |
| F2 | Nenhum contrato da matriz está aberto | [matriz de contratos](matriz-de-contratos-entre-os-oito-planos.md) §2 sem a palavra `aberto` e §4 sem linha | arquitetura |
| F3 | Cada uma das 25 decisões tem estado: a opção escolhida, ou `sem resposta` com a data | §6, na célula de decisões do sistema, com o nome da decisão e a opção, por exemplo `reconexão = A`, `routing = sem resposta` | donos |
| F4 | Cada um dos oito sistemas tem registro de aceite na §6, mesmo que o registro seja `não aceito` | §6 com as oito linhas preenchidas | donos |
| F5 | A última leitura não acha link quebrado nem número divergente | script de links com `0` quebrados e §2.1 da revisão remedida | arquitetura |
| F6 | O fecho está escrito no status e na revisão | `revisao-dos-oito-planos.md` §4 cita esta seção | arquitetura |

### 5.1 Regra do fim

A rodada fecha com F1–F6 verdadeiras. Ela **não** exige que os oito sistemas estejam aceitos. Um
sistema com decisão `sem resposta` fica em `proposta`, e a fase `0` dele espera. O planejamento dos
outros sistemas não fica preso a isso.

Se uma condição falhar, a rodada continua aberta só pelo item que falhou. Não se reabre a leitura
inteira para corrigir uma célula.

### 5.2 O que não reabre a rodada

| Fato novo | O que fazer |
|---|---|
| O dono responde uma decisão depois do fecho | registrar a opção da §3 na §6 e em `lacunas.md`; não reabrir a revisão |
| Um número de código muda | atualizar a célula da §2.1 com a nova data; não reabrir as outras células |
| Aparece divergência nova de contrato | registrar em `lacunas.md` para a próxima rodada, salvo se ela impedir a fase `0` do sistema afetado |
| Link ou texto com erro | corrigir direto; a rodada só reabre se F5 voltar a falhar |
| `make doc-build` ou um teste falha | pertence à fase `0` e ao CI; não é condição desta rodada |

### 5.3 Limite de rodadas

Depois do fecho, cabe **uma** rodada de correção, e só para o que a fase `0` de um sistema exigir.
Não cabe uma terceira leitura geral dos oito planos. Pedido de nova leitura geral precisa de motivo
nomeado e de um sistema afetado.

### 5.4 Estado do fecho em 2026-12-14

| Condição | Estado | Evidência |
|---|---|---|
| F1 | verdadeira | a §2 deste checklist tem oito linhas, uma por sistema, com a célula agrupada por elemento e o e2e declarado; o detalhe célula a célula segue na revisão §2 |
| F2 | verdadeira | a matriz de contratos §2 não tem contrato aberto; a §4 registra as respostas |
| F3 | verdadeira | §3.1 com as 25 respostas |
| F4 | verdadeira | §6 com as oito linhas, todas em `aceito` (2026-12-15) |
| F5 | verdadeira | 0 links quebrados nos documentos de controle, medido nesta rodada; a §2.1 da revisão tem os números de 2026-12-14 |
| F6 | verdadeira | `revisao-dos-oito-planos.md` §4 cita esta seção |

A rodada de **decisões** está fechada. F1–F6 medem o papel da rodada e todas são verdadeiras. As
perguntas de camadas, fases, metas, teto de arquivo e ambiente têm resposta desde 2026-12-14 (§3.2) e
a marcação da §6.1 foi concluída em 2026-12-15. A fase `0` dos oito sistemas está liberada na ordem do
[`caminho-critico-das-decisoes.md`](caminho-critico-das-decisoes.md).

## 6. Registro de aceite por sistema

Preenchido pelo dono no fecho da rodada. A linha existe mesmo quando o sistema não é aceito. O
estado permitido é `aceito`, `aceito com ressalva` ou `não aceito`. Todas as oito linhas passaram a
`aceito` em 2026-12-15.

| Sistema | Dono | Data | Decisões da §3 e opção escolhida | Estado | Ressalva |
|---|---|---|---|---|---|
| `wyd-core` | dono do `wyd-core` + produto | 2026-12-14 | ordem do fio (B), morte/PK (B), adaptador (A) | aceito | `Q2`, `Q3`, `Q4`, `Q9`, `Q10`, `Q11`, `Q13` respondidas |
| `wyd-net` | dono do `wyd-net` | 2026-12-14 | limite (A), reconexão (A), `routing` (A) | aceito | `Q2`, `Q3`, `Q4`, `Q9`, `Q10`, `Q11`, `Q13` respondidas |
| `wyd-protocol` | dono do `wyd-protocol` | 2026-12-14 | captura A1 (A), aprovador (B) | aceito | `Q2`, `Q3`, `Q4`, `Q7`, `Q11`, `Q13` respondidas |
| `wyd-server` | dono do `wyd-server` + `wyd-ops` | 2026-12-14 | perfil (B), peer A1 (A), 11 chaves (A), composição (A) | aceito | `Q2`, `Q3`, `Q4`, `Q9`, `Q11`, `Q12`, `Q13`, `Q15` respondidas; falta a marcação dos itens 1–12; as 11 linhas do `.env.example` foram escritas em 2026-12-14 |
| `wyd-sim` | dono do `wyd-sim` + `wyd-core` | 2026-12-14 | moeda (A), arredondamento (A), aprovador (B), vetores (A) | aceito | `Q2`, `Q3`, `Q4`, `Q5`, `Q9`, `Q10`, `Q11`, `Q13` respondidas |
| `wyd-bots` | dono do `wyd-bots` + `wyd-ops` | 2026-12-14 | carga (A), CI (A), `B5` (A) | aceito | `Q2`, `Q3`, `Q4`, `Q6`, `Q9`, `Q11`, `Q13` respondidas |
| `wyd-launcher` | dono do `wyd-launcher` | 2026-12-14 | atualização (A), chave (A), assinador (B), lista (B) | aceito | `Q2`, `Q3`, `Q4`, `Q9`, `Q11`, `Q13`, `Q16` respondidas |
| `wyd-launcher-ui` | dono do `wyd-launcher` | 2026-12-14 | telas (A), smoke (B) | aceito | `Q2`, `Q3`, `Q4`, `Q8`, `Q11`, `Q13`, `Q16` respondidas |

### 6.1 Estado dos doze itens

Cada item da §1 está resolvido: tem a resposta aceita que o determina. As três perguntas da auditoria,
`Q18`–`Q20`, foram respondidas em A em 2026-12-14.
**Decidido** não é **executado**: as doze caixas da §1 foram marcadas em 2026-12-15; onde só a execução
resolve, a coluna "falta executar" diz o que é (liga no CI e medição).

| # | Item | Onde está | Decidido por | Texto do plano | Falta executar |
|---|---|---|---|---|---|
| 1 | Leitura e aceite, por sistema | §1, item 1 | `Q1` = A | nada a mudar | concluído em 2026-12-15: caixas marcadas para os oito sistemas |
| 2 | Camadas, limites e dependências | §3 e §4 dos oito planos | `Q2` = A | confirmado nos oito | nada |
| 3 | Fases, atividades e critério de saída | §5 dos oito planos | `Q3` = A | confirmado nos oito | nada |
| 4 | Matriz de auditoria, com e2e | §2 deste checklist | `Q4` = B | matriz reduzida com oito linhas e a célula agrupada por sistema; o detalhe segue na revisão §2 | nada |
| 5 | Meta de cobertura e níveis de teste | §6 dos oito e `medicao` §2 | `Q5`–`Q10` = A | pisos e metas no bloco de início e na §6 | aplicar no CI: `S1`, `B4`, `P0`, `U0` e o passo de ramo |
| 6 | Teto de arquivo e exceção do gerado | §3.1 dos oito | `Q11`, `Q18`, `Q19`, `Q20` = A | teto de 300, alvo de 150 e guarda por nome registrados nos oito planos | nada |
| 7 | Ambiente com uso, formato e onde | §7 dos oito | `Q12` = A | o server lista 18 chaves; as 11 que faltavam já têm linha | falta executar: nada; as 11 linhas foram escritas em 2026-12-14 |
| 8 | Citações do `GAP_INVENTORY` | §9 dos oito | `Q13` = A | seção, item e data de leitura | nada |
| 9 | Decisões no documento dono ou `lacunas.md` | bloco de decisões de aceite dos sete `lacunas.md` | `Q14` = A | cada sistema tem a §4 com as respostas | nada |
| 10 | `wyd-server` não é `wyd-admin` | §1 e §7 do server | `Q15` = A | dito no plano, no status e na matriz | nada |
| 11 | A UI é do launcher, não sistema novo | §1 do plano da UI | `Q16` = A | o plano da UI mora no launcher | nada |
| 12 | O aceite não rodou `make doc-build` nem iniciou plano | este checklist | `Q17` = A | nenhuma verificação, teste ou migration rodou | nada |

### 6.2 Quadro por sistema

| Sistema | Itens 2–12 com resposta | Falta decidir | Falta executar | Item 1 |
|---|---|---|---|---|
| `wyd-core` | `Q2`, `Q3`, `Q4`, `Q9`, `Q10`, `Q11`, `Q13`–`Q17` | nada | piso de ramo no CI | confirmada em 2026-12-15 |
| `wyd-net` | `Q2`, `Q3`, `Q4`, `Q9`, `Q10`, `Q11`, `Q13`–`Q17` | nada | piso de ramo no CI | confirmada em 2026-12-15 |
| `wyd-protocol` | `Q2`, `Q3`, `Q4`, `Q7`, `Q11`, `Q13`–`Q17` | nada | entrada de cobertura em `P0`; ramo não se aplica | confirmada em 2026-12-15 |
| `wyd-server` | `Q2`, `Q3`, `Q4`, `Q9`, `Q11`, `Q12`, `Q13`–`Q17` | nada | ramo no CI | confirmada em 2026-12-15 |
| `wyd-sim` | `Q2`, `Q3`, `Q4`, `Q5`, `Q9`, `Q10`, `Q11`, `Q13`–`Q17` | nada | piso de 90% em `S1`; ramo no CI | confirmada em 2026-12-15 |
| `wyd-bots` | `Q2`, `Q3`, `Q4`, `Q6`, `Q9`, `Q11`, `Q13`–`Q17` | nada | piso de 80% em `B4`; ramo no CI | confirmada em 2026-12-15 |
| `wyd-launcher` | `Q2`, `Q3`, `Q4`, `Q9`, `Q11`, `Q13`–`Q17` | nada | ramo no CI | confirmada em 2026-12-15 |
| `wyd-launcher-ui` | `Q2`, `Q3`, `Q4`, `Q8`, `Q11`, `Q13`–`Q17` | nada | entrada de 70% em `U0` | confirmada em 2026-12-15 |

Nenhum item ficou sem estado: o item 6 está amarrado às `Q18`–`Q20`, respondidas em A (§6 do arquivo de
decisões), e a redação já está nos oito planos: o alvo de 150 na §3.1 e a guarda por nome na fase de
guarda de cada plano.

**Como fechou.** Em 2026-12-15 as doze caixas da §1 foram marcadas para os oito sistemas; o estado da
§6 passou a `aceito` e a fase `0` está liberada. A validação que sustenta a marcação é a conferência
contratual da revisão de 2026-12-15 (`revisao-do-planejamento-2026-12-15.md` §3), sem execução de verificação.

### 7. Decisões do dono registradas em 2026-12-14

Estas oito perguntas foram apresentadas e respondidas pelo dono em 2026-12-14. Nenhum valor, porta ou
política foi escolhido no lugar do dono. A transcrição literal de cada resposta está na §7.1, e as
opções, a recomendada e o custo de cada uma estão na §7.2.

| Lacuna | Sistema | Decisão |
|---|---|---|
| `LPRT-03` | `wyd-protocol` | assumir pronto e seguir; prova de byte pendente |
| `LPRT-06` | `wyd-protocol` | **esperar a captura antes de implementar encoding**; terminador segue `H` |
| `LNET-01` | `wyd-net` | **esperar a medição antes da `N3`**; sem valor provisório — medição executada em 2026-12-17 (loopback no Compose; `medicoes-lnet-01-lbot-03.md` §4.6.2), lacuna fechada e `N3` aplicada em 2026-12-17 com o perfil medido no CPSock e recusa tipada (verificação na §4.6.3); `N4` fechada em 2026-12-17 (adaptador Tokio consumido pelo CPSock; revisão da `N4` em 2026-12-18 corrigiu o prazo total do handshake, adicionou testes, aplicou o prazo ocioso medido à escrita do `EscritorTokio` e de `ConexaoDeRede::escrever` e cobriu EOF prematuro em `ler_exato`; a revisão da escrita (2026-12-18) fechou a isenção da escrita crua com porta só em `escrever_com_timeout`, primitivo único `escrever_na_metade_com_prazo`, `ConexaoTokio::escritor` interno e `SessaoDeRede::escrever` por fase; 78 testes verdes no estado atual, cobertura remedida em 2026-12-19 em 91,12% linhas/91,54% regiões/91,77% funções e verificação na §4.6.4); `N5` fechada em 2026-12-17 (guarda de importação/300 linhas em `tests/qualidade/guardas.rs` + `tests/qualidade/guardas/regras.rs`, 68 testes na `N5` e 78 no estado atual); plano `N0`–`N5` concluído e sem próximo item executável desbloqueado |
| `LSIM-08` | `wyd-sim` | parâmetro provisório (recomendação A) |
| `LSIM-09` | `wyd-sim` | **esperar a fonte antes de implementar**; sem delta provisório — superada em 2026-12-17 pela entrega da expressão A e fechamento da `S3` |
| `LSIM-10` | `wyd-sim` | **B** — o conteúdo entrega o divisor efetivo e o `sim` o aplica (revista em 2026-12-31: cálculo oficial do divisor no `sim`; `wyd-sim/lacunas.md` `LSIM-10`) |
| termo e versão (`LLCH-06`) | `wyd-launcher` | reusa o termo e a versão do portal |
| rótulo do atalho (`LLCH-06`) | `wyd-launcher` | nome do produto |

O dono de cada linha é o `lacunas.md` do sistema; esta §7 é o índice.

#### 7.1 Procedência das respostas

As sete perguntas antigas foram refeitas nesta conversa em 2026-12-14, e a transcrição abaixo é a
das respostas dadas agora. Onde a resposta difere do registro anterior, vale a desta conversa, e o
arquivo dono foi atualizado.

| Item | Pergunta feita | Opções oferecidas | Resposta literal do dono | Procedência |
|---|---|---|---|---|
| `LPRT-03` | "`LPRT-03` (handshake): como tratar a falta da prova de byte do cliente 7662?" | A — "Assumir pronto e seguir (Recommended)"; B — "Esperar a captura antes da P0"; C — "Usar os bytes de referência como prova provisória" | "Assumir pronto e seguir (Recommended)" = **A** | pergunta refeita nesta conversa, 2026-12-14, cabeçalho "LPRT-03" |
| `LPRT-06` | "`LPRT-06` (encoding e terminador): como tratar a falta da prova de byte?" | A — "Assumir pronto e seguir, com `H` (Recommended)"; B — "Esperar a captura antes de implementar encoding"; C — "Assumir o encoding de referência como provisório" | "Esperar a captura antes de implementar encoding" = **B** | pergunta refeita nesta conversa, 2026-12-14, cabeçalho "LPRT-06" |
| `LNET-01` | "`LNET-01` (limite por canal): qual valor o `wyd-net` usa antes da medição?" | A — "Valor inicial provisório com plano de medição (Recommended)"; B — "Esperar a medição antes da N3"; C — "Usar o limite de referência como valor" | "Esperar a medição antes da N3" = **B** | pergunta refeita nesta conversa, 2026-12-14, cabeçalho "LNET-01" |
| `LSIM-08` | "`LSIM-08` (economia): que forma numérica o `sim` usa na `0.1.0`?" | A — "Parâmetro provisório, marcado a calibrar (Recommended)"; B — "Esperar a fonte antes de implementar"; C — "Usar a fórmula de referência" | "Parâmetro provisório, marcado a calibrar (Recommended)" = **A** | pergunta refeita nesta conversa, 2026-12-14, cabeçalho "LSIM-08" |
| `LSIM-09` | "`LSIM-09` (deslocamento): que forma numérica o `sim` usa na `0.1.0`?" | A — "Delta provisório, marcado a calibrar (Recommended)"; B — "Esperar a fonte antes de implementar"; C — "Usar o delta de referência" | "Esperar a fonte antes de implementar" = **B** | pergunta refeita nesta conversa, 2026-12-14, cabeçalho "LSIM-09" |
| termo e versão (`LLCH-06`) | "Termo do launcher (`LLCH-06`): de onde vem o texto?" | A — "Reusa o termo e a versão do portal (Recommended)"; B — "Texto próprio do launcher"; C — "Sem termo na 0.1.0" | "Reusa o termo e a versão do portal (Recommended)" = **A** | pergunta refeita nesta conversa, 2026-12-14, cabeçalho "Termo" |
| rótulo do atalho (`LLCH-06`) | "Rótulo do atalho (`LLCH-06`): que nome o atalho usa?" | A — "Nome do produto (Recommended)"; B — "Nome curto \"WYD\""; C — "Nome editável pelo usuário" | "Nome do produto (Recommended)" = **A** | pergunta refeita nesta conversa, 2026-12-14, cabeçalho "Atalho" |
| `LSIM-10` | "O que \"completo, 100% implementado\" exige para a taxa efetiva de drop (`LSIM-10`) na `0.1.0`?" | A — todo o cálculo no `sim`, com parâmetros provisórios; B — o conteúdo entrega o divisor efetivo; C — cálculo no `sim` só depois da captura | "O conteúdo entrega o divisor efetivo (Recommended)" = **B** | pergunta feita nesta conversa, 2026-12-14, cabeçalho "LSIM-10 sentido" |

#### 7.2 Opções, recomendada e custo das sete perguntas

Cada bloco repete a pergunta refeita em 2026-12-14, com o custo de cada opção. A opção marcada como
recomendada é a que a pergunta ofereceu; a linha "Escolhida" é a resposta literal da §7.1.

**7.2.1 `LPRT-03` — handshake sem prova de byte**

| Opção | O que muda | Custo e consequência |
|---|---|---|
| A — assumir pronto e seguir | a fase `P0` anda e a prova fica pendente | o handshake segue `H`; retrabalho quando a captura chegar |
| B — esperar a captura antes da `P0` | nenhuma fase começa sem o golden | bloqueia protocolo e e2e do server até a janela |
| C — bytes de referência como prova provisória | uma fixture entra no lugar do golden | não prova o cliente real; valida a referência, que não é fonte de verdade |

**Recomendada: A. Escolhida: A.**

**7.2.2 `LPRT-06` — encoding e terminador sem prova de byte**

| Opção | O que muda | Custo e consequência |
|---|---|---|
| A — assumir pronto, com `H` | encoding e terminador seguem como hipótese | texto e terminador podem mudar com a captura, com retrabalho de payload |
| B — esperar a captura antes de implementar encoding | o encoding só entra com o golden | segura a fase de payloads até a janela |
| C — encoding de referência como provisório | o comportamento antigo vira hipótese | a referência não é fonte de verdade; a divergência aparece só no cliente real |

**Recomendada: A. Escolhida: B.**

**7.2.3 `LNET-01` — limite por canal antes da medição**

| Opção | O que muda | Custo e consequência |
|---|---|---|
| A — valor inicial provisório com plano de medição | a `N3` anda com um número declarado | a fase usa número não medido até a janela de carga |
| B — esperar a medição antes da `N3` | a fase só começa com o número medido | bloqueia o teste de recusa e a fase até a janela |
| C — limite de referência como valor | o número antigo entra como inicial | número sem fonte nova; o teste prova valor que ninguém mediu |

**Recomendada: A. Escolhida: B.**

**7.2.4 `LSIM-08` — forma numérica da economia**

| Opção | O que muda | Custo e consequência |
|---|---|---|
| A — parâmetro provisório, marcado a calibrar | a `S1` anda com vetor e versão da fórmula | coeficiente sem fonte publicada; cada ajuste muda vetores |
| B — esperar a fonte antes de implementar | a fórmula só entra com fonte provada | a `S1` espera e a economia fica fora da `0.1.0` |
| C — fórmula de referência | a fórmula antiga vira ponto de partida | sem fonte nova; a divergência pode ficar escondida |

**Recomendada: A. Escolhida: A.**

**7.2.5 `LSIM-09` — forma numérica do deslocamento**

| Opção | O que muda | Custo e consequência |
|---|---|---|
| A — delta provisório, marcado a calibrar | o delta entra com vetor e versão | número sem fonte publicada; a calibração vem depois |
| B — esperar a fonte antes de implementar | o deslocamento só entra com fonte provada | a `S1` espera e o movimento fica fora |
| C — delta de referência | o número antigo vira hipótese | sem fonte nova; o teste prova número que pode mudar |

**Recomendada: A. Escolhida: B.**

**Atualização (2026-12-17):** o dono adotou a expressão A do
[`questionario-formulas-em-aberto.md`](../wyd-sim/docs/questionario-formulas-em-aberto.md) §3 como
fonte/decisão final (`delta = div_round(velocidade × ticks × terreno_bps, 10 000)`, terreno neutro
`10 000`), e a `S3` do `wyd-sim` fechou no mesmo dia com `economy` e `movement`.

**7.2.6 termo do launcher (`LLCH-06`)**

| Opção | O que muda | Custo e consequência |
|---|---|---|
| A — reusar o termo e a versão do portal | o launcher lê `TERMS_VERSION` e grava a versão aceita | depende de o texto ser localizável no portal |
| B — texto próprio do launcher | nasce termo novo, com versão própria | mais uma fonte para manter, separada do portal |
| C — sem termo na `0.1.0` | o aceite sai da primeira versão | `RF-LCH-001` não é atendido e a função do original fica de fora |

**Recomendada: A. Escolhida: A.**

**7.2.7 rótulo do atalho (`LLCH-06`)**

| Opção | O que muda | Custo e consequência |
|---|---|---|
| A — nome do produto | o atalho usa o nome do produto, sem campo novo | nomes longos podem ser cortados na área de trabalho |
| B — nome curto "WYD" | o atalho usa a sigla | perde o nome completo e diverge do nome da janela |
| C — nome editável pelo usuário | o jogador escolhe o rótulo | exige campo, validação e mais um estado para testar |

**Recomendada: A. Escolhida: A.**

### 8. Trilha de auditoria dos oito planos

Cada plano tem o bloco `Início do planejamento (2026-12-14)` antes da §1, com a fase `0` em que o
sistema começa, o estado, o dono e o que fica para depois. A herança dos três pilotos entra como
exigência na §3/§4 (camadas), na §4.1 (mapa de migração) e na §9 (citação de GAP e auditoria).

| Projeto | Fase `0` | Camadas | Migração | GAP e auditoria |
|---|---|---|---|---|
| `wyd-core` | `C0` | §3 e §4 | §4.1 | §9 |
| `wyd-net` | `N0` | §3 e §4 | §4.1 | §9 |
| `wyd-protocol` | `P0` | §3 e §4 | §4.1 | §9 |
| `wyd-server` | `R0` | §3 e §4 | §4.1 | §9 |
| `wyd-sim` | `S0` | §3 e §4 | §4.1 | §9 |
| `wyd-bots` | `B0` | §3 e §4 | §4.1 | §9 |
| `wyd-launcher` | `L0` | §3 e §4 | §4.1 | §9 |
| `wyd-launcher-ui` | `U0` | §3 e §4 | §4.1 | §9 |

Os `G-01`–`G-17` têm dono e destino na §4.1 de
[`catalogo-funcional.md`](wyd-core/docs/specs/catalogo-funcional.md). `G-03` foi perguntado e
respondido em 2026-12-14, na opção B; a decisão está na mesma §4.1.

### 9. Itens fechados em 2026-12-14

Os quatro itens da auditoria foram perguntados e respondidos pelo dono em 2026-12-14. Dois deles
tinham **entrada pendente do dono**; a §9.1 registra a execução decidida na segunda rodada, com
artefato e responsável.

A quinta linha não é um dos quatro itens: ela registra as cinco decisões sobre módulos de uma linha,
também de 2026-12-14, e não tem entrada pendente. O detalhe da quinta linha está na §8.1 de cada
página dona (`wyd-core`, `wyd-net`, `wyd-server`, `wyd-sim` e `wyd-bots`); os quatro itens da auditoria
têm o arquivo dono na coluna própria da tabela.

| Item | Arquivo dono | Decisão | Consequência |
|---|---|---|---|
| `G-03` destino | `wyd-core/docs/specs/catalogo-funcional.md` §4.1 | **B** — vai para `0.4.0` com o combate — **superada em 2026-12-27**: `G-03` volta ao loop da `0.1.0` com o combate | a `C5` não cresce; `LCORE-08` mantém a fase na `0.4.0`; em 2026-12-27 o dono aprovou o loop jogável completo na `0.1.0` (`GAP_INVENTORY.md` §Revisão de 2026-12-27) |
| captura do cliente | `wyd-protocol/lacunas.md` §7 | **A** — operar `ECAP` e peer com o 7662, mais segunda leitura | execução decidida na §9.1: o dono opera `ECAP` e o peer A1 e registra data, operador e janela (`wyd-client` + `wyd-protocol`) |
| medição do limite do net | `wyd-net/lacunas.md` §6 | **A** — `wyd-bots` em loopback contra o server no Compose | execução decidida na §9.1: janela do dono com server no Compose e bots em loopback (`wyd-bots` + `wyd-ops`); `LNET-01` fecha com a medição |
| marcação das doze caixas | este checklist, §1 | **A** — ler e marcar sistema por sistema | o dono lê um plano e marca as 12 caixas; a fase `0` de cada sistema libera sozinha |
| módulos de uma linha | §8.1 de cada plano dono | **A** no core, **B** no net, **A** no server, **A** no sim, **A** no bots | os cinco planos registram a decisão na §8.1; nenhum item desse tipo segue pendente, e as 25 decisões da §3.1 continuam 25 |

Nenhum valor, porta, data de captura ou número de limite foi inventado. O que falta em captura e
medição é a execução do dono, não uma escolha.

### 9.1 Entradas do dono decididas em 2026-12-14 (segunda rodada)

As quatro entradas pendentes da §9 foram decididas pelo dono em 2026-12-14, todas na opção A:

| Entrada | Decisão | Artefato e responsável | Efeito no plano |
|---|---|---|---|
| captura do cliente 7662 (`LPRT-06`, prova de `LPRT-03`) | **A** — o dono opera `ECAP` e o peer A1 com o cliente 7662 e registra a captura com data, operador e janela | `wyd-protocol/lacunas.md` §7; operador e janela do dono | `P3`/`P4` ganham bytes reais; `LPRT-06` fecha com a captura |
| medição do limite do net (`LNET-01`) | **A** — janela com o server no Compose e os bots em loopback, com a medição registrada | `wyd-net/lacunas.md` §6; `wyd-bots` + `wyd-ops` | `N3` ganha valor medido; `LNET-01` fecha |
| fonte da expressão de `LSIM-09` | **A** — o dono entrega a fonte antes da `S3` | `wyd-sim/lacunas.md` §6; dono do sim | `S3` entra com `economy` e `movement` |
| marcação das 96 caixas (12 × 8) da §1 | **A** — o dono lê e marca sistema por sistema | este checklist, §1 | a fase `0` de cada sistema abre quando a linha dele estiver marcada |

Nenhuma das quatro muda a contagem da §3.1. A marcação da §1 foi concluída em 2026-12-15 (todas as
linhas da §6 em `aceito`), e as quatro decisões seguem registradas nos donos citados. Em 2026-12-17 o
dono entregou a fonte de `LSIM-09` como a expressão A do questionário; a lacuna fechou e a `S3` do
`wyd-sim` foi executada no mesmo dia (`wyd-sim/lacunas.md` §2/§6). Em 2026-12-17 a janela de medição
de `LNET-01` (opção A da §9.1) foi executada com o server no Compose e o cliente/bot em loopback; os
números e o método estão em `wyd-ops/docs/planos/medicoes-lnet-01-lbot-03.md` §4.6.2, `LNET-01`
fechou; a `N3` do `wyd-net` foi aplicada em 2026-12-17 com o perfil medido no listener CPSock e recusa
tipada por motivo, e a `N4` (adaptador Tokio consumido pelo CPSock) fechou em 2026-12-17 com 63 testes
na `N4` (78 no estado atual após as revisões de 2026-12-18, com timeout de escrita pelo prazo ocioso, EOF prematuro em `ler_exato`, primitivo único de escrita, `ConexaoTokio::escritor` interno e revisão da escrita por fase), cobertura remedida em 2026-12-19 em 91,12% linhas/91,54% regiões/91,77% funções
e verificação em loopback na §4.6.4; a `N5` (guarda de importação/300 linhas e
documentação) fechou em 2026-12-17 com 68 testes na `N5` e 78 no estado atual, e o plano `N0`–`N5` está
concluído sem próximo item executável desbloqueado na fila.
