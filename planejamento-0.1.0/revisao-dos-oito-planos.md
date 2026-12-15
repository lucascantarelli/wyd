# Revisão substancial dos oito planos de camadas

> Pergunta: "os planos de `wyd-core`, `wyd-net`, `wyd-protocol`, `wyd-server`, `wyd-sim`, `wyd-bots`, `wyd-launcher` e `wyd-launcher-ui` têm o mesmo conteúdo mínimo dos planos de referência de `wyd-db`, `wyd-admin` e `wyd-portal`, e o que ainda falta antes de implementar?"
> Público: donos dos oito sistemas, arquitetura, desenvolvimento e QA
> Dono: arquitetura (revisão) — cada pendência tem o dono citado
> Base: os oito planos citados na §2; [checklist de aceite](checklist-aceite-donos.md); [GAP_INVENTORY](GAP_INVENTORY.md); planos de referência [db](wyd-db/docs/planos/proposta-reorganizacao-em-camadas.md), [admin](wyd-admin/docs/planos/reorganizacao-em-camadas.md) e [portal](wyd-portal/docs/planos/reorganizacao-em-camadas.md)
> Revisado em: 2026-12-14

**Estado:** aceito com ressalva (2026-12-14). Auditoria de leitura; nenhum código foi escrito e a verificação não foi
executado. O aceite do dono está no [checklist](checklist-aceite-donos.md) §6, com as 25 decisões
respondidas na §3.1.

## 1. Método

A auditoria abriu os oito arquivos, conferiu os títulos das seções e leu o conteúdo citado em cada
célula. Também mediu de novo os números que os planos afirmam como reais e leu as frases de e2e e de
teto de arquivo. A referência de estrutura são os planos de `wyd-db` (§3–§10), `wyd-admin` (§3–§8) e
`wyd-portal` (§3–§8): camada com responsabilidade e limite, árvore-alvo, mapa de migração, testes com
alvo e meta, regra de arquivo, fases com critério de saída e §9 de risco.

Os contratos que um plano declara para os vizinhos — bytes, portas, ambiente, dependências, artefatos
e vocabulário — estão na [matriz de contratos entre os oito](matriz-de-contratos-entre-os-oito-planos.md),
com dono, consumidores e a correção de cada divergência.

Cada célula da §2 cita o título da seção como ele aparece no plano. “Nesta rodada” marca o que a
auditoria completou; o restante já estava correto e não foi reescrito.

## 2. Evidência da matriz reduzida

A prova da auditoria é a matriz reduzida do [checklist](checklist-aceite-donos.md) §2, uma linha por
sistema. A tabela abaixo é a âncora dessa linha, coluna por elemento; ela não é um segundo veredito e
não substitui o checklist.

Legenda: **1** camadas e responsabilidades; **2** testes e metas; **3** documentação junto do código;
**4** ambiente com uso, formato e onde; **5** arquivo pequeno e exceção; **6** pastas e nomenclatura;
**7** domínio do jogo; **8** passos com atividades e critério de saída.

