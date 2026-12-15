# Matriz de contratos entre os oito planos

> Pergunta: "quais contratos os planos de `wyd-core`, `wyd-net`, `wyd-protocol`, `wyd-server`, `wyd-sim`, `wyd-bots`, `wyd-launcher` e `wyd-launcher-ui` declaram entre si, quem é dono de cada um e onde havia divergência?"
> Público: donos dos oito sistemas, arquitetura e QA
> Dono: arquitetura (consolidação) — cada contrato tem o sistema dono citado
> Base: os oito planos de reorganização em camadas; [checklist de aceite](checklist-aceite-donos.md) §3; [revisão dos oito planos](revisao-dos-oito-planos.md)
> Revisado em: 2026-12-14

**Estado:** proposta (2026-12-14). Auditoria de leitura; nada foi executado. Cada célula aponta a
seção do plano que sustenta a declaração. Onde dois planos divergiam, a §3 registra a correção.

## 1. Método

A auditoria leu os oito planos e extraiu o que cada um declara como contrato: §1 (fronteira), §3 e
§4 (camada, caminho e artefato), §7 (variáveis e dono) e §9 (vocabulário do jogo). Comparou os
contratos entre si e alinhou ao plano dono. Nenhum contrato novo foi criado: só foi dito, com
clareza, o que já estava implícito ou estava contraditório.

## 2. Contratos

Legenda: **dono** é quem define o contrato; **consumidores** são os planos que dependem dele.

| # | Contrato | Dono | Consumidores | O que cada plano declara | Estado |
|---|---|---|---|---|---|
| 1 | Bytes de fio: `HEADER`, `Size`, ofuscação, checksum, keyword e opcode | `wyd-protocol` (§1, §3, §4) | `wyd-net` (§1, §4), `wyd-server` (§1, §4), `wyd-bots` (§4, fase `B4`) | protocolo: define os bytes e não abre socket; net: transporta e enquadra, sem interpretar payload; server: usa o CPSock e não monta `HEADER`; bots: usa os tipos públicos no adaptador CPSock | alinhado |
| 2 | Limite de quadro | `wyd-protocol` define o `Size`; `wyd-net` aplica o teto de transporte | `wyd-server` | protocolo: valida `Size` antes de alocar (§3); net: recusa quadro grande, curto ou lento e deixa o checksum para o protocolo (§3, §6); server: não duplica a validação | alinhado após a §3 |
| 3 | Sessão e identidade | `wyd-server` (§1, §9) | `wyd-net` (§3, §6) | server: decide login, canal e identidade; net: garante uma sessão por identidade, sem escolher canal; core: não conhece sessão | alinhado |
| 4 | Portas e transporte | `wyd-server` (§7) | `wyd-bots` (§7); `wyd-launcher` e a UI não usam CPSock | server: portas de jogo 7101/7102 e binds de health, métricas, jogo e CPSock por variável; net: nenhuma porta, recebe configuração por struct; bots: endereço por CLI/config; launcher e UI: sem porta | alinhado |
| 5 | Eventos de domínio | `wyd-core` (§4, `porta/eventos.rs`) | nenhum plano declara consumidor | core: o marcador vira contrato ou sai na `C0`; server: não declara barramento; bots: observa resposta, não evento | alinhado — o core entra no server por `bootstrap/composicao` na fase `R4` (decidido em 2026-12-14, opção A); a `C0` ainda decide se o marcador de evento vira contrato |
| 6 | Dependência entre camadas | cada crate dono da própria dependência | — | protocolo: sem dependência; net: `tokio`, e a ponte de quadro não importa o crate do protocolo; core: `wyd-sim`; server: `wyd-net`, `wyd-protocol`, `wyd-db`; sim: nenhuma; bots: `wyd-sim`, e `wyd-protocol` entra na `B4`; launcher: nenhuma dos oito; UI: `wyd-launcher` | alinhado — `wyd-server → wyd-core` decidido em 2026-12-14 (opção A); nenhum outro plano ganha dependência |
| 7 | Variáveis de ambiente | `wyd-server` (§7, 18 chaves) | `wyd-bots`, `wyd-launcher` e a UI não leem ambiente | regra única: a chave pertence ao processo que a lê, e a linha no `.env.example` é do `wyd-ops`; server: tabela com `Uso`, `Formato` e `Onde`; os outros: “nenhuma” | alinhado — as 11 chaves foram documentadas em 2026-12-14, com uso, formato e onde (opção A); o `.env.example` tem as 18 linhas |
| 8 | Caminhos de build e artefatos | cada crate dono do próprio caminho | — | `crates/wyd-<sistema>`; server: binários `wyd-server`, `wyd-capture-endpoint` e `wyd-peer-a1` em `src/bin/`; protocolo: `gerado/` só por ferramenta; launcher: `bin/wyd-manifest-sign`; UI: `crates/wyd-launcher-ui`, `tauri.conf.json`, `capabilities/` | alinhado |
| 9 | Vocabulário do domínio | `wyd-core` (§9) e o manual citado | os oito | 4 classes, 12 linhagens, 24 skills, 6 camadas de progressão, 52 regiões, “não há raça jogável”; canal vem de `canais-e-cidadania.md`; net, protocolo, server, sim, bots, launcher e UI repetem o mesmo limite sem inventar campo | alinhado |
| 10 | Formatos de cliente: `serverlist.bin`, `sn.bin` e `Config.bin` | `wyd-launcher` (§1, §4, §9) | `wyd-launcher-ui` (§9) | launcher: grava e lê os binários, com fixture e vetor; UI: lista canal e chama o núcleo, sem inventar campo; server: não declara publicar a lista | alinhado — o portal/admin publica a lista, com cache local no launcher (decidido em 2026-12-14, opção B) |
| 11 | Vetores dourados de dano e economia | `wyd-sim` (`tests/fixtures/sim/<fórmula>.json`, `LSIM-03`) | `wyd-core` (§4, `combat` e progressão) | sim: cada vetor JSON tem `formula_version`, `content_version`, origem e saída esperada (8 de dano, 7 de acerto, 9 de drop), e o alvo `tests/contrato/fixtures.rs` os carrega; core: declara `wyd-sim` como dependência de produção e reexporta `damage` e `arithmetic` em `combat/mod.rs`, sem corpo local; economia: sem fórmula e sem vetor até `LSIM-08` | fórmula alinhada (`LCORE-05`, 2026-12-05); vetor decidido em 2026-12-14 (opção A): o JSON é a única cópia do resultado e o teste do `core` lê o vetor |