| Projeto | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 |
|---|---|---|---|---|---|---|---|---|
| [`wyd-core`](wyd-core/docs/planos/reorganizacao-em-camadas.md) | §4 Árvore-alvo (`P`), tabela “Camada / Responsabilidade / Limite” | §6 Testes e cobertura: 85% linha e 80% ramo, 100% do tick; linha `e2e (não se aplica)` com a prova no `wyd-server` | §5.1 Documentação que acompanha o código | §7 Variáveis de ambiente e contratos: “nenhuma”, com mundo e semente por argumento | §3.1 Teto de arquivo e exceção declarada: sem exceção, maior `skills/mod.rs` com 235, abaixo do teto | §3 Regras de organização (“nomes em português”) + §4 Árvore-alvo | §9 Alinhamento com o jogo: classes, skills, quests, itens, mundo e combate | §5 Passos, coluna “Critério de saída”, `C0`–`C6` |
| [`wyd-net`](wyd-net/docs/planos/reorganizacao-em-camadas.md) | §4 Árvore-alvo (`P`), tabela de camadas | §6 Testes e cobertura: 85/80, 100% das funções públicas de política; linha `e2e (não se aplica)` com a prova no `wyd-server` | §5.1 Documentação que acompanha o código | §7 Variáveis de ambiente e contratos: “nenhuma”; configuração por struct | §3.1 Teto de arquivo e exceção declarada: sem exceção, maior `session/mod.rs` com 236, abaixo do teto | §3 Regras de organização (“nomes em português”) + §4 Árvore-alvo | §9 Alinhamento com o jogo: canais e payloads; mapas, NPCs e mobs só como identificador | §5 Passos, coluna “Critério de saída”, `N0`–`N5` |
| [`wyd-protocol`](wyd-protocol/docs/planos/reorganizacao-em-camadas.md) | §4 Árvore-alvo (`P`), tabela de camadas | §6 Testes e cobertura: 85% linha sem o gerado, 100% dos opcodes; linha `e2e` com o `login_do_binario` e o que ele cobre | §5.1 Documentação que acompanha o código | §7 Variáveis de ambiente e contratos: “nenhuma”; limites e versão compilados | §3.1 Teto de arquivo e exceção declarada: gerado de 1.488 linhas é exceção; `payload/mod` (424) e `frame` (307) eram dívida `P2`–`P3`, resolvida na `P2` (2026-12-15) | §3 Regras de organização (“nomes em português”) + §4 Árvore-alvo | §9 Alinhamento com o jogo: tabela assunto → payload → regra que fica fora | §5 Passos, coluna “Critério de saída”, `P0`–`P5` |
| [`wyd-server`](wyd-server/docs/planos/reorganizacao-em-camadas.md) | §4 Árvore-alvo (`P`), tabela de camadas | §6 Testes e cobertura: 85/80, 100% das rotas e dos dois canais; linha `e2e de processo` com o que cobre | §5.1 Documentação que acompanha o código | §7 Variáveis de ambiente e contratos: 18 variáveis com `Uso`, `Formato` e `Onde`; as 11 que faltavam ganharam linha no `.env.example` em 2026-12-14 | §3.1 Teto de arquivo e exceção declarada: quatro acima do teto, dívida `R2`–`R4`, sem exceção | §3 Regras de organização (“nomes em português”) + §4 Árvore-alvo | §9 Alinhamento com o jogo: canal, login e entrega; mundo no core | §5 Passos, coluna “Critério de saída”, `R0`–`R7` |
| [`wyd-sim`](wyd-sim/docs/planos/reorganizacao-em-camadas.md) | §4 Árvore-alvo (`P`), tabela de camadas | §6 Testes e cobertura: 90/85, 100% das funções públicas; linha `e2e (não se aplica)` com a prova no `wyd-server` e `wyd-bots` | §5.1 Documentação que acompanha o código | §7 Variáveis de ambiente e contratos: “nenhuma”; parâmetros por argumento tipado | §3.1 Teto de arquivo e exceção declarada: sem exceção, maior `scenario/mod.rs` com 181, abaixo do teto | §3 Regras de organização (“nomes em português”) + §4 Árvore-alvo | §9 Alinhamento com o jogo: manual como contrato; não modela raça, mapa, NPC nem mob | §5 Passos, coluna “Critério de saída”, `S0`–`S5` |
| [`wyd-bots`](wyd-bots/docs/planos/reorganizacao-em-camadas.md) | §4 Árvore-alvo (`P`), tabela de camadas | §6 Testes e cobertura: 80/75, `e2e` contra servidor real em loopback, carga e convivência | §5.1 Documentação que acompanha o código | §7 Variáveis de ambiente e contratos: não lê `.env`; configuração por CLI e struct | §3.1 Teto de arquivo e exceção declarada: sem exceção, maior `reporting/mod.rs` com 173, abaixo do teto | §3 Regras de organização (“nomes em português”) + §4 Árvore-alvo | §9 Alinhamento com o jogo: cenários de login, combate, skill, item, trade, quest e canal | §5 Passos, coluna “Critério de saída”, `B0`–`B6` |
| [`wyd-launcher`](wyd-launcher/docs/planos/reorganizacao-em-camadas.md) | §4 Árvore-alvo (`P`), tabela de camadas | §6 Testes e cobertura: 85/85, recusa e rollback; linha `e2e (não se aplica)` com a prova local e o smoke Windows | §5.1 Documentação que acompanha o código | §7 Variáveis de ambiente e contratos: “nenhuma”; URL, canal e política por configuração | §3.1 Teto de arquivo e exceção declarada: quatro acima do teto (`config_jogo` 913, `serverlist` 391, `manifest` 350, `signature` 303), dívida `L2`–`L4` | §3 Regras de organização (“nomes em português”) + §4 Árvore-alvo | §9 Alinhamento com o jogo: canais, manifesto e `Config.bin`; sem regra de jogo | §5 Passos, coluna “Critério de saída”, `L0`–`L6` |
| [`wyd-launcher-ui`](wyd-launcher/docs/planos/reorganizacao-da-ui-em-camadas.md) | §4 Árvore-alvo (`P`), tabela de camadas | §6 Testes e cobertura: 70% linha, 100% das transições e comandos; linha `e2e (não se aplica)` com o smoke Windows | §5.1 Documentação que acompanha o código | §7 Variáveis de ambiente e contratos: “nenhuma”; caminho e canal vêm do núcleo | §3.1 Teto de arquivo e exceção declarada: `main.rs` com 1.137, acima do teto, dívida `U3`, sem exceção | §3 Regras de organização (“nomes em português”) + §4 Árvore-alvo | §9 Alinhamento com o jogo: canais e `Config.bin`; sem regra de classe, quest ou mob | §5 Passos, coluna “Critério de saída”, `U0`–`U6` |

Cada célula aponta para uma seção que existe e contém a frase que a sustenta, e é o que preenche a
linha daquele sistema no checklist. Onde o e2e não vale para o crate, a `§6 Testes e cobertura`
declara isso e nomeia a prova substituta.

### 2.1 Números conferidos (`V`, 2026-12-14)

Medição na raiz com `find crates/<crate>/src -name '*.rs' -exec wc -l {} +`, `wc -l` nos arquivos
citados e `grep` das chaves de ambiente em `crates/wyd-server/src` e
`wyd-ops/scripts/server-entrypoint.sh`.

| Projeto | Arquivos em `src/` | Maior módulo medido | Situação frente ao teto de 300 | Onde o plano cita |
|---|---|---|---|---|
| `wyd-core` | 13 | `skills/mod.rs`, 235 | abaixo, sem exceção | §2 e §3.1 |
| `wyd-net` | 12 | `session/mod.rs`, 236 | abaixo, sem exceção | §2 e §3.1 |
| `wyd-protocol` | 33 | `wire/generated/opcode_table.rs`, 1.488; maior manual `payload/combat.rs`, 281; `payload/mod.rs`, 169 | gerado é exceção; nenhum manual acima de 300 após a `P2` (2026-12-15) | §2 e §3.1 |
| `wyd-server` | 34 | `capture/wydcap.rs`, 616; `login/mod.rs`, 402; `control/mod.rs`, 368; `capture/ecap/mod.rs`, 354 | quatro acima, dívida `R2`–`R4`, sem exceção | §2 e §3.1 |
| `wyd-sim` | 13 | `scenario/mod.rs`, 181 | abaixo, sem exceção | §2 e §3.1 |
| `wyd-bots` | 9 | `reporting/mod.rs`, 173 | abaixo, sem exceção | §2 e §3.1 |
| `wyd-launcher` | 12 | `config_jogo.rs`, 913; `serverlist.rs`, 391; `manifest.rs`, 350; `signature.rs`, 303 | quatro acima, dívida `L2`–`L4`, sem exceção | §2 e §3.1 |
| `wyd-launcher-ui` | 1 | `src/main.rs`, 1.137 | acima, dívida `U3`, sem exceção | §2 e §3.1 |