## 3. Divergências corrigidas nesta rodada

| Contrato | Onde | Antes | Depois | Por quê |
|---|---|---|---|---|
| 1 e 2 | `wyd-net` §4 | “ponte com `wyd-protocol`”, sem dizer se importa o crate | “ponte de quadro, sem depender do crate”; texto explica que bytes e checksum são do protocolo | o plano do net declara só `tokio` como dependência e o protocolo é o dono dos bytes |
| 2 | `wyd-net` §6 | teste negativo recusava “checksum inválido” | recusa quadro grande, curto e lento; checksum é do protocolo | dois donos para a mesma validação |
| 7 | `wyd-protocol` §7 | configuração de socket “pertence ao `wyd-net` e ao `wyd-server`” | pertence ao `wyd-server`; o net recebe por struct | o net declara que não lê ambiente; o server é o dono das chaves |
| 9 | `wyd-protocol` §9 | tabela de payloads só com os nomes de hoje | cabeçalho diz que o nome é de hoje e o alvo da §4 é em português | a §4 renomeia `auth` para `autenticacao`; sem a nota, a matriz parecia divergente |
| 1 e 6 | `wyd-bots` §4 | adaptador CPSock sem dizer de onde vêm os bytes | declara os tipos públicos do `wyd-protocol` e a dependência na `B4` | o protocolo declara que o bot usa os tipos públicos e não monta `HEADER` |
| 7 | `wyd-bots` §7 | “o dono é `wyd-ops`” | a chave pertence ao processo que a lê; a linha é do `wyd-ops` | mesma regra dos demais planos |
| 7 | `wyd-launcher` §7 | override “no dono `wyd-launcher-ui`/`wyd-ops`” | a chave pertence ao processo que a lê; a linha é do `wyd-ops` | a UI declarava outro dono para a mesma chave |
| 7 | `wyd-launcher-ui` §7 | necessidade de build “documentada no dono `wyd-launcher`” | a chave pertence ao `wyd-launcher`; a linha é do `wyd-ops` | fecha a divergência com o plano do launcher |
| 6 | `wyd-server` §1 | não dizia se o core entra no processo | diz que esta proposta não liga o core; a composição é decisão do dono | o plano do core promete portas “para o servidor” e o server não declarava o ponto de composição |

Nenhuma correção mudou camada, fase, meta de teste ou número medido.

## 4. Decisões abertas de contrato

| Contrato | Decisão | Opções | Impacto | Registro |
|---|---|---|---|---|
| 5 e 6 | ponto de composição do `wyd-core` no `wyd-server` | A: `bootstrap/composicao` liga o core na `R4`; B: só quando a fase de mundo abrir; C: processo de mundo separado | define a dependência `wyd-server → wyd-core`, o e2e de processo e a stack | [checklist](checklist-aceite-donos.md) §3 |
| 10 | quem publica a lista de canais | A: o server publica o arquivo assinado; B: o portal/admin publica; C: a lista vai no manifesto de patch | define a origem de `serverlist.bin`, o teste de contrato e a URL no launcher | [checklist](checklist-aceite-donos.md) §3 |
| 11 | dono e forma dos vetores dourados | A: o JSON é a única cópia do resultado, e o teste do `core` lê o vetor de `tests/fixtures/sim/`; B: `fixture_250()` fica como fonte e o JSON cita a função; C: manter as três cópias com regra de mudança conjunta; D: crate só de teste com os vetores | define se um número de balanceamento pode existir em três arquivos: `damage.json`, `fixture_250()` e o teste do `core`; só A deixa um dono | [checklist](checklist-aceite-donos.md) §3 |

As demais decisões de contrato já estavam no checklist: dono do `routing` (`wyd-net`), política de
reconexão e captura que fecha o handshake.

**Respostas de 2026-12-14.** Todas foram respondidas pelo dono; o registro está no
[checklist](checklist-aceite-donos.md) §3.1. Composição do core: opção **A**. Quem publica a lista:
opção **B**. Vetores dourados: opção **A**. Nenhuma decisão desta seção segue aberta.

## 5. O que esta matriz não prova

- Nenhum teste, `cargo` ou verificação rodou. “Alinhado” significa que os documentos dizem a mesma coisa,
  não que o código se comporta assim. A leitura de `crates/` em 2026-12-14 confirma a reexportação e
  os três vetores de dano, acerto e drop; não confirma o comportamento em execução.
- Os vetores de economia não existem: `economy` saiu do crate em 2026-12-14 (decisão A) e volta na
  `S3` com fonte; `LSIM-08` foi decidida com parâmetro provisório. A matriz declara o dono, não o vetor.
- A captura de fio continua ausente (`LPRT-03`/`LPRT-06`); por isso o contrato 1 é declaração de
  plano, não prova de bytes.
- A subida do Compose, o smoke Windows e o e2e de processo seguem sem execução.