`wyd-server`: o código lê **18** chaves, e a §7 tem **18** linhas. Dessas, **11** não tinham linha no
`.env.example` (`WYD_SERVER_CHANNEL`, os quatro `*_BIND`, as duas de entrega, `WYD_DB_URL_GAME` e as
três `WYD_CAPTURE_*`); as 11 foram escritas em 2026-12-14, e o arquivo passa a ter as 18 linhas do
server.

## 3. O que a auditoria completou

| Rodada | Onde | Elemento | O que faltava | O que foi feito |
|---|---|---|---|---|
| esta | `wyd-core`, `wyd-net`, `wyd-sim`, `wyd-bots` | 5, arquivo | a frase dava o maior módulo sem dizer que estava abaixo do teto | texto agora diz “abaixo do teto” |
| esta | `wyd-protocol` | 5, arquivo | `payload/mod` e `frame` eram citados como dívida, sem dizer que estavam acima do teto | texto agora diz “estão acima do teto e não são exceção” |
| esta | `wyd-server` | 5, arquivo | os quatro arquivos eram citados sem dizer que estavam acima do teto | texto agora diz “quatro arquivos estão acima do teto hoje” |
| esta | `wyd-launcher-ui` | 5, arquivo | `main.rs` era dívida sem dizer que estava acima do teto | texto agora diz “está acima do teto” |
| esta | esta página | 3, âncoras | células citavam só o número da seção | células citam o título da seção como ele aparece no plano |
| esta | esta página | 5, números | a §2.1 não dizia a situação de cada maior arquivo frente ao teto | coluna “Situação frente ao teto” |
| anterior | os oito | 2, testes | e2e sem declaração ou justificativa em seis planos | linha `e2e` na §6; `wyd-bots` e `wyd-server` já tinham |
| anterior | os oito | 5, arquivo | exceção ao teto sem seção própria | `§3.1 Teto de arquivo e exceção declarada` |
| anterior | `wyd-server` | 4, ambiente | tabela agrupada e frase falsa sobre o `.env.example` | tabela por variável e lacuna das 11 chaves |
| anterior | os oito | 3, documentação | política sem lista de documentos | `§5.1 Documentação que acompanha o código` |
| anterior | os oito | migração | árvore sem mapa de origem → destino | `§4.1 Mapa de migração` |

As correções anteriores continuam valendo. Nada do que já estava correto foi reescrito: camadas,
fases, metas, riscos e §9 de domínio permaneceram como estavam.

## 4. Veredito por projeto

O veredito fala da **documentação**, não do código. “Pronto para a fase 0” significa que a primeira
fase tem atividade e critério de saída claros; não significa que as fases seguintes possam rodar sem
as decisões abaixo.

| Projeto | Veredito | Pendências nomeadas (dono) |
|---|---|---|
| `wyd-core` | pronto para a fase `C0` após o aceite | prioridade de `G01`–`G17`, política de morte/PK em `0.4.0` (decisão de 2026-12-14) e status do adaptador em memória (dono do `wyd-core`) |
| `wyd-net` | pronto para a fase `N0` após o aceite | `LNET-01` sem medição, com espera pela janela de carga decidida em 2026-12-14 (sem valor provisório); `reconnect`/`routing` removidos em 2026-12-14 (decisão B, sem pendência); limite por processo e política de reconexão (dono do `wyd-net` + QA) |
| `wyd-protocol` | pronto para a fase `P0` após o aceite | `LPRT-03`/`LPRT-06` sem captura do handshake, com escopo resolvido em 2026-12-14 (assumir pronto e seguir); aprovador da versão pública do protocolo (dono do `wyd-protocol` + `wyd-server`) |
| `wyd-server` | pronto para a fase `R0` após o aceite | perfil de features por ambiente; peer A1 como produção ou harness; captura que promove o handshake; 11 chaves do `.env.example` fechadas em 2026-12-14 (dono do `wyd-server` + `wyd-ops`) |
| `wyd-sim` | pronto para a fase `S0` após o aceite | `LSIM-08`–`LSIM-10`, decididas em 2026-12-14 (`LSIM-08` com parâmetro provisório; `LSIM-09` espera a fonte, sem delta; `LSIM-10` na opção B, com o conteúdo entregando o divisor efetivo); unidade monetária; política de arredondamento; aprovador da versão do conjunto (dono do `wyd-sim`) |
| `wyd-bots` | pronto para a fase `B0` após o aceite | perfil de carga aceitável; se o CI roda cenário real; primeiro sistema de `B5`; `wyd-server` no Compose para o e2e (dono do `wyd-bots` + `wyd-ops`) |
| `wyd-launcher` | pronto para a fase `L0` após o aceite | política de atualização obrigatória; origem da chave pública; assinador no CI ou só no release; texto e versão do termo (reuso do portal) e rótulo do atalho (nome do produto), decididos em 2026-12-14 (dono do `wyd-launcher` + segurança) |
| `wyd-launcher-ui` | pronto para a fase `U0` após o aceite | telas da primeira versão; atualização obrigatória alinhada ao launcher; como registrar o smoke Windows (dono do `wyd-launcher`) |

Os cinco módulos de uma linha também foram decididos pelo dono em 2026-12-14: `wyd-core` = A (porta
com adaptador em memória), `wyd-net` = B (remoção de `reconnect`/`routing`), `wyd-server` = A (remoção
de `config`/`auth`), `wyd-sim` = A (remoção de `economy`/`movement` e `fixtures` em `tests/comum/`) e
`wyd-bots` = A (`environment` vira porta). Cada página dona registra a resposta na §8.1, e nenhum
desses cinco itens segue como pendência desta revisão.

Os oito planos estão **aceitos com ressalva desde 2026-12-14**. O dono respondeu as 25 decisões no
[checklist](checklist-aceite-donos.md) §3.1 e as 20 perguntas de aceite, e o aceite está na §6 do mesmo
arquivo. A ressalva está na §6.1: os doze itens já têm a resposta, mas o dono ainda precisa marcar as
caixas, sistema por sistema. A fase `0` de um sistema espera essa marcação. A fase 0 pode ser
autorizada mesmo com pendência aberta quando a própria fase é o que a fecha; a fase que depende da
decisão fica bloqueada até a resposta do dono.

O fecho desta rodada é o da §5 do checklist: F1–F6 conferidas por leitura, registro de aceite na §6
e uma única rodada de correção depois do fecho. Um sistema com decisão sem resposta fica em
`proposta` e não impede o fecho. Esta revisão não abre uma terceira leitura geral dos oito planos
sem motivo nomeado.

## 5. O que esta revisão não cobriu

- **Testes reais:** nenhum teste executável ou E2E foi executado. “Pronto” aqui não é prova de
  comportamento.
- **Cobertura medida:** nenhuma média de linha ou ramo foi medida; as metas são as dos planos e não
  foram verificadas contra o código. O método de medição, o recorte por crate e as diferenças entre a
  meta do plano e o piso do CI estão em
  [medicao-de-cobertura-dos-oito.md](medicao-de-cobertura-dos-oito.md).
- **Verificação:** `verificação`, `verificação` e `check layout` não rodaram.
- **Captura de fio, smoke Windows e Compose:** `LPRT-03`/`LPRT-06`, o smoke da janela e a subida dos
  dois canais continuam sem prova nesta revisão.
- **Contagem de testes por crate:** a revisão conferiu arquivos de `src`, não a contagem de testes do
  `checklist-aceite-donos.md`, que continua no dono do número.

A prova de execução pertence às fases dos planos e ao CI. Esta página prova apenas que a
documentação está completa para começar.
